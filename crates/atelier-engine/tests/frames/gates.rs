//! The final-render gates on the first film (ADR 0057): every gate runs, every gate passes, and
//! the report has one line for each. FFmpeg must be installed, and on macOS `swiftc`.

use std::path::Path;

use atelier_engine::film_frames;
use atelier_engine::gate::{Delivery, Final, final_video};
use atelier_media::{Codec, Ffmpeg};
use atelier_render::Renderer;

use crate::{assets, document};

pub(crate) fn tmp() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

fn final_film(codec: Codec) -> Final {
    let doc = document();
    let out = tmp().join(format!("gated-film.{}", codec.extension()));
    let ffmpeg = Ffmpeg::system().unwrap();
    let delivery = Delivery {
        ffmpeg: &ffmpeg,
        codec,
        out: &out,
        scratch: &tmp().join("gates"),
    };
    let mut renderer = Renderer::new().unwrap();
    final_video(
        &doc,
        film_frames(&doc).unwrap(),
        &assets(),
        &mut renderer,
        delivery,
    )
    .unwrap()
}

#[test]
fn the_first_film_passes_every_final_gate_in_both_codecs() {
    for codec in [Codec::H264, Codec::ProRes422Hq] {
        let made = final_film(codec);
        let json = made.gates.to_json().unwrap();
        std::fs::write(
            tmp().join(format!("gated-film-{codec:?}.gates.json")),
            &json,
        )
        .unwrap();
        let gates: Vec<&str> = made.gates.lines.iter().map(|l| l.gate.as_str()).collect();
        assert_eq!(
            gates,
            [
                "determinism",
                "empty_frames",
                "cadence",
                "decodable",
                "color_tags",
                "banding",
                "flash",
                "brand_color.png",
                "brand_color.video",
            ],
            "{codec:?}"
        );
        assert!(made.gates.passed(), "{codec:?}: {json}");
        assert_eq!(made.rendered.report.hashes.len(), 60);
    }
}

/// A dark ramp, `#101418` to `#2a3440` across the frame, in 16-bit codes: 26 8-bit levels of
/// luma over 640 px. R0 has no gradient node (it comes with R1's shader node), so the gradient
/// is synthetic.
fn ramp(width: u32, height: u32) -> Vec<u16> {
    let (from, to) = ([0x10u32, 0x14, 0x18], [0x2a, 0x34, 0x40]);
    let mut rgb = Vec::new();
    for _ in 0..height {
        for x in 0..width {
            for c in 0..3 {
                let (a, b) = (from[c] * 257, to[c] * 257);
                rgb.push(u16::try_from(a + (b - a) * x / (width - 1)).unwrap());
            }
        }
    }
    rgb
}

/// Banding after encoding (`render-mimarisi.md` §0 rule 6): without dither (A3.1) 8-bit H.264
/// bands a slow dark gradient, as expected; 10-bit ProRes does not. The 16-bit frame itself is
/// a gradient run on every row, changing at every pixel.
#[test]
fn eight_bit_h264_bands_a_gradient_without_dither_and_prores_does_not() {
    use atelier_engine::gate::{Bands, bands, gradient_runs};
    use atelier_media::{Encoder, Rate, VideoFormat};
    use std::fmt::Write as _;

    let (w, h) = (640, 64);
    let source = ramp(w, h);
    let runs = gradient_runs(&source, w, h);
    assert_eq!(
        runs.len(),
        h as usize,
        "one run per row, none down the columns"
    );
    assert!(runs.iter().all(|r| r.len == w && !r.vertical));
    let ffmpeg = Ffmpeg::system().unwrap();
    let mut report = String::new();
    for codec in [Codec::H264, Codec::ProRes422Hq] {
        let out = tmp().join(format!("ramp.{}", codec.extension()));
        let format = VideoFormat {
            width: w,
            height: h,
            rate: Rate { num: 30, den: 1 },
            codec,
        };
        let mut encoder = Encoder::start(&ffmpeg, format, &out).unwrap();
        for _ in 0..3 {
            encoder.push(&source).unwrap();
        }
        encoder.finish().unwrap();
        let mut decoder = ffmpeg.decoder(&out, codec.layout()).unwrap().sized(w, h);
        let mut found = Bands::default();
        while let Some(planes) = decoder.next_frame().unwrap() {
            found.add(bands(&planes, &runs));
        }
        let _ = writeln!(report, "{codec:?}: {found:?}");
        match codec {
            Codec::H264 => assert!(found.visible > 0, "{codec:?}: {found:?}"),
            Codec::ProRes422Hq => assert_eq!(found.visible, 0, "{codec:?}: {found:?}"),
        }
    }
    std::fs::write(tmp().join("banding.txt"), &report).unwrap();
}
