//! The shader node (ADR 0071): `grain_gradient@2` drawn end to end by its WGSL. The film is a
//! dark palette along the diagonal (ADR 0057's ramp colors), with or without grain. The
//! measurement is `target/tmp/shader-grain.txt`.

use std::fmt::Write as _;

use atelier_doc::{Document, parse_document};
use atelier_engine::gate::{Bands, bands, gradient_runs};
use atelier_engine::render_frame;
use atelier_media::{Codec, Encoder, Ffmpeg, Rate, VideoFormat};
use atelier_render::{Assets, Frame, Renderer};

use crate::gates::tmp;

const GRAIN: &[u8] = include_bytes!("grain-frame.json");

/// The film with `grain` (σ in thousandths of an 8-bit code), `flow` and a palette.
pub(crate) fn film(grain: u32, flow: u32, palette: &str) -> Document {
    let json = String::from_utf8(GRAIN.to_vec())
        .unwrap()
        .replace(
            r#""milli": 0
        },
        "flow""#,
            &format!(
                r#""milli": {grain}
        }},
        "flow""#
            ),
        )
        .replace(
            r#""flow": {
          "milli": 0"#,
            &format!(
                r#""flow": {{
          "milli": {flow}"#
            ),
        )
        .replace(r##"["#101418", "#2a3440"]"##, palette);
    parse_document(json.as_bytes()).unwrap()
}

fn frame(doc: &Document, n: i64, renderer: &mut Renderer) -> Frame {
    render_frame(doc, n, &Assets::new(), renderer)
        .unwrap()
        .frame
}

/// 8-bit sRGB code of a 16-bit sample.
fn code(v: u16) -> f64 {
    f64::from(v) / 257.0
}

#[test]
fn the_palette_lies_along_the_diagonal() {
    let mut renderer = Renderer::new().unwrap();
    let doc = film(0, 0, r##"["#101418", "#2a3440"]"##);
    let f = frame(&doc, 0, &mut renderer);
    let rgb = f.rgb16();
    let at = |x: u32, y: u32| {
        let i = 3 * (y * f.width + x) as usize;
        [rgb[i], rgb[i + 1], rgb[i + 2]].map(code)
    };
    // The top-left corner is the first color, the bottom-right the last, within half a code.
    let (first, last) = (at(0, 0), at(1279, 719));
    for (got, want) in first.iter().zip([0x10, 0x14, 0x18]) {
        assert!((got - f64::from(want)).abs() < 0.5, "{first:?}");
    }
    for (got, want) in last.iter().zip([0x2a, 0x34, 0x40]) {
        assert!((got - f64::from(want)).abs() < 0.5, "{last:?}");
    }
    // One color: the frame is that color, exactly its code.
    let flat = frame(&film(0, 0, r##"["#2f4bd8"]"##), 0, &mut renderer).rgb16();
    assert!(
        flat.as_chunks::<3>()
            .0
            .iter()
            .all(|p| p.map(|v| (v + 128) / 257) == [0x2f, 0x4b, 0xd8])
    );
}

#[test]
fn two_renders_agree_and_grain_is_new_every_frame() {
    let grainy = film(770, 0, r##"["#101418", "#2a3440"]"##);
    let still = film(0, 0, r##"["#101418", "#2a3440"]"##);
    let (mut a, mut b) = (Renderer::new().unwrap(), Renderer::new().unwrap());
    // Two independent renderers, the same bits.
    assert_eq!(
        frame(&grainy, 3, &mut a).hash(),
        frame(&grainy, 3, &mut b).hash()
    );
    // Grain changes every frame; without it, a still palette keeps its bits.
    assert_ne!(
        frame(&grainy, 3, &mut a).hash(),
        frame(&grainy, 4, &mut a).hash()
    );
    assert_eq!(
        frame(&still, 3, &mut a).hash(),
        frame(&still, 4, &mut a).hash()
    );
}

/// The grain's σ in 8-bit codes on a flat gray: the `grain` value (ADR 0049's 0.77-code
/// target), and about the same on a dark and a light gray, since σ is constant in coded
/// values.
#[test]
fn grain_is_its_sigma_in_codes_at_every_light() {
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    for gray in ["#202020", "#808080", "#d0d0d0"] {
        let f = frame(&film(770, 0, &format!(r#"["{gray}"]"#)), 0, &mut renderer);
        let g: Vec<f64> = f
            .rgb16()
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| code(p[1]))
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a frame's pixel count")]
        let n = g.len() as f64;
        let mean = g.iter().sum::<f64>() / n;
        let sigma = (g.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
        let _ = writeln!(report, "{gray}: mean {mean:.3}, σ {sigma:.3} codes (green)");
        // Luma grain and 0.46 of chroma grain on a channel: σ · √(1 + 0.46²).
        let expected = 0.77 * (1.0f64 + 0.46 * 0.46).sqrt();
        assert!((sigma / expected - 1.0).abs() < 0.15, "{report}");
    }
    std::fs::write(tmp().join("shader-grain.txt"), &report).unwrap();
}

/// Banding after encoding, grain on and off (`render-mimarisi.md` §0 rule 6): neither bands in
/// 8-bit H.264.
#[test]
fn a_grained_gradient_and_a_plain_one_keep_no_band() {
    let ffmpeg = Ffmpeg::system().unwrap();
    let mut renderer = Renderer::new().unwrap();
    for grain in [0, 770] {
        let doc = film(grain, 0, r##"["#101418", "#2a3440"]"##);
        let frames: Vec<Frame> = (0..3).map(|n| frame(&doc, n, &mut renderer)).collect();
        let (w, h) = (frames[0].width, frames[0].height);
        let runs = gradient_runs(&frames[0].rgb16(), w, h);
        if grain == 0 {
            assert!(runs.len() > 600, "{} runs", runs.len());
        }
        let out = tmp().join(format!("grain-{grain}.mp4"));
        let format = VideoFormat {
            width: w,
            height: h,
            rate: Rate { num: 30, den: 1 },
            codec: Codec::H264,
        };
        let mut encoder = Encoder::start(&ffmpeg, format, &out).unwrap();
        for f in &frames {
            encoder.push(&f.rgb16()).unwrap();
        }
        encoder.finish().unwrap();
        let mut decoder = ffmpeg
            .decoder(&out, Codec::H264.layout())
            .unwrap()
            .sized(w, h);
        let mut found = Bands::default();
        while let Some(planes) = decoder.next_frame().unwrap() {
            found.add(bands(&planes, &runs));
        }
        assert_eq!(found.visible, 0, "grain {grain}: {found:?}");
    }
}

/// The look metrics read a render as P6 reads a reference (ADR 0048, 0049, 0083): the grain's σ in
/// limited-range luma codes. `grain` is σ in full-range sRGB codes of the luma draw (the
/// shader's `grain / 255`), and its colour grain at 0.46 adds to luma too, so P6's unit reads
/// `grain · 219/255 · √(1 + 0.46² · ΣK²)` = 0.909 `grain`. Without grain the gradient is
/// plastic (`GRS-03`).
#[test]
fn the_look_reads_the_grain_in_p6s_units() {
    use atelier_perception::look::{Picture, measure};
    let mut renderer = Renderer::new().unwrap();
    let k2: f64 = 0.2126f64.powi(2) + 0.7152f64.powi(2) + 0.0722f64.powi(2);
    let per_grain = 219.0 / 255.0 * (1.0 + 0.46f64.powi(2) * k2).sqrt();
    let palette = r##"["#303030", "#c0c0c0"]"##;
    let mut report = String::new();
    for grain in [0u32, 770, 1500] {
        let f = frame(&film(grain, 0, palette), 0, &mut renderer);
        let look = measure(&Picture::from_rgb16(
            f.width as usize,
            f.height as usize,
            &f.rgb16(),
        ));
        let sigma = look.grain();
        let _ = writeln!(
            report,
            "grain {grain}: σ {sigma:?} luma codes (expected {:.3}), plastic {:.3}, clipped {}, \
             graded patches {}",
            f64::from(grain) / 1000.0 * per_grain,
            look.plastic(),
            look.clipped(),
            look.patches.iter().filter(|p| p.graded).count()
        );
        if grain == 0 {
            assert!(look.plastic() > 0.3, "{report}");
            assert_eq!(sigma, None, "{report}");
        } else {
            let want = f64::from(grain) / 1000.0 * per_grain;
            let got = sigma.unwrap_or(0.0);
            // Measured 0.698 for 0.700 and 1.361 for 1.363.
            assert!((got / want - 1.0).abs() < 0.02, "{report}");
            assert!(look.plastic() < 0.01, "{report}");
        }
        assert_eq!(look.clipped(), 0, "{report}");
    }
    std::fs::write(tmp().join("look-grain.txt"), &report).unwrap();
}
