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
/// luma over 640 px: ADR 0057's synthetic gradient.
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

/// Banding after encoding (`render-mimarisi.md` §0 rule 6): with the 8-bit dither (ADR 0069)
/// H.264 keeps a slow dark gradient without a visible band, as 10-bit ProRes does without one.
/// Rounded alone, the same 8 bits band it (ADR 0057: 1.16 codes, 24 px plateaus). The 16-bit
/// frame itself is a gradient run on every row, changing at every pixel.
#[test]
fn a_gradient_keeps_no_band_in_either_codec() {
    use atelier_engine::gate::{Bands, bands, gradient_runs};
    use atelier_media::{Encoder, Layout, Rate, VideoFormat, ycbcr};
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
        assert_eq!(found.visible, 0, "{codec:?}: {found:?}");
    }
    // The control: the same ramp rounded, without the dither, bands in 8 bits.
    let out = tmp().join("ramp-rounded.mp4");
    let format = VideoFormat {
        width: w,
        height: h,
        rate: Rate { num: 30, den: 1 },
        codec: Codec::H264,
    };
    let mut encoder = Encoder::start(&ffmpeg, format, &out).unwrap();
    let rounded = ycbcr(&source, w, h, Layout::Yuv420p8).unwrap();
    for _ in 0..3 {
        encoder.push_planes(&rounded).unwrap();
    }
    encoder.finish().unwrap();
    let mut decoder = ffmpeg.decoder(&out, Layout::Yuv420p8).unwrap().sized(w, h);
    let mut found = Bands::default();
    while let Some(planes) = decoder.next_frame().unwrap() {
        found.add(bands(&planes, &runs));
    }
    let _ = writeln!(report, "H264 rounded, no dither: {found:?}");
    assert!(found.visible > 0, "rounded: {found:?}");
    std::fs::write(tmp().join("banding.txt"), &report).unwrap();
}

/// A dark, gray or blue ramp across the frame crossed by two light bars, a horizontal one 40 px
/// tall at `by` and a vertical one 30 px wide at `bx`: a gradient behind a lower third.
fn barred(
    from: [u32; 3],
    to: [u32; 3],
    (width, height): (u32, u32),
    (bar_x, bar_y): (u32, u32),
) -> Vec<u16> {
    let mut rgb = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let bar = (bar_y..bar_y + 40).contains(&y) || (bar_x..bar_x + 30).contains(&x);
            for c in 0..3 {
                let (a, b) = (from[c] * 257, to[c] * 257);
                let v = if bar {
                    0xe000
                } else {
                    a + (b - a) * x / (width - 1)
                };
                rgb.push(u16::try_from(v).unwrap());
            }
        }
    }
    rgb
}

/// Banding where a hard edge crosses a gradient (ADR 0078). x264's AQ raised the QP of the
/// macroblocks a bar's edge crosses (10 where the ramp's own blocks get 3) and wiped the dither
/// there: the dark ramp kept 621 visible bands over three frames, all in the eight ramp rows of
/// the block row the bar's edge cuts. With no block above QP 13 and psy-trellis 0.25, every
/// barred ramp keeps none; the control, the encoder's old QP ceiling and psy-trellis, still
/// bands. The frames are converted once with the product's dither, as `Encoder::push` would
/// convert each still frame. The measurement is `target/tmp/barred-banding.txt`.
#[test]
fn a_gradient_crossed_by_bars_keeps_no_band_in_h264() {
    use atelier_engine::gate::{Bands, bands, gradient_runs};
    use atelier_media::dither::Dither;
    use atelier_media::{Encoder, Layout, Rate, VideoFormat, ycbcr_with};
    use std::fmt::Write as _;

    let (w, h) = (1280, 720);
    let dark = ([0x10, 0x14, 0x18], [0x2a, 0x34, 0x40]);
    let cases = [
        ("dark", dark, (426, 360), 3, ""),
        ("dark", dark, (426, 360), 60, ""),
        ("dark, bars moved", dark, (437, 365), 3, ""),
        ("gray", ([0x70; 3], [0x80; 3]), (426, 360), 3, ""),
        (
            "blue",
            ([0x1d, 0x2b, 0x7a], [0x2f, 0x4b, 0xd8]),
            (426, 360),
            3,
            "",
        ),
        (
            "dark, the old encoder",
            dark,
            (426, 360),
            3,
            "qpmax=69:psy-rd=1.0,0.0",
        ),
    ];
    let ffmpeg = Ffmpeg::system().unwrap();
    let format = VideoFormat {
        width: w,
        height: h,
        rate: Rate { num: 30, den: 1 },
        codec: Codec::H264,
    };
    let mut report = String::new();
    for (name, (from, to), bars, frames, x264) in cases {
        let source = barred(from, to, (w, h), bars);
        let runs = gradient_runs(&source, w, h);
        assert!(!runs.is_empty(), "{name}: the ramp has runs");
        let planes =
            ycbcr_with(&source, w, h, Layout::Yuv420p8, &Dither::of(&source, w, h)).unwrap();
        let out = tmp().join("barred.mp4");
        let mut encoder = if x264.is_empty() {
            Encoder::start(&ffmpeg, format, &out).unwrap()
        } else {
            Encoder::start_tuned(&ffmpeg, format, &out, x264).unwrap()
        };
        for _ in 0..frames {
            encoder.push_planes(&planes).unwrap();
        }
        encoder.finish().unwrap();
        let mut decoder = ffmpeg.decoder(&out, Layout::Yuv420p8).unwrap().sized(w, h);
        let mut found = Bands::default();
        while let Some(p) = decoder.next_frame().unwrap() {
            found.add(bands(&p, &runs));
        }
        let bytes = std::fs::metadata(&out).unwrap().len();
        let _ = writeln!(report, "{name}, {frames} frames: {found:?}; {bytes} bytes");
        if x264.is_empty() {
            assert_eq!(found.visible, 0, "{name}: {found:?}");
        } else {
            assert!(found.visible > 0, "the control bands: {found:?}");
        }
    }
    std::fs::write(tmp().join("barred-banding.txt"), &report).unwrap();
}
