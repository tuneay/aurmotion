//! Onset envelope (spectral flux), tempo estimate and constant-tempo beat grid.
//!
//! Method: Müller, *Fundamentals of Music Processing* (2nd ed.), §6.1 (spectral-based
//! novelty) and §6.2 (autocorrelation tempogram), reduced to one global tempo.

use std::f64::consts::PI;

use crate::fft::Fft;
use crate::pcm::{Pcm, frames_to_f64};

/// Analysis frame: about 23 ms, a power of two (1024 samples at 44.1 and 48 kHz). A frame
/// stamps its onset at its centre, so a click reads slightly early: 3.6 ms at 44.1 kHz in
/// the tests, small against the −20/+60 ms sync window of `SES-08`.
const FRAME_S: f64 = 0.023;
/// Envelope step: 5 ms, a sixth of a 30 fps video frame.
const HOP_S: f64 = 0.005;
/// Logarithmic compression `ln(1 + γ|X|)` (Müller §6.1.2). With spectra scaled so that a
/// full-scale sine peaks near 0.5, γ = 1000 puts the knee near −54 dBFS: quiet bins still
/// count, loud bins stop dominating.
const LOG_COMPRESSION: f64 = 1_000.0;
/// Tempo search range. Wider than this, autocorrelation cannot tell a tempo from its half
/// or double; 60–180 BPM covers the music beds in the reference library.
const MIN_BPM: f64 = 60.0;
const MAX_BPM: f64 = 180.0;

/// Onset strength over time: half-wave rectified spectral flux of the mono mix.
#[derive(Debug, Clone, PartialEq)]
pub struct OnsetEnvelope {
    rate_hz: f64,
    start_s: f64,
    values: Vec<f64>,
}

impl OnsetEnvelope {
    /// Envelope samples per second.
    #[must_use]
    pub fn rate_hz(&self) -> f64 {
        self.rate_hz
    }

    /// Time of `values()[0]` in seconds.
    #[must_use]
    pub fn start_s(&self) -> f64 {
        self.start_s
    }

    /// Onset strength, one value per step, never negative.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Time of envelope sample `index` in seconds.
    #[must_use]
    pub fn time_s(&self, index: f64) -> f64 {
        self.start_s + index / self.rate_hz
    }
}

/// Global tempo and the beat grid that fits the onsets best.
#[derive(Debug, Clone, PartialEq)]
pub struct Tempo {
    /// Beats per minute.
    pub bpm: f64,
    /// Beat period in seconds, `60 / bpm`.
    pub period_s: f64,
    /// Beat times in seconds from the start of the audio, evenly spaced by `period_s`.
    pub beats_s: Vec<f64>,
}

/// Computes the spectral-flux onset envelope of the mono mix.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "frame and hop lengths are small positive sample counts"
)]
pub fn onset_envelope(pcm: &Pcm) -> OnsetEnvelope {
    let fs = f64::from(pcm.sample_rate());
    let frame = ((fs * FRAME_S).round() as usize).max(2).next_power_of_two();
    let hop = ((fs * HOP_S).round() as usize).max(1);
    let bins = frame / 2 + 1;

    let window: Vec<f64> = (0..frame)
        .map(|i| (PI * frames_to_f64(i) / frames_to_f64(frame)).sin().powi(2))
        .collect();
    // Scale so that a full-scale sine reads 0.5 in its bin, whatever the frame size.
    let scale = 1.0 / window.iter().sum::<f64>();
    let fft = Fft::new(frame);

    let mono = pcm.mono();
    let mut buffer = vec![0.0; frame];
    let mut spectrum = vec![0.0; bins];
    let mut previous: Option<Vec<f64>> = None;
    let mut values = Vec::new();
    let mut start = 0;
    while start + frame <= mono.len() {
        for ((b, &x), w) in buffer
            .iter_mut()
            .zip(&mono[start..start + frame])
            .zip(&window)
        {
            *b = f64::from(x) * w;
        }
        fft.magnitudes(&buffer, &mut spectrum);
        let current: Vec<f64> = spectrum
            .iter()
            .map(|m| (LOG_COMPRESSION * scale * m).ln_1p())
            .collect();
        values.push(previous.as_ref().map_or(0.0, |p| {
            current.iter().zip(p).map(|(c, p)| (c - p).max(0.0)).sum()
        }));
        previous = Some(current);
        start += hop;
    }

    OnsetEnvelope {
        rate_hz: fs / frames_to_f64(hop),
        start_s: frames_to_f64(frame / 2) / fs,
        values,
    }
}

/// Estimates a single global tempo and lays a constant beat grid over the envelope.
///
/// The tempo is the strongest autocorrelation lag of the mean-removed envelope within
/// 60–180 BPM, refined to a fraction of a step by parabolic interpolation. The grid phase
/// maximises the onset strength summed over all grid points. Tempo changes are not
/// tracked. Returns `None` when the envelope has no periodicity in range (silence, or
/// shorter than two slowest beats).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "lags are small positive step counts"
)]
pub fn tempo(envelope: &OnsetEnvelope) -> Option<Tempo> {
    let rate = envelope.rate_hz;
    let min_lag = (60.0 * rate / MAX_BPM).ceil() as usize;
    let max_lag = (60.0 * rate / MIN_BPM).floor() as usize;
    let x = &envelope.values;
    if x.len() < 2 * max_lag + 1 {
        return None;
    }

    let mean = x.iter().sum::<f64>() / frames_to_f64(x.len());
    let centred: Vec<f64> = x.iter().map(|v| v - mean).collect();
    let acf = |lag: usize| -> f64 {
        centred
            .iter()
            .zip(&centred[lag..])
            .map(|(a, b)| a * b)
            .sum()
    };
    let scores: Vec<f64> = (min_lag - 1..=max_lag + 1).map(acf).collect();
    // scores[i] is the lag min_lag - 1 + i; search the interior so both neighbours exist.
    let (best, &peak) = scores[1..scores.len() - 1]
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))?;
    if peak <= 0.0 {
        return None;
    }
    let (left, right) = (scores[best], scores[best + 2]);
    let curvature = left - 2.0 * peak + right;
    let offset = if curvature < 0.0 {
        0.5 * (left - right) / curvature
    } else {
        0.0
    };
    let lag = frames_to_f64(min_lag + best) + offset;

    let phase = best_phase(x, lag);
    let last = frames_to_f64(x.len() - 1);
    let beats_s = grid(phase, lag, last).map(|i| envelope.time_s(i)).collect();
    let period_s = lag / rate;
    Some(Tempo {
        bpm: 60.0 / period_s,
        period_s,
        beats_s,
    })
}

/// Grid points `phase + k · lag` in envelope steps, up to and including `last`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the point count is a small non-negative integer"
)]
fn grid(phase: f64, lag: f64, last: f64) -> impl Iterator<Item = f64> {
    let count = if phase > last {
        0
    } else {
        ((last - phase) / lag).floor() as usize + 1
    };
    (0..count).map(move |k| phase + frames_to_f64(k) * lag)
}

/// Grid offset in envelope steps, in `[0, lag)`, whose grid points collect the most onset
/// strength. Candidates are whole steps; ties go to the earliest.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the lag is a small positive step count"
)]
fn best_phase(x: &[f64], lag: f64) -> f64 {
    let last = frames_to_f64(x.len() - 1);
    let strength = |phase: f64| -> f64 {
        grid(phase, lag, last)
            .map(|i| {
                let lo = i.floor() as usize;
                let frac = i - i.floor();
                let hi = (lo + 1).min(x.len() - 1);
                x[lo] * (1.0 - frac) + x[hi] * frac
            })
            .sum()
    };
    (0..lag.ceil() as usize)
        .map(frames_to_f64)
        .map(|p| (p, strength(p)))
        .fold((0.0, f64::NEG_INFINITY), |best, c| {
            if c.1 > best.1 { c } else { best }
        })
        .0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A click train: 2 ms bursts of 3 kHz at the given tempo, starting at `first_s`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "test durations are short and positive"
    )]
    fn clicks(sample_rate: u32, bpm: f64, first_s: f64, seconds: f64) -> (Pcm, Vec<f64>) {
        let fs = f64::from(sample_rate);
        let n = (seconds * fs).round() as usize;
        let burst = (0.002 * fs).round() as usize;
        let mut plane = vec![0.0_f32; n];
        let mut onsets = Vec::new();
        let mut t = first_s;
        while t < seconds - 0.01 {
            let start = (t * fs).round() as usize;
            for (j, s) in plane[start..start + burst].iter_mut().enumerate() {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "f32 is the PCM sample type"
                )]
                let v = (0.5 * (2.0 * PI * 3_000.0 * frames_to_f64(j) / fs).sin()) as f32;
                *s = v;
            }
            onsets.push(frames_to_f64(start) / fs);
            t += 60.0 / bpm;
        }
        (Pcm::new(sample_rate, vec![plane]).unwrap(), onsets)
    }

    #[test]
    fn click_trains_give_their_tempo() {
        for rate in [44_100, 48_000] {
            for bpm in [72.0, 94.0, 120.0, 150.0] {
                let (pcm, _) = clicks(rate, bpm, 0.3, 30.0);
                let t = tempo(&onset_envelope(&pcm)).unwrap();
                assert!(
                    (t.bpm - bpm).abs() < 0.2,
                    "{rate} Hz, {bpm} BPM: got {}",
                    t.bpm
                );
            }
        }
    }

    #[test]
    fn beat_grid_lands_on_the_clicks() {
        let (pcm, onsets) = clicks(44_100, 94.0, 0.37, 30.0);
        let t = tempo(&onset_envelope(&pcm)).unwrap();
        // Every click has a grid point within one envelope step plus the quarter-frame
        // stamping bias documented on FRAME_S.
        let tolerance = HOP_S + FRAME_S / 4.0;
        for onset in &onsets {
            let nearest = t
                .beats_s
                .iter()
                .map(|b| (b - onset).abs())
                .fold(f64::INFINITY, f64::min);
            assert!(
                nearest <= tolerance,
                "click at {onset}: nearest beat {nearest} s away"
            );
        }
        assert!(t.beats_s.len() + 1 >= onsets.len());
        let offsets: Vec<f64> = onsets
            .iter()
            .filter_map(|o| {
                t.beats_s
                    .iter()
                    .map(|b| b - o)
                    .find(|d| d.abs() <= tolerance)
            })
            .collect();
        // Measured: −3.6 ms at 44.1 kHz. Early, and under a quarter frame.
        let bias = offsets.iter().sum::<f64>() / frames_to_f64(offsets.len());
        assert!((-FRAME_S / 4.0..=0.0).contains(&bias), "bias {bias} s");
    }

    #[test]
    fn silence_has_no_tempo() {
        let pcm = Pcm::new(48_000, vec![vec![0.0; 48_000 * 10]]).unwrap();
        assert_eq!(tempo(&onset_envelope(&pcm)), None);
    }

    #[test]
    fn analysis_is_deterministic() {
        let (pcm, _) = clicks(48_000, 110.0, 0.1, 12.0);
        let a = tempo(&onset_envelope(&pcm)).unwrap();
        let b = tempo(&onset_envelope(&pcm)).unwrap();
        assert_eq!(a.bpm.to_bits(), b.bpm.to_bits());
        assert_eq!(a.beats_s, b.beats_s);
    }
}
