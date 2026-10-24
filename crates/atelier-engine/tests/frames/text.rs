//! The text frame: a text layer through the whole pipeline (ADR 0036), its determinism, its
//! subpixel motion, and what gamma-correct coverage means in a linear compositor (ADR 0037).

use atelier_doc::{Document, parse_document};
use atelier_engine::render_frame;
use atelier_render::{Assets, Frame, Op, RenderRecord, Renderer, compile, decode};

pub(crate) const DOC: &[u8] = include_bytes!("text-frame.json");
pub(crate) const SHEET: &[u8] = include_bytes!("text-sheet.json");
const FONT: &str = "fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf";

/// Frame 30 at 30 fps: the line's x keyframes run 640 → 641 px over 4 s, so it sits 0.25 px
/// right of frame 0.
const QUARTER_PX: i64 = 30;

/// The contours of the line's 39 inked glyphs as Fraunces draws them, and once their
/// overlapping pieces are united (ADR 0063).
const SOURCE_CONTOURS: usize = 77;
const UNITED_CONTOURS: usize = 65;

pub(crate) fn font() -> Vec<u8> {
    let path = format!("{}/../../fonts/{FONT}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!("{path}: {e}; fetch it with `python3 -I fonts/_tools/fetch.py fraunces`")
    })
}

fn document(swap_colors: bool) -> Document {
    let mut json = String::from_utf8(DOC.to_vec()).unwrap();
    if swap_colors {
        json = json
            .replace("#f2efe8", "#paper#")
            .replace("#141311", "#f2efe8")
            .replace("#paper#", "#141311");
    }
    parse_document(json.as_bytes()).unwrap()
}

fn assets() -> Assets {
    let mut assets = Assets::new();
    let hash = assets.insert(font());
    let declared = document(false).assets["serif"].hash.clone().unwrap();
    assert_eq!(
        declared.as_str(),
        hash,
        "text-frame.json must name the font file's BLAKE3"
    );
    assets
}

fn render(doc: &Document, frame: i64) -> (Frame, RenderRecord) {
    let mut renderer = Renderer::new().unwrap();
    let out = render_frame(doc, frame, &assets(), &mut renderer).unwrap();
    (out.frame, out.record)
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}

#[test]
fn a_text_layer_compiles_to_glyph_coverage_and_names_its_font() {
    let doc = document(false);
    let solution = atelier_solver::solve(&doc).unwrap();
    let scene = atelier_eval::evaluate(&doc, &solution, 0).unwrap();
    let graph = compile(&scene, &assets()).unwrap();
    let ids: Vec<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "background",
            "line/vector",
            "line/composite",
            "caps/vector",
            "caps/composite"
        ]
    );
    let Op::Vector { fills, drawn, .. } = &graph.nodes[1].op else {
        panic!("the line rasterizes");
    };
    // One fill for the line (ADR 0063), its subpaths the contours of its 39 inked glyphs (44
    // characters, 5 of them spaces): Fraunces draws these glyphs in SOURCE_CONTOURS pieces and
    // counters. United for the backend, the pieces that overlap merge and the counters stay.
    let subpaths = |fills: &[atelier_render::Fill]| {
        assert_eq!(fills.len(), 1);
        fills[0]
            .path
            .iter()
            .filter(|el| matches!(el, atelier_render::PathEl::MoveTo(_)))
            .count()
    };
    assert_eq!(subpaths(fills), SOURCE_CONTOURS);
    assert_eq!(subpaths(drawn), UNITED_CONTOURS);
    // One font file at two instances: opsz follows the size, wght the style.
    let fonts: Vec<&str> = graph.fonts.iter().map(|f| f.axes.as_str()).collect();
    assert_eq!(
        fonts,
        [
            "opsz 56, SOFT 0, wght 400, WONK 1",
            "opsz 72, SOFT 0, wght 600, WONK 1"
        ]
    );
}

/// Three independent renders, each on a fresh device, give the same bits; the record names
/// the font file by its hash.
#[test]
fn a_text_frame_is_bit_identical_across_three_renders() {
    let doc = document(false);
    let runs: Vec<(Frame, Vec<u8>, String)> = (0..3)
        .map(|_| {
            let (frame, record) = render(&doc, 0);
            let png = frame.png().unwrap();
            (frame, png, record.to_json().unwrap())
        })
        .collect();
    let (first, png, record) = &runs[0];
    for (frame, other_png, other_record) in &runs[1..] {
        assert_eq!(bits(&frame.linear), bits(&first.linear));
        assert_eq!(bits(&frame.encoded), bits(&first.encoded));
        assert_eq!(blake3::hash(other_png), blake3::hash(png));
        assert_eq!(other_record, record);
    }
    let hash = document(false).assets["serif"].hash.clone().unwrap();
    assert!(record.contains(hash.as_str()), "{record}");
    assert!(record.contains("harfrust 0.12.0"), "{record}");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(dir.join("text-frame.png"), png).unwrap();
    std::fs::write(dir.join("text-frame.render.json"), record).unwrap();
}

/// A full-size sheet of Fraunces, as the type sheets set it: some 700 glyphs, many tiles
/// shared by several contour segments. Vello writes a tile's segments in the order threads
/// reach an atomic counter and sums their coverage in that order; in f32 that sum depended
/// on the order, and a few pixels changed a coverage level from run to run (ADR 0039). The
/// patched fine shader sums in fixed point, so the order no longer matters.
#[test]
fn a_full_sheet_of_text_is_bit_identical_across_five_renders() {
    let doc = parse_document(SHEET).unwrap();
    let first = render(&doc, 0).0;
    for _ in 1..5 {
        let again = render(&doc, 0).0;
        let differ = bits(&again.linear)
            .iter()
            .zip(bits(&first.linear))
            .filter(|(a, b)| **a != *b)
            .count();
        assert_eq!(
            differ, 0,
            "{differ} channel values differ between two renders"
        );
    }
}

/// Ink per pixel, 0–1, from the green channel of the linear frame: (L − ground) / (ink −
/// ground). Linear blending makes it the pixel's coverage.
fn ink(frame: &Frame, ground: f32, ink: f32) -> Vec<f64> {
    frame
        .linear
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| f64::from((p[1] - ground) / (ink - ground)))
        .collect()
}

/// Ink per column over the line's rows (the caps block stays out), at one sample per pixel:
/// the rasterizer's own coverage, where the glyphs' placement is measured.
fn columns(doc: &Document, frame: i64) -> Vec<f64> {
    let solution = atelier_solver::solve(doc).unwrap();
    let scene = atelier_eval::evaluate(doc, &solution, frame).unwrap();
    let mut graph = compile(&scene, &assets()).unwrap();
    for node in &mut graph.nodes {
        if let Op::Vector { supersample, .. } = &mut node.op {
            *supersample = None;
        }
    }
    let f = Renderer::new().unwrap().render(&graph).unwrap();
    let w = f.width as usize;
    let mut col = vec![0.0; w];
    for (i, c) in ink(&f, decode(0xef), decode(0x13)).iter().enumerate() {
        if (200..320).contains(&(i / w)) {
            col[i % w] += c;
        }
    }
    col
}

/// Positions are subpixel: a quarter-pixel move of x moves each glyph's ink a quarter pixel.
/// Glyphs are told apart by the blank columns between them, at both ends of the move. The
/// placement is measured on the rasterizer's own coverage: the resolve filter (ADR 0069)
/// spreads ink two pixels and its negative lobes into the gaps; the supersampled frame's
/// positions are the edge gate's, against the reference's exact glyphs.
///
/// Measured on Metal (2026-10-24): over x + k/20 px, k = 0…20, each glyph's centroid lands
/// within 0.035 px of where it should, the mean over glyphs within 0.0032 px; the whole move
/// (1 px) is exact. Vello's coverage of overlapping contours is not exactly translation
/// invariant (ADR 0037); A2.5's edge gate takes it from here.
#[test]
fn a_quarter_pixel_move_moves_each_glyph_a_quarter_pixel() {
    let doc = document(false);
    let (still, quarter, whole) = (
        columns(&doc, 0),
        columns(&doc, QUARTER_PX),
        columns(&doc, 4 * QUARTER_PX),
    );
    let span: Vec<bool> = still.iter().zip(&whole).map(|(a, b)| a + b > 0.0).collect();
    let mut glyphs = Vec::new();
    let mut x = 0;
    while x < span.len() {
        if span[x] {
            let start = x;
            while x < span.len() && span[x] {
                x += 1;
            }
            glyphs.push(start..x);
        } else {
            x += 1;
        }
    }
    assert!(glyphs.len() > 20, "{} glyph runs", glyphs.len());
    let centroid = |c: &[f64], r: &std::ops::Range<usize>| {
        let mass: f64 = c[r.clone()].iter().sum();
        #[expect(clippy::cast_precision_loss, reason = "x < 1280")]
        let moment: f64 = r.clone().map(|x| c[x] * x as f64).sum();
        moment / mass
    };
    let errors: Vec<f64> = glyphs
        .iter()
        .map(|r| centroid(&quarter, r) - centroid(&still, r) - 0.25)
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "a few dozen runs")]
    let mean = errors.iter().sum::<f64>() / errors.len() as f64;
    let worst = errors.iter().fold(0.0f64, |m, e| m.max(e.abs()));
    assert!(mean.abs() < 0.005, "mean error {mean} px");
    assert!(worst < 0.05, "worst glyph error {worst} px");
    for r in &glyphs {
        let shift = centroid(&whole, r) - centroid(&still, r);
        assert!((shift - 1.0).abs() < 1e-3, "a whole pixel moved {shift} px");
    }
}

/// Gamma-correct coverage (ADR 0037): the compositor blends coverage in linear light, so the
/// light a glyph takes from the frame equals its covered area whatever its polarity. Blending
/// the same coverage in sRGB code values, as browsers do, would make dark text on a light
/// ground heavier and light text on a dark ground lighter.
#[test]
fn coverage_conserves_light_in_both_polarities() {
    let (paper, dark) = (decode(0xef), decode(0x13));
    let (light_ground, _) = render(&document(false), 0);
    let (dark_ground, _) = render(&document(true), 0);
    let dark_on_light = ink(&light_ground, paper, dark);
    let light_on_dark = ink(&dark_ground, dark, paper);
    let area = |v: &[f64]| v.iter().sum::<f64>();
    let (a, b) = (area(&dark_on_light), area(&light_on_dark));
    // The same coverage, read back from either polarity, within f32 rounding.
    assert!(
        (a - b).abs() / a < 1e-4,
        "dark on light {a} px², light on dark {b} px²"
    );

    // What sRGB-space blending would show: c mixes the code values, not the light.
    // The sRGB curve (IEC 61966-2-1) on the measurement side only; it never touches a frame.
    let encode = |l: f64| {
        if l <= 0.003_130_8 {
            12.92 * l
        } else {
            1.055 * l.powf(1.0 / 2.4) - 0.055
        }
    };
    let decode_code = |v: f64| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let srgb_ink = |c: f64, ground: f32, ink: f32| {
        let (g, i) = (f64::from(ground), f64::from(ink));
        let mixed = c * encode(i) + (1.0 - c) * encode(g);
        (decode_code(mixed) - g) / (i - g)
    };
    let heavier: f64 = dark_on_light
        .iter()
        .map(|&c| srgb_ink(c, paper, dark))
        .sum();
    let lighter: f64 = light_on_dark
        .iter()
        .map(|&c| srgb_ink(c, dark, paper))
        .sum();
    assert!(
        heavier > 1.05 * a,
        "sRGB blending: dark on light {heavier} vs {a}"
    );
    assert!(
        lighter < 0.95 * a,
        "sRGB blending: light on dark {lighter} vs {a}"
    );
    let report = format!(
        "covered area {a:.3} px²\nlight on dark {b:.3} px²\nsRGB blend, dark on light {heavier:.3} px² ({:+.2} %)\nsRGB blend, light on dark {lighter:.3} px² ({:+.2} %)\n",
        100.0 * (heavier / a - 1.0),
        100.0 * (lighter / a - 1.0)
    );
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(dir.join("text-frame.gamma.txt"), report).unwrap();
}
