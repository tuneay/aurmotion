//! Our video files through decoders that are not ours (ADR 0040): FFmpeg's libavcodec on every
//! platform, Apple's AVFoundation on macOS. The frames are synthetic, so these tests need no
//! GPU: four token-colored bands and a white bar that moves across the top. FFmpeg (and on
//! macOS `swiftc`) must be installed; a missing tool fails the test, it never skips.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

#[cfg(target_os = "macos")]
mod avfoundation;
mod color;
mod ffmpeg;

use std::path::PathBuf;

use atelier_media::{Codec, Encoder, Ffmpeg, Rate, VideoFormat, VideoRecord};

pub(crate) const WIDTH: u32 = 1280;
pub(crate) const HEIGHT: u32 = 720;
pub(crate) const FRAMES: u64 = 30;

/// The bands, left to right: `first-frame.json`'s paper, ink and field, and a saturated red.
pub(crate) const BANDS: [u32; 4] = [0xf2_ef_e8, 0x14_13_11, 0x2f_4b_d8, 0xd8_32_2f];

/// A point well inside band `i`, below the moving bar.
pub(crate) fn band_center(i: usize) -> (u32, u32) {
    let band = WIDTH / 4;
    (band * u32::try_from(i).unwrap() + band / 2, 3 * HEIGHT / 4)
}

/// Frame `n` as interleaved 16-bit sRGB codes, as `atelier_render::Frame::rgb16` gives them.
pub(crate) fn frame(n: u64) -> Vec<u16> {
    let bar = u32::try_from(n * 40).unwrap();
    let mut rgb = Vec::with_capacity((WIDTH * HEIGHT * 3) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let code = if y < HEIGHT / 6 && x >= bar && x < bar + 64 {
                0xff_ff_ff
            } else {
                BANDS[(x / (WIDTH / 4)) as usize]
            };
            rgb.extend([16, 8, 0].map(|s| u16::try_from((code >> s) & 0xff).unwrap() * 257));
        }
    }
    rgb
}

pub(crate) fn format(codec: Codec) -> VideoFormat {
    VideoFormat {
        width: WIDTH,
        height: HEIGHT,
        rate: Rate { num: 30, den: 1 },
        codec,
    }
}

/// Encodes the synthetic film to `target/tmp/<name>.<ext>`.
pub(crate) fn encode(codec: Codec, name: &str) -> (PathBuf, VideoRecord) {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}.{}", codec.extension()));
    let ffmpeg = Ffmpeg::system().unwrap();
    let mut encoder = Encoder::start(&ffmpeg, format(codec), &path).unwrap();
    for n in 0..FRAMES {
        encoder.push(&frame(n)).unwrap();
    }
    (path, encoder.finish().unwrap())
}

/// Brand color fidelity in video, ΔE2000 (ADR 0041): the 0.5 of `render-mimarisi.md` §3 where
/// the bits allow it (ProRes's 10 bits), the measured bound of 8-bit limited range for H.264.
pub(crate) const PRORES_DELTA_E: f64 = 0.5;
pub(crate) const H264_DELTA_E: f64 = 1.56;

pub(crate) fn delta_e_bound(codec: Codec) -> f64 {
    match codec {
        Codec::H264 => H264_DELTA_E,
        Codec::ProRes422Hq => PRORES_DELTA_E,
    }
}

pub(crate) const CODECS: [Codec; 2] = [Codec::H264, Codec::ProRes422Hq];
