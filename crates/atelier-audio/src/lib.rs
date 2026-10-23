//! Audio analysis, mixing and loudness measurement.
//!
//! The analysis core turns a sound file into data the rest of the engine can reason about:
//!
//! - [`decode_file`]: MP4/AAC to planar PCM ([`Pcm`]).
//! - [`loudness`]: ITU-R BS.1770-4 integrated loudness, EBU Tech 3342 loudness range and
//!   BS.1770-4 Annex 2 true peak ([`Loudness`]).
//! - [`onset_envelope`] and [`tempo`]: spectral-flux onset envelope, tempo estimate and a
//!   constant-tempo beat grid ([`Tempo`]).
//! - [`LevelProfile`]: 50 ms RMS levels and the "breath → hit" around a cut ([`Breath`]).
//!
//! Every function is a pure function of its input: no wall clock, no randomness, no
//! unordered iteration. The same input gives the same bits on the same backend.
//!
//! Architecture: `docs/cekirdek-mimari.md` §4, `docs/mimari.md` §3.4. Library choice:
//! `docs/adr/0021-ses-cozme-ve-kendi-dsp.md`.

mod breath;
mod decode;
mod fft;
mod loudness;
mod pcm;
mod tempo;

pub use breath::{Breath, LevelProfile};
pub use decode::{DecodeError, decode_file};
pub use loudness::{Loudness, loudness};
pub use pcm::{Pcm, PcmError};
pub use tempo::{OnsetEnvelope, Tempo, onset_envelope, tempo};
