//! "Breath → hit" around a cut: the dip before it and the rise at it (`docs/mimari.md` §3.4).
//!
//! The windows follow the method the reference breakdowns were measured with: 50 ms RMS
//! levels (0001), a dip searched in the second before the rise and set against the median
//! of the two seconds before the cut, and the strongest rise within ±300 ms (0007).

use crate::pcm::{Pcm, frames_to_f64};

/// Level step: 10 ms, so a rise is placed five times finer than the 50 ms level window.
const STEP_S: f64 = 0.01;
/// RMS window: 50 ms, the resolution of the 0001 breakdown.
const WINDOW_STEPS: usize = 5;
/// The rise is searched within ±300 ms of the cut (0007 breakdown).
const RISE_SEARCH_STEPS: usize = 30;
/// The dip is searched in the second before the rise (0007 breakdown).
const DIP_SEARCH_STEPS: usize = 100;
/// The surrounding level is the median over the two seconds before the cut (0007 breakdown).
const BEFORE_STEPS: usize = 200;
/// The level after the rise is the loudest window starting within 300 ms of it.
const AFTER_STEPS: usize = 30;
/// Floor for the level of digital silence, so that `log10` stays finite.
const SILENCE_DB: f64 = -200.0;

/// Short-term RMS levels of a programme, ready to measure breaths at any cut.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelProfile {
    step_s: f64,
    /// Mean-square power of the mono mix per 10 ms step. The mono mix is what the reference
    /// breakdowns measured; it also matches a phone speaker.
    powers: Vec<f64>,
}

/// The dip before a cut and the rise at it. Levels are 50 ms RMS in dBFS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breath {
    /// Centre of the quietest 50 ms window in the second before the rise, in seconds.
    pub dip_s: f64,
    /// Level of that window.
    pub dip_db: f64,
    /// Median level over the two seconds before the cut.
    pub before_db: f64,
    /// Loudest level within 300 ms after the rise.
    pub after_db: f64,
    /// Where the level steps up most within ±300 ms of the cut: the boundary between two
    /// adjacent 50 ms windows, in seconds.
    pub rise_s: f64,
    /// Size of that step: the later window's level minus the earlier one's.
    pub rise_db: f64,
}

impl Breath {
    /// How far the dip lies below the surrounding level.
    #[must_use]
    pub fn depth_db(&self) -> f64 {
        self.before_db - self.dip_db
    }

    /// How far the hit after the rise lies above the dip.
    #[must_use]
    pub fn contrast_db(&self) -> f64 {
        self.after_db - self.dip_db
    }
}

impl LevelProfile {
    /// Computes 10 ms mean-square powers of the mono mix.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive sample rate times 0.01, rounded, fits in usize"
    )]
    pub fn new(pcm: &Pcm) -> Self {
        let len = ((f64::from(pcm.sample_rate()) * STEP_S).round() as usize).max(1);
        let powers = pcm
            .mono()
            .chunks_exact(len)
            .map(|chunk| {
                chunk.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / frames_to_f64(len)
            })
            .collect();
        Self {
            step_s: frames_to_f64(len) / f64::from(pcm.sample_rate()),
            powers,
        }
    }

    /// Level in dBFS of the 50 ms window that ends at step boundary `end`.
    fn window_db(&self, end: usize) -> f64 {
        let power =
            self.powers[end - WINDOW_STEPS..end].iter().sum::<f64>() / frames_to_f64(WINDOW_STEPS);
        if power > 0.0 {
            10.0 * power.log10()
        } else {
            SILENCE_DB
        }
    }

    /// Measures the breath around a cut at `cut_s` seconds.
    ///
    /// Returns `None` when the analysis windows do not fit: a cut within about two seconds
    /// of the start, or within about 350 ms of the end.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the cut is checked to be positive; step counts are small"
    )]
    pub fn breath(&self, cut_s: f64) -> Option<Breath> {
        if cut_s.is_nan() || cut_s <= 0.0 {
            return None;
        }
        let cut = (cut_s / self.step_s).round() as usize;
        if cut < BEFORE_STEPS.max(RISE_SEARCH_STEPS + DIP_SEARCH_STEPS)
            || cut + RISE_SEARCH_STEPS + AFTER_STEPS + 2 * WINDOW_STEPS > self.powers.len()
        {
            return None;
        }
        let time = |boundary: usize| frames_to_f64(boundary) * self.step_s;

        // Rise at boundary b: the window b..b+W against the window b-W..b. Ties go earliest.
        let (rise, rise_db) = (cut - RISE_SEARCH_STEPS..=cut + RISE_SEARCH_STEPS)
            .map(|b| (b, self.window_db(b + WINDOW_STEPS) - self.window_db(b)))
            .fold(
                (0, f64::NEG_INFINITY),
                |best, c| if c.1 > best.1 { c } else { best },
            );

        let (dip_end, dip_db) = (rise - DIP_SEARCH_STEPS + WINDOW_STEPS..=rise)
            .map(|end| (end, self.window_db(end)))
            .fold(
                (0, f64::INFINITY),
                |best, c| if c.1 < best.1 { c } else { best },
            );

        let mut before: Vec<f64> = (cut - BEFORE_STEPS + WINDOW_STEPS..=cut)
            .map(|end| self.window_db(end))
            .collect();
        before.sort_by(f64::total_cmp);
        let before_db = before[before.len() / 2];

        let after_db = (rise + WINDOW_STEPS..=rise + WINDOW_STEPS + AFTER_STEPS)
            .map(|end| self.window_db(end))
            .fold(f64::NEG_INFINITY, f64::max);

        Some(Breath {
            dip_s: time(dip_end) - time(WINDOW_STEPS) / 2.0,
            dip_db,
            before_db,
            after_db,
            rise_s: time(rise),
            rise_db,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stereo noise-free tone whose level follows `(dbfs, seconds)` steps.
    fn tone_steps(steps: &[(f64, f64)]) -> Pcm {
        let fs = 48_000;
        let mut plane = Vec::new();
        for &(dbfs, seconds) in steps {
            let amplitude = 10f64.powf(dbfs / 20.0) * std::f64::consts::SQRT_2;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "test durations are short and positive"
            )]
            let n = (seconds * f64::from(fs)).round() as usize;
            for _ in 0..n {
                let i = frames_to_f64(plane.len());
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "f32 is the PCM sample type"
                )]
                let s =
                    (amplitude * (2.0 * std::f64::consts::PI * 500.0 * i / 48_000.0).sin()) as f32;
                plane.push(s);
            }
        }
        Pcm::new(fs, vec![plane.clone(), plane]).unwrap()
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} is not within {tolerance} of {expected}"
        );
    }

    /// −12 dB bed, a 400 ms breath at −27 dB, then the hit at −8 dB exactly on the cut.
    #[test]
    fn finds_the_dip_and_the_rise() {
        let pcm = tone_steps(&[(-12.0, 3.6), (-27.0, 0.4), (-8.0, 2.0)]);
        let breath = LevelProfile::new(&pcm).breath(4.0).unwrap();
        // The tone is scaled by √2, so its RMS level equals the step level.
        assert_close(breath.dip_db, -27.0, 0.1);
        assert_close(breath.after_db, -8.0, 0.1);
        assert_close(breath.before_db, -12.0, 0.1);
        assert_close(breath.depth_db(), 15.0, 0.2);
        assert_close(breath.contrast_db(), 19.0, 0.2);
        assert_close(breath.rise_s, 4.0, 0.0101);
        assert_close(breath.rise_db, 19.0, 0.2);
        assert!(
            (3.6..4.0).contains(&breath.dip_s),
            "dip at {}",
            breath.dip_s
        );
    }

    /// A hit 120 ms late is placed 120 ms late, to the step.
    #[test]
    fn rise_offset_is_measured_to_the_step() {
        let pcm = tone_steps(&[(-12.0, 3.6), (-27.0, 0.52), (-8.0, 2.0)]);
        let breath = LevelProfile::new(&pcm).breath(4.0).unwrap();
        assert_close(breath.rise_s - 4.0, 0.12, 0.0101);
    }

    #[test]
    fn cuts_without_room_for_the_windows_have_no_breath() {
        let pcm = tone_steps(&[(-12.0, 6.0)]);
        let profile = LevelProfile::new(&pcm);
        assert_eq!(profile.breath(1.0), None);
        assert_eq!(profile.breath(5.9), None);
        assert_eq!(profile.breath(-1.0), None);
        assert!(profile.breath(3.0).is_some());
    }
}
