//! Planar PCM buffer shared by every analysis.

use std::fmt;

/// Decoded audio: one `f32` plane per channel, samples in `[-1, 1]` full scale.
///
/// Only mono and stereo are accepted. BS.1770 weights surround channels differently
/// (1.41 for the rear pair, 0 for LFE); until a surround source needs it, a layout we
/// cannot weight correctly is rejected instead of measured wrongly.
#[derive(Debug, Clone, PartialEq)]
pub struct Pcm {
    sample_rate: u32,
    channels: Vec<Vec<f32>>,
}

/// Why a [`Pcm`] could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcmError {
    /// The sample rate is zero.
    ZeroSampleRate,
    /// Only one or two channels are supported; carries the count that was given.
    UnsupportedChannelCount(usize),
    /// The channel planes have different lengths.
    UnequalChannelLengths,
}

impl fmt::Display for PcmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSampleRate => f.write_str("sample rate is zero"),
            Self::UnsupportedChannelCount(n) => {
                write!(f, "{n} channels; only mono and stereo are supported")
            }
            Self::UnequalChannelLengths => f.write_str("channel planes have different lengths"),
        }
    }
}

impl std::error::Error for PcmError {}

impl Pcm {
    /// Builds a buffer from planar samples.
    ///
    /// # Errors
    ///
    /// Returns [`PcmError`] if the sample rate is zero, the channel count is not 1 or 2,
    /// or the planes differ in length.
    pub fn new(sample_rate: u32, channels: Vec<Vec<f32>>) -> Result<Self, PcmError> {
        if sample_rate == 0 {
            return Err(PcmError::ZeroSampleRate);
        }
        if !(1..=2).contains(&channels.len()) {
            return Err(PcmError::UnsupportedChannelCount(channels.len()));
        }
        if channels.iter().any(|c| c.len() != channels[0].len()) {
            return Err(PcmError::UnequalChannelLengths);
        }
        Ok(Self {
            sample_rate,
            channels,
        })
    }

    /// Samples per second.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// One plane per channel, all the same length.
    #[must_use]
    pub fn channels(&self) -> &[Vec<f32>] {
        &self.channels
    }

    /// Samples per channel.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.channels[0].len()
    }

    /// Duration in seconds.
    #[must_use]
    pub fn duration_s(&self) -> f64 {
        frames_to_f64(self.frames()) / f64::from(self.sample_rate)
    }

    /// The channels averaged into one plane.
    pub(crate) fn mono(&self) -> Vec<f32> {
        match self.channels.as_slice() {
            [left, right] => left.iter().zip(right).map(|(l, r)| 0.5 * (l + r)).collect(),
            [mono] => mono.clone(),
            _ => unreachable!("Pcm::new admits only one or two channels"),
        }
    }
}

/// Converts a sample count to `f64`. Exact below 2^53 samples (≈ 6 500 years at 44.1 kHz).
#[expect(
    clippy::cast_precision_loss,
    reason = "sample counts stay far below 2^53, where the conversion is exact"
)]
pub(crate) fn frames_to_f64(n: usize) -> f64 {
    n as f64
}
