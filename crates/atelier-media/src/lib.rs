//! Media I/O: rendered frames to video files.
//!
//! - [`ycbcr`]: 16-bit sRGB codes → limited-range BT.709 Y'CbCr, chroma subsampled; integer
//!   arithmetic, so the planes depend on nothing but the frame (ADR 0041); 8-bit planes are
//!   dithered with blue noise at the rounding ([`dither`], ADR 0069).
//! - [`Encoder`]: an FFmpeg process that compresses and muxes the planes: H.264 High in MP4,
//!   ProRes 422 HQ in QuickTime, every setting explicit, color tags written (ADR 0040).
//! - [`VideoRecord`]: the encoder, its version and settings, beside the render record.
//! - Reading our files back for the quality gates (ADR 0057): libavcodec decodes
//!   ([`Ffmpeg::decode_strictly`], [`Decoder`]), ffprobe reads ([`Probe`]), on macOS
//!   AVFoundation too ([`avfoundation`]); [`color`] says what the decoded samples mean.
//!
//! Decoding video sources (`render-mimarisi.md` §6) comes with its own step.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/render-mimarisi.md` §3, §10.

#[cfg(target_os = "macos")]
pub mod avfoundation;
pub mod color;
mod decode;
pub mod dither;
mod encode;
mod ycbcr;

use std::fmt;

pub use decode::{Decoder, Probe};
pub use encode::{
    Codec, ColorTags, Encoder, Ffmpeg, Rate, TAGS, VideoFormat, VideoRecord, X264_THREADS,
};
pub use ycbcr::{Layout, Planes, ycbcr, ycbcr_with};

/// Why a video could not be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaCode {
    /// No FFmpeg runs at the given path.
    NoFfmpeg,
    /// A size or rate the codec cannot carry, or a frame of the wrong size.
    Size,
    /// FFmpeg failed or stopped taking frames.
    Encoder,
    /// The output could not be read back.
    Io,
    /// An independent decoder refused the file or could not run.
    Decoder,
}

/// A coded media error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaError {
    /// What went wrong.
    pub code: MediaCode,
    /// For people.
    pub message: String,
}

impl MediaError {
    pub(crate) fn new(code: MediaCode, message: impl Into<String>) -> MediaError {
        MediaError {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for MediaError {}
