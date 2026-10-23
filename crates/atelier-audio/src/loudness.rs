//! ITU-R BS.1770-4 loudness, EBU Tech 3342 loudness range and BS.1770-4 Annex 2 true peak.
//!
//! All filtering and summation runs in `f64`.

use std::f64::consts::PI;

use crate::pcm::{Pcm, frames_to_f64};

/// Loudness gating works on 100 ms segments (BS.1770-4 §2.8: 75 % overlap of 400 ms blocks).
const SEGMENT_S: f64 = 0.1;
/// Gating block: 400 ms (BS.1770-4 §2.8).
const BLOCK_SEGMENTS: usize = 4;
/// Short-term window for loudness range: 3 s (EBU Tech 3342 §2).
const SHORT_TERM_SEGMENTS: usize = 30;
/// Absolute gate for both measures (BS.1770-4 §2.8, Tech 3342 §2).
const ABSOLUTE_GATE_LUFS: f64 = -70.0;
/// Relative gate for integrated loudness (BS.1770-4 §2.8).
const INTEGRATED_RELATIVE_GATE_LU: f64 = -10.0;
/// Relative gate for loudness range (Tech 3342 §2).
const RANGE_RELATIVE_GATE_LU: f64 = -20.0;
/// Loudness range spans these percentiles of the gated short-term distribution (Tech 3342 §2).
const RANGE_LOW_PERCENTILE: f64 = 0.10;
const RANGE_HIGH_PERCENTILE: f64 = 0.95;

/// Loudness measurement of a whole programme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loudness {
    /// Gated integrated loudness in LUFS (BS.1770-4). `None` when no 400 ms block passes the
    /// absolute gate: shorter than 400 ms, or quieter than −70 LUFS throughout.
    pub integrated_lufs: Option<f64>,
    /// Loudness range in LU (EBU Tech 3342). `None` when no 3 s window passes the absolute
    /// gate.
    pub range_lu: Option<f64>,
    /// Maximum true peak over all channels in dBTP (BS.1770-4 Annex 2). `None` for digital
    /// silence.
    pub true_peak_dbtp: Option<f64>,
}

/// Measures integrated loudness, loudness range and true peak.
///
/// Mono and stereo channels all carry weight 1.0 (BS.1770-4 Table 3). Only complete
/// 100 ms segments enter the gated measures; a trailing partial segment is ignored, as in
/// the reference meters.
#[must_use]
pub fn loudness(pcm: &Pcm) -> Loudness {
    let segments = segment_energies(pcm);
    Loudness {
        integrated_lufs: gated_mean(
            &window_powers(&segments, BLOCK_SEGMENTS, pcm),
            INTEGRATED_RELATIVE_GATE_LU,
        ),
        range_lu: range(&window_powers(&segments, SHORT_TERM_SEGMENTS, pcm)),
        true_peak_dbtp: true_peak(pcm),
    }
}

/// K-weighted sum of squares per complete 100 ms segment, summed over channels.
fn segment_energies(pcm: &Pcm) -> Vec<f64> {
    let len = segment_len(pcm.sample_rate());
    let mut energies = vec![0.0; pcm.frames() / len];
    for plane in pcm.channels() {
        let mut filter = KWeighting::new(pcm.sample_rate());
        for (chunk, energy) in plane.chunks_exact(len).zip(&mut energies) {
            *energy += chunk
                .iter()
                .map(|&x| {
                    let y = filter.process(f64::from(x));
                    y * y
                })
                .sum::<f64>();
        }
    }
    energies
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a positive sample rate times 0.1, rounded, fits in usize"
)]
fn segment_len(sample_rate: u32) -> usize {
    ((f64::from(sample_rate) * SEGMENT_S).round() as usize).max(1)
}

/// Mean-square power of every window of `width` segments, stepping one segment at a time.
fn window_powers(segments: &[f64], width: usize, pcm: &Pcm) -> Vec<f64> {
    let samples = frames_to_f64(width * segment_len(pcm.sample_rate()));
    segments
        .windows(width)
        .map(|w| w.iter().sum::<f64>() / samples)
        .collect()
}

/// BS.1770-4 eq. 2: loudness of a channel-summed mean-square power.
fn lufs(power: f64) -> f64 {
    -0.691 + 10.0 * power.log10()
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / frames_to_f64(values.len())
}

/// Powers above the absolute gate and the relative gate derived from them.
fn gate(powers: &[f64], relative_lu: f64) -> Option<(Vec<f64>, f64)> {
    let above_absolute: Vec<f64> = powers
        .iter()
        .copied()
        .filter(|&p| lufs(p) > ABSOLUTE_GATE_LUFS)
        .collect();
    if above_absolute.is_empty() {
        return None;
    }
    let relative_gate = lufs(mean(&above_absolute)) + relative_lu;
    Some((above_absolute, relative_gate))
}

/// BS.1770-4 eq. 7: two-stage gated integrated loudness.
fn gated_mean(blocks: &[f64], relative_lu: f64) -> Option<f64> {
    let (blocks, relative_gate) = gate(blocks, relative_lu)?;
    let gated: Vec<f64> = blocks
        .into_iter()
        .filter(|&p| lufs(p) > relative_gate)
        .collect();
    // The loudest block always clears a gate set below the mean, so `gated` is not empty.
    Some(lufs(mean(&gated)))
}

/// EBU Tech 3342: spread between the 10th and 95th percentile of gated short-term loudness.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the rounded index lies in 0..len"
)]
fn range(short_term: &[f64]) -> Option<f64> {
    let (windows, relative_gate) = gate(short_term, RANGE_RELATIVE_GATE_LU)?;
    let mut levels: Vec<f64> = windows
        .into_iter()
        .map(lufs)
        .filter(|&l| l > relative_gate)
        .collect();
    levels.sort_by(f64::total_cmp);
    let last = frames_to_f64(levels.len() - 1);
    let at = |q: f64| levels[(last * q).round() as usize];
    Some(at(RANGE_HIGH_PERCENTILE) - at(RANGE_LOW_PERCENTILE))
}

/// Biquad in transposed direct form II.
#[derive(Debug, Clone, Copy)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    fn new(b: [f64; 3], a: [f64; 2]) -> Self {
        Self { b, a, z: [0.0; 2] }
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// BS.1770-4 K-weighting: a high shelf (head acoustics) followed by the RLB high-pass.
///
/// The standard tabulates coefficients only for 48 kHz. Other rates use the analog
/// prototypes behind that table (fitted by Brecht De Man; the same derivation as
/// libebur128), mapped through the bilinear transform. At 48 kHz they reproduce the
/// table to 1e-9 (tested).
#[derive(Debug, Clone, Copy)]
struct KWeighting {
    shelf: Biquad,
    high_pass: Biquad,
}

impl KWeighting {
    fn new(sample_rate: u32) -> Self {
        let (shelf, high_pass) = k_weighting_coefficients(sample_rate);
        Self {
            shelf: Biquad::new(shelf.0, shelf.1),
            high_pass: Biquad::new(high_pass.0, high_pass.1),
        }
    }

    fn process(&mut self, x: f64) -> f64 {
        self.high_pass.process(self.shelf.process(x))
    }
}

type Coefficients = ([f64; 3], [f64; 2]);

fn k_weighting_coefficients(sample_rate: u32) -> (Coefficients, Coefficients) {
    let fs = f64::from(sample_rate);

    let (f0, gain_db, q) = (
        1_681.974_450_955_533,
        3.999_843_853_973_347,
        0.707_175_236_955_419_6,
    );
    let k = (PI * f0 / fs).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    let a0 = 1.0 + k / q + k * k;
    let shelf = (
        [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );

    let (f0, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
    let k = (PI * f0 / fs).tan();
    let a0 = 1.0 + k / q + k * k;
    let high_pass = (
        [1.0, -2.0, 1.0],
        [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );

    (shelf, high_pass)
}

/// BS.1770-4 Annex 2, Table 1: 48-tap interpolation filter for 4× oversampling, as four
/// 12-tap polyphase branches. Branch `p` interpolates the point `p / 4` of a sample period
/// after the newest input.
const TRUE_PEAK_PHASES: [[f64; 12]; 4] = [
    [
        0.001_708_984_375_0,
        0.010_986_328_125_0,
        -0.019_653_320_312_5,
        0.033_203_125_000_0,
        -0.059_448_242_187_5,
        0.137_329_101_562_5,
        0.972_167_968_750_0,
        -0.102_294_921_875_0,
        0.047_607_421_875_0,
        -0.026_611_328_125_0,
        0.014_892_578_125_0,
        -0.008_300_781_250_0,
    ],
    [
        -0.029_174_804_687_5,
        0.029_296_875_000_0,
        -0.051_757_812_500_0,
        0.089_111_328_125_0,
        -0.166_503_906_250_0,
        0.465_087_890_625_0,
        0.779_785_156_250_0,
        -0.200_317_382_812_5,
        0.101_562_500_000_0,
        -0.058_227_539_062_5,
        0.033_081_054_687_5,
        -0.018_920_898_437_5,
    ],
    [
        -0.018_920_898_437_5,
        0.033_081_054_687_5,
        -0.058_227_539_062_5,
        0.101_562_500_000_0,
        -0.200_317_382_812_5,
        0.779_785_156_250_0,
        0.465_087_890_625_0,
        -0.166_503_906_250_0,
        0.089_111_328_125_0,
        -0.051_757_812_500_0,
        0.029_296_875_000_0,
        -0.029_174_804_687_5,
    ],
    [
        -0.008_300_781_250_0,
        0.014_892_578_125_0,
        -0.026_611_328_125_0,
        0.047_607_421_875_0,
        -0.102_294_921_875_0,
        0.972_167_968_750_0,
        0.137_329_101_562_5,
        -0.059_448_242_187_5,
        0.033_203_125_000_0,
        -0.019_653_320_312_5,
        0.010_986_328_125_0,
        0.001_708_984_375_0,
    ],
];

/// True peak per BS.1770-4 Annex 2, in dBTP.
///
/// The Annex oversamples to at least 192 kHz: 4× below 96 kHz, 2× (branches 0 and 2, the
/// half-sample points of the same filter) below 192 kHz, none above. Full-scale float input
/// needs no 12.04 dB headroom attenuation. The sample peak is included, so the result is
/// never below it.
fn true_peak(pcm: &Pcm) -> Option<f64> {
    let branches: &[usize] = match pcm.sample_rate() {
        ..96_000 => &[0, 1, 2, 3],
        96_000..192_000 => &[0, 2],
        _ => &[],
    };
    let taps = TRUE_PEAK_PHASES[0].len();
    let mut peak = 0.0_f64;
    for plane in pcm.channels() {
        let mut padded = vec![0.0; taps - 1];
        padded.extend(plane.iter().map(|&x| f64::from(x)));
        padded.extend(std::iter::repeat_n(0.0, taps - 1));
        for window in padded.windows(taps) {
            peak = peak.max(window[taps - 1].abs());
            for &branch in branches {
                // window[taps - 1] is the newest sample; tap k weights x[n - k].
                let y: f64 = TRUE_PEAK_PHASES[branch]
                    .iter()
                    .zip(window.iter().rev())
                    .map(|(h, x)| h * x)
                    .sum();
                peak = peak.max(y.abs());
            }
        }
    }
    (peak > 0.0).then(|| 20.0 * peak.log10())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(sample_rate: u32, freq: f64, dbfs: f64, phase: f64, seconds: f64) -> Vec<f32> {
        let amplitude = 10f64.powf(dbfs / 20.0);
        let fs = f64::from(sample_rate);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "test durations are short and positive"
        )]
        let n = (seconds * fs).round() as usize;
        (0..n)
            .map(|i| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "f32 is the PCM sample type"
                )]
                let s =
                    (amplitude * (2.0 * PI * freq * frames_to_f64(i) / fs + phase).sin()) as f32;
                s
            })
            .collect()
    }

    /// Stereo 1 kHz sine at the given level per channel, concatenated segments.
    fn stereo_steps(sample_rate: u32, steps: &[(f64, f64)]) -> Pcm {
        let plane: Vec<f32> = steps
            .iter()
            .flat_map(|&(dbfs, seconds)| sine(sample_rate, 1_000.0, dbfs, 0.0, seconds))
            .collect();
        Pcm::new(sample_rate, vec![plane.clone(), plane]).unwrap()
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} is not within {tolerance} of {expected}"
        );
    }

    #[test]
    fn k_weighting_at_48k_matches_bs1770_table() {
        let (shelf, high_pass) = k_weighting_coefficients(48_000);
        let expected_shelf = (
            [
                1.535_124_859_586_97,
                -2.691_696_189_406_38,
                1.198_392_810_852_85,
            ],
            [-1.690_659_293_182_41, 0.732_480_774_215_85],
        );
        let expected_high_pass = (
            [1.0, -2.0, 1.0],
            [-1.990_047_454_833_98, 0.990_072_250_366_21],
        );
        for (a, e) in [shelf, high_pass]
            .iter()
            .zip([expected_shelf, expected_high_pass])
        {
            for (x, y) in a.0.iter().zip(e.0).chain(a.1.iter().zip(e.1)) {
                assert_close(*x, y, 1e-9);
            }
        }
    }

    /// The Annex 2 filter is linear-phase, so branch 3 mirrors branch 0 and branch 2 mirrors
    /// branch 1. A transcription error in either copy breaks the mirror.
    #[test]
    fn true_peak_branches_mirror_each_other() {
        for (a, b) in [(0, 3), (1, 2)] {
            let mirrored: Vec<f64> = TRUE_PEAK_PHASES[b].iter().rev().copied().collect();
            assert_eq!(TRUE_PEAK_PHASES[a].to_vec(), mirrored);
        }
    }

    /// BS.1770-4 §2.7: a 0 dBFS 1 kHz sine in one channel reads −3.01 LKFS.
    #[test]
    fn full_scale_sine_in_one_channel_reads_minus_3_01() {
        for rate in [44_100, 48_000] {
            let pcm = Pcm::new(rate, vec![sine(rate, 1_000.0, 0.0, 0.0, 5.0)]).unwrap();
            assert_close(loudness(&pcm).integrated_lufs.unwrap(), -3.01, 0.01);
        }
    }

    /// EBU Tech 3341 cases 1 and 2: stereo 1 kHz at −23 and −33 dBFS read −23 and −33 LUFS.
    #[test]
    fn tech_3341_steady_sines() {
        for rate in [44_100, 48_000] {
            for level in [-23.0, -33.0] {
                let pcm = stereo_steps(rate, &[(level, 20.0)]);
                assert_close(loudness(&pcm).integrated_lufs.unwrap(), level, 0.1);
            }
        }
    }

    /// EBU Tech 3341 cases 3–5: the gates remove quiet passages.
    #[test]
    fn tech_3341_gating() {
        let cases: [&[(f64, f64)]; 3] = [
            &[(-36.0, 10.0), (-23.0, 60.0), (-36.0, 10.0)],
            &[
                (-72.0, 10.0),
                (-36.0, 10.0),
                (-23.0, 60.0),
                (-36.0, 10.0),
                (-72.0, 10.0),
            ],
            &[(-26.0, 20.0), (-20.0, 20.1), (-26.0, 20.0)],
        ];
        for steps in cases {
            let pcm = stereo_steps(48_000, steps);
            assert_close(loudness(&pcm).integrated_lufs.unwrap(), -23.0, 0.1);
        }
    }

    /// EBU Tech 3342 cases 1–4.
    #[test]
    fn tech_3342_loudness_range() {
        let cases: [(&[(f64, f64)], f64); 4] = [
            (&[(-20.0, 20.0), (-30.0, 20.0)], 10.0),
            (&[(-20.0, 20.0), (-15.0, 20.0)], 5.0),
            (&[(-40.0, 20.0), (-20.0, 20.0)], 20.0),
            (
                &[
                    (-50.0, 20.0),
                    (-35.0, 20.0),
                    (-20.0, 20.0),
                    (-35.0, 20.0),
                    (-50.0, 20.0),
                ],
                15.0,
            ),
        ];
        for (steps, expected) in cases {
            let pcm = stereo_steps(48_000, steps);
            assert_close(loudness(&pcm).range_lu.unwrap(), expected, 1.0);
        }
    }

    /// A 12 kHz sine at 48 kHz sampled 45° off its crests: the samples sit 3 dB below the
    /// waveform peak, which the interpolator recovers (Tech 3341 tolerance +0.2 / −0.4 dB).
    #[test]
    fn true_peak_recovers_inter_sample_crest() {
        let plane = sine(48_000, 12_000.0, -6.0, PI / 4.0, 1.0);
        let sample_peak = plane.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
        assert_close(20.0 * f64::from(sample_peak).log10(), -9.01, 0.01);
        let pcm = Pcm::new(48_000, vec![plane]).unwrap();
        let tp = loudness(&pcm).true_peak_dbtp.unwrap();
        assert!((-6.4..=-5.8).contains(&tp), "true peak {tp}");
    }

    /// Across the audio band and sampling phases, a −6 dBFS sine reads within the Tech 3341
    /// true-peak tolerance (+0.2 / −0.4 dB) of its analytic crest. Measured worst case:
    /// +0.19 dB at 12 kHz. The sine fades in and out over 20 ms: a hard start is a step, and
    /// a band-limited step genuinely overshoots between samples.
    #[test]
    fn true_peak_of_sines_stays_within_tech_3341_tolerance() {
        for freq in [
            100.0, 997.0, 3_000.0, 6_000.0, 9_000.0, 12_000.0, 15_000.0, 20_000.0,
        ] {
            for phase in [0.0, 0.2, 0.5, PI / 4.0, 1.1, 1.4] {
                let mut plane = sine(48_000, freq, -6.0, phase, 0.1);
                let fade = 960;
                let len = plane.len();
                for i in 0..fade {
                    #[expect(clippy::cast_possible_truncation, reason = "gain in [0, 1]")]
                    let gain = (0.5 - 0.5 * (PI * frames_to_f64(i) / 960.0).cos()) as f32;
                    plane[i] *= gain;
                    plane[len - 1 - i] *= gain;
                }
                let pcm = Pcm::new(48_000, vec![plane]).unwrap();
                let tp = loudness(&pcm).true_peak_dbtp.unwrap();
                assert!(
                    (-6.4..=-5.8).contains(&tp),
                    "{freq} Hz, phase {phase}: true peak {tp}"
                );
            }
        }
    }

    #[test]
    fn silence_and_short_input_have_no_gated_measure() {
        let silence = Pcm::new(48_000, vec![vec![0.0; 48_000 * 5]]).unwrap();
        assert_eq!(
            loudness(&silence),
            Loudness {
                integrated_lufs: None,
                range_lu: None,
                true_peak_dbtp: None,
            }
        );
        let short = Pcm::new(48_000, vec![sine(48_000, 1_000.0, -20.0, 0.0, 0.3)]).unwrap();
        let measured = loudness(&short);
        assert_eq!(measured.integrated_lufs, None);
        assert!(measured.true_peak_dbtp.is_some());
    }
}
