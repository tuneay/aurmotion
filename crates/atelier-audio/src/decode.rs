//! Container demuxing and codec decoding through symphonia (ADR 0021).

use std::fmt;
use std::fs::File;
use std::path::Path;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;

use crate::pcm::{Pcm, PcmError};

/// Why a file could not be decoded.
#[derive(Debug)]
pub enum DecodeError {
    /// The file could not be opened or read.
    Io(std::io::Error),
    /// The container has no audio track.
    NoAudioTrack,
    /// The container or codec is not supported, or the stream is malformed.
    Codec(String),
    /// The decoded audio does not form a valid [`Pcm`].
    Pcm(PcmError),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read file: {e}"),
            Self::NoAudioTrack => f.write_str("no audio track"),
            Self::Codec(msg) => write!(f, "cannot decode: {msg}"),
            Self::Pcm(e) => write!(f, "decoded audio is not usable: {e}"),
        }
    }
}

impl std::error::Error for DecodeError {}

impl From<SymphoniaError> for DecodeError {
    fn from(e: SymphoniaError) -> Self {
        match e {
            SymphoniaError::IoError(io) => Self::Io(io),
            other => Self::Codec(other.to_string()),
        }
    }
}

/// Decodes the default audio track of a file into planar PCM.
///
/// Supported: AAC-LC in an ISO/MP4 container (`.mp4`, `.m4a`, `.mov`). Decoding is strict:
/// a malformed packet is an error, not a silent gap, because a gap would shift every
/// timestamp after it. Encoder priming samples are not trimmed (symphonia's MP4 reader is
/// not gapless), so time zero is the first decoded sample; for reference 0007 the decoded
/// length matches ffprobe's stream duration to the sample.
///
/// # Errors
///
/// Returns [`DecodeError`] if the file cannot be read, has no audio track, uses an
/// unsupported container or codec, is malformed, or has more than two channels.
pub fn decode_file(path: &Path) -> Result<Pcm, DecodeError> {
    let file = File::open(path).map_err(DecodeError::Io)?;
    let stream = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or(DecodeError::NoAudioTrack)?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or(DecodeError::NoAudioTrack)?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())?;

    let mut sample_rate = 0;
    let mut planes: Vec<Vec<f32>> = Vec::new();
    let mut packet_planes: Vec<Vec<f32>> = Vec::new();
    while let Some(packet) = format.next_packet()? {
        if packet.track_id != track_id {
            continue;
        }
        let buffer = decoder.decode(&packet)?;
        let spec = buffer.spec();
        if planes.is_empty() {
            sample_rate = spec.rate();
            planes = vec![Vec::new(); spec.channels().count()];
        } else if spec.rate() != sample_rate || spec.channels().count() != planes.len() {
            return Err(DecodeError::Codec(
                "audio format changes mid-stream".to_owned(),
            ));
        }
        buffer.copy_to_vecs_planar::<f32>(&mut packet_planes);
        for (plane, chunk) in planes.iter_mut().zip(&packet_planes) {
            plane.extend_from_slice(chunk);
        }
    }
    Pcm::new(sample_rate, planes).map_err(DecodeError::Pcm)
}
