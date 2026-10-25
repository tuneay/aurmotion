//! Golden frames (ADR 0056) and the engine's gates measured on them: edge accuracy against the
//! CPU reference (ADR 0055) and hairline flicker (ADR 0057).
//!
//! The golden frames' hashes are kept per backend in `golden.txt`. A hash that changes fails;
//! recording is a deliberate act (`ATELIER_BLESS=1`), never a threshold loosened. The edge and
//! flicker measurements are written to `target/tmp/`. The tests hold the measurement to
//! account (the reference is right, the thresholds admit an exact rasterizer behind 8-bit
//! coverage) and the renderer to the Vello gate's decision (ADR 0060, ADR 0063): curves
//! flattened on the CPU, the fine shader's vertical edges mended and every path's subpaths
//! united before the rasterizer, all seven golden frames pass the edge gate and the moving
//! text the flicker gate.

use std::fmt::Write as _;
use std::path::PathBuf;

use atelier_doc::{Document, parse_document};
use atelier_engine::exposure::frame_graph;
use atelier_engine::gate::{
    EDGE_MAX, EDGE_MEAN, FLICKER_MAX, RowLight, edge_error, edge_line, flicker_line,
};
use atelier_engine::reference::{Reference, reference, reference_at};
use atelier_render::{
    Assets, FLATTEN_TOLERANCE, FillRule, GRID_BITS, PathEl, RenderGraph, Renderer, decode, flatten,
    united,
};

use crate::gates::tmp;
use crate::text;

const POLYGON: &[u8] = include_bytes!("polygon.svg");
const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";

/// A golden frame: a document, its assets and a frame number.
struct Golden {
    name: String,
    doc: Document,
    assets: Assets,
    frame: i64,
}

impl Golden {
    fn graph(&self) -> RenderGraph {
        exposed(&self.doc, &self.assets, self.frame)
    }
}

/// Frame `frame` of `doc` as the engine renders it: its text and moving layers supersampled
/// (ADR 0069), under the document's shutter (closed without one).
pub(crate) fn exposed(doc: &Document, assets: &Assets, frame: i64) -> RenderGraph {
    let solution = atelier_solver::solve(doc).unwrap();
    frame_graph(doc, &solution, frame, assets).unwrap()
}

/// The golden set (ADR 0056):
/// - `first-frame`: a curved mark on paper; the fade's first, middle and last frames.
/// - `polygon-frame`: the same film with a star of straight edges: nothing to flatten.
/// - `text-frame`: two lines of Fraunces, at rest and a quarter pixel on.
/// - `text-sheet`: a full sheet, some 700 glyphs.
/// - `primitives`: A3.3's techniques, one frame each (ADR 0084–0086, `crate::primitives`).
/// - `space`, `shutter`, `grain`: schema 2's fields read (3.3b, ADR 0095, `crate::schema2`): a
///   layout of `align` and `gap` at rest and in its subtitle's exit, the squares under a 172.8°
///   shutter, the text frame under the film's grain.
fn golden_set() -> Vec<Golden> {
    let first = || crate::document();
    let polygon = || {
        let mut assets = Assets::new();
        let hash = assets.insert(POLYGON.to_vec());
        let json = String::from_utf8(include_bytes!("first-frame.json").to_vec())
            .unwrap()
            .replace(SPARKLE_HASH, &hash);
        (parse_document(json.as_bytes()).unwrap(), assets)
    };
    let fraunces = || {
        let mut assets = Assets::new();
        assets.insert(text::font());
        assets
    };
    let mut set = Vec::new();
    for frame in [0, crate::MID_FADE, 59] {
        set.push(("first-frame", first(), crate::assets(), frame));
    }
    let (doc, assets) = polygon();
    set.push(("polygon-frame", doc, assets, 0));
    for frame in [0, 30] {
        set.push((
            "text-frame",
            parse_document(text::DOC).unwrap(),
            fraunces(),
            frame,
        ));
    }
    set.push((
        "text-sheet",
        parse_document(text::SHEET).unwrap(),
        fraunces(),
        0,
    ));
    for (name, frame) in crate::primitives::FRAMES {
        set.push((
            name,
            crate::primitives::document(),
            crate::primitives::assets(),
            frame,
        ));
    }
    let (doc, assets) = crate::schema2::space();
    for frame in [0, crate::schema2::SPACE_EXIT] {
        set.push(("space", doc.clone(), assets.clone(), frame));
    }
    let (doc, assets) = crate::schema2::shuttered(172_800);
    set.push(("shutter", doc, assets, crate::schema2::SHUTTERED));
    set.push(("grain", crate::schema2::grained_text(), fraunces(), 0));
    // The film camera (ADR 0096): the pan into the cut, the cut's frame, the pull-out.
    for frame in [20, 32, 100] {
        set.push((
            "camera",
            crate::camera::document(),
            crate::camera::assets(),
            frame,
        ));
    }
    set.into_iter()
        .map(|(name, doc, assets, frame)| Golden {
            name: format!("{name} {frame}"),
            doc,
            assets,
            frame,
        })
        .collect()
}

fn golden_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/frames/golden.txt")
}

/// Frame hashes are kept per backend: the backend and the adapter (`cekirdek-mimari.md` §7).
/// The OS build and the driver go into the recording's comment.
fn backend_key(renderer: &Renderer, graph: &RenderGraph) -> (String, String) {
    let r = renderer.record(graph);
    (
        format!("{} | {}", r.backend, r.adapter),
        format!("driver {:?} {:?}, {}", r.driver, r.driver_info, r.os_build),
    )
}

/// Every golden frame keeps its hash on this backend; a missing backend or a changed hash fails.
/// `ATELIER_BLESS=1` rewrites this backend's lines instead: the diff is the change.
#[test]
fn golden_frames_keep_their_hashes_on_this_backend() {
    let mut renderer = Renderer::new().unwrap();
    let set = golden_set();
    let mut key = None;
    let mut hashes = Vec::new();
    for g in &set {
        let graph = g.graph();
        key.get_or_insert_with(|| backend_key(&renderer, &graph));
        let frame = renderer.render(&graph).unwrap();
        hashes.push((g.name.clone(), frame.hash().to_string()));
    }
    let (key, recorded_on) = key.unwrap();
    let path = golden_file();
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mine = |line: &str| line.starts_with(&format!("{key} | "));
    let note = format!("# {key}: recorded with {recorded_on}");
    if std::env::var_os("ATELIER_BLESS").is_some() {
        let mut out: Vec<String> = text
            .lines()
            .filter(|l| !mine(l) && !l.starts_with(&format!("# {key}: ")))
            .map(str::to_owned)
            .collect();
        out.push(note);
        out.extend(hashes.iter().map(|(n, h)| format!("{key} | {n} | {h}")));
        std::fs::write(&path, out.join("\n") + "\n").unwrap();
        return;
    }
    let recorded: Vec<(String, String)> = text
        .lines()
        .filter(|l| mine(l))
        .filter_map(|l| {
            let mut parts = l.rsplitn(3, " | ");
            let hash = parts.next()?.to_owned();
            let name = parts.next()?.to_owned();
            Some((name, hash))
        })
        .collect();
    assert!(
        !recorded.is_empty(),
        "no golden frames for `{key}` in {}; record them deliberately with \
         `ATELIER_BLESS=1 cargo test -p atelier-engine --test frames golden_frames` (ADR 0056)",
        path.display()
    );
    let changed: Vec<String> = hashes
        .iter()
        .filter(|(n, h)| recorded.iter().find(|(rn, _)| rn == n).map(|(_, rh)| rh) != Some(h))
        .map(|(n, h)| format!("{n}: now {h}"))
        .collect();
    assert!(
        changed.is_empty() && recorded.len() == hashes.len(),
        "golden frames changed on `{key}` ({recorded_on}):\n{}\nIf the change is meant, \
         re-record with ATELIER_BLESS=1 and say why in the commit (ADR 0056).",
        changed.join("\n")
    );
}

/// Pixels of `frame` more than the gate's level from `reference` in some channel.
fn pixels_over_the_gate(frame: &atelier_render::Frame, reference: &Reference) -> usize {
    frame
        .linear
        .as_chunks::<4>()
        .0
        .iter()
        .zip(reference.linear.as_chunks::<4>().0)
        .filter(|(f, r)| (0..3).any(|c| (f64::from(f[c]) - r[c]).abs() > EDGE_MAX))
        .count()
}

/// Edge accuracy (`render-mimarisi.md` §12): every golden frame against its CPU reference.
/// - The reference converges: 256 against 1024 sample lines per row.
/// - The thresholds admit an exact rasterizer behind 8-bit coverage: the reference with its
///   coverage rounded to 8 bits passes on every frame.
/// - Vello is that rasterizer on straight edges and, with its curves flattened on the CPU
///   (ADR 0060) and every path's subpaths united (ADR 0063), on the mark and on text: all
///   seven golden frames pass, and the test asks for it (the ratchet). The measurement is
///   `target/tmp/edge-accuracy.txt`.
#[test]
fn edge_accuracy_is_measured_against_the_cpu_reference() {
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    for g in golden_set() {
        // WGSL has no CPU twin: a frame's shader ground and the film's grain are left out of
        // both (ADR 0071, 0095).
        let mut graph = g.graph();
        graph
            .nodes
            .retain(|n| !matches!(n.op, atelier_render::Op::Shader { .. }));
        graph.grain = None;
        let frame = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let gpu = edge_error(&frame, &exact);
        let line = edge_line(&g.name, &gpu);
        let _ = writeln!(
            report,
            "{} {}: {}; {} px over the gate",
            if line.passed { "pass" } else { "FAIL" },
            g.name,
            line.measured,
            pixels_over_the_gate(&frame, &exact)
        );
        let ideal = edge_error(&reference_at(&graph, 256, Some(255)).frame(), &exact);
        let _ = writeln!(
            report,
            "  exact 8-bit coverage: linear mean {:.5} max {:.5}; sRGB codes mean {:.2} max {:.2}",
            ideal.linear_mean, ideal.linear_max, ideal.mean, ideal.max
        );
        assert!(
            ideal.linear_mean <= EDGE_MEAN && ideal.linear_max <= EDGE_MAX,
            "{}: the thresholds must admit exact 8-bit coverage: {ideal:?}",
            g.name
        );
        assert!(line.passed, "{}", line.measured);
        if g.name == "first-frame 0" {
            let fine = reference_at(&graph, 1024, None);
            let worst = fine
                .linear
                .iter()
                .zip(&exact.linear)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            let _ = writeln!(
                report,
                "  reference, 256 against 1024 sample lines: {worst:.2e}"
            );
            assert!(worst < 2e-4, "the reference does not converge: {worst}");
        }
    }
    std::fs::write(tmp().join("edge-accuracy.txt"), &report).unwrap();
}

/// Hairline flicker (`render-mimarisi.md` §12): `text-frame.json`'s line slides 1 px over 4 s,
/// a 120th of a pixel a frame. Each row's light should hold; the measurement is
/// `target/tmp/hairline-flicker.txt`. The exact reference holds it to a few millionths, exact
/// 8-bit coverage within the threshold, and so does Vello since ADR 0060 (0.077, from 0.178).
#[test]
fn hairline_flicker_is_measured_on_moving_text() {
    let doc = parse_document(text::DOC).unwrap();
    let mut assets = Assets::new();
    assets.insert(text::font());
    let mut renderer = Renderer::new().unwrap();
    let (mut gpu, mut exact, mut ideal) = (RowLight::new(), RowLight::new(), RowLight::new());
    for n in 0..=120 {
        let graph = exposed(&doc, &assets, n);
        gpu.push(&renderer.render(&graph).unwrap());
        ideal.push_reference(&reference_at(&graph, 256, Some(255)));
        if n < 8 {
            exact.push_reference(&reference(&graph));
        }
    }
    let lines = [
        flicker_line("text-frame 0..=120, Vello", &gpu.worst()),
        flicker_line("text-frame 0..=120, exact 8-bit coverage", &ideal.worst()),
        flicker_line("text-frame 0..8, exact coverage", &exact.worst()),
    ];
    let mut report = String::new();
    for l in &lines {
        let _ = writeln!(
            report,
            "{} {}",
            if l.passed { "pass" } else { "FAIL" },
            l.measured
        );
    }
    std::fs::write(tmp().join("hairline-flicker.txt"), &report).unwrap();
    assert!(exact.worst().worst < 1e-4, "{report}");
    assert!(ideal.worst().worst <= FLICKER_MAX, "{report}");
    assert!(gpu.worst().worst <= FLICKER_MAX, "{report}");
}

/// A reveal whose typing ends before its glide (T70): "Ölç her" is the chunk, "kare" is typed
/// by 534 ms, and the line glides on to 780 ms. Between the two, the whole line only moves, at
/// `ease.glide`'s slowing tail: sub-pixel steps, what the flicker gate is for.
const GLIDE: &str = r##"{
  "schema": 1,
  "nodes": {
    "film": { "kind": "film", "genre": "brand", "narrative_contract": "Bir satır yerine süzülür.",
      "language": "tr", "canvas": { "width_px": 1280, "height_px": 720 }, "fps": { "num": 60, "den": 1 },
      "background": "color.paper", "timing": { "mode": "hug" }, "arrange": "parallel" },
    "line": { "kind": "layer", "parent": "film", "order": "a", "use": "text@1", "text_role": "read",
      "timing": { "mode": "fixed", "duration": { "ms": 2000 } },
      "props": { "text": { "text": "Ölç her kare" }, "style": { "token": "type.card" },
        "color": { "token": "color.ink" }, "align": { "enum": "center" }, "x": { "px": 640 }, "y": { "px": 360 } },
      "motions": { "enter": { "role": "enter", "curve": "ease.glide", "duration": { "ms": 780 },
        "cause": "Test", "props": { "style": { "enum": "reveal" } } } },
      "keyframes": {} }
  },
  "constraints": {},
  "tokens": {
    "color.paper": { "kind": "color", "srgb": "#f1ece2", "source": "document" },
    "color.ink": { "kind": "color", "srgb": "#17150f", "source": "document" },
    "ease.glide": { "kind": "bezier", "x1_milli": 0, "y1_milli": 250, "x2_milli": 0, "y2_milli": 950, "min_ms": 360, "max_ms": 780, "source": "atelier.motion@1" },
    "type.card": { "kind": "type", "font": "fraunces", "size_px": 84, "weight": 600, "tracking_milli_em": -12, "line_height_milli": 1040, "source": "document" }
  },
  "assets": { "fraunces": { "kind": "font", "hash": "20a7176f5b5732683073e8b2d54adcbcc845659ce4104b5133552fe6cf73d20c", "note": "Fraunces, SIL OFL 1.1" } },
  "locks": {}
}"##;

/// The glide's flicker (ADR 0085): frames 33–47 at 60 fps, the line whole and gliding home on
/// ever smaller sub-pixel steps, then at rest. Each row's light should hold; the measurement
/// is in `target/tmp/glide-flicker.txt`.
#[test]
fn a_gliding_line_keeps_its_light() {
    let doc = parse_document(GLIDE.as_bytes()).unwrap();
    let mut assets = Assets::new();
    assets.insert(text::font());
    let mut renderer = Renderer::new().unwrap();
    let (mut gpu, mut ideal) = (RowLight::new(), RowLight::new());
    let mut moved = Vec::new();
    for n in 33..=52 {
        let graph = exposed(&doc, &assets, n);
        let frame = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let e = edge_error(&frame, &exact);
        assert!(e.linear_max <= EDGE_MAX, "frame {n}: {e:?}");
        moved.push(frame.hash().to_string());
        gpu.push(&frame);
        ideal.push_reference(&reference_at(&graph, 256, Some(255)));
    }
    // The line moves until the glide's end at frame 47 (780 ms), then holds.
    assert!(moved[..15].windows(2).all(|w| w[0] != w[1]));
    assert!(moved[14..].windows(2).all(|w| w[0] == w[1]));
    let (v, i) = (gpu.worst(), ideal.worst());
    let report = format!(
        "{}\n  {}\n",
        flicker_line("glide 33..=52, Vello", &v).measured,
        flicker_line("glide 33..=52, exact 8-bit coverage", &i).measured
    );
    std::fs::write(tmp().join("glide-flicker.txt"), &report).unwrap();
    assert!(v.worst <= FLICKER_MAX, "{report}");
}

const SLIDE: &[u8] = include_bytes!("slide-frame.json");
/// Two squares in one path, both wound the same way. `viewBox` 20 at size 205 puts every edge
/// on a half pixel at frame 0 (640 − 102.5 = 537.5).
const DISJOINT_SQUARES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M0 0H9V9H0Z M11 11H20V20H11Z" fill="#000"/></svg>"##;
/// The same, overlapping over `[8, 12]²`.
const OVERLAPPING_SQUARES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M0 0H12V12H0Z M8 8H20V20H8Z" fill="#000"/></svg>"##;

/// `slide-frame.json` with `svg` as its mark: the mark slides 1 px over 4 s.
fn sliding(svg: &str) -> (Document, Assets) {
    let mut assets = Assets::new();
    let hash = assets.insert(svg.as_bytes().to_vec());
    let json = String::from_utf8(SLIDE.to_vec())
        .unwrap()
        .replace(SPARKLE_HASH, &hash);
    (parse_document(json.as_bytes()).unwrap(), assets)
}

/// The fine shader's vertical edges (ADR 0060): two axis-aligned squares slide 1 px over 4 s.
/// Before the patch, Vello's coverage of a vertical edge was off by up to 3.6 levels of 255,
/// differently at each subpixel position: the row light flickered by 0.0202 where exact 8-bit
/// coverage's flickers by 0.0034. Now every frame passes the edge gate, and the flicker is
/// exact 8-bit coverage's within one level of one edge pixel. The measurement is
/// `target/tmp/sliding-squares.txt`.
#[test]
fn axis_aligned_edges_hold_at_every_subpixel_offset() {
    let (doc, assets) = sliding(DISJOINT_SQUARES);
    let mut renderer = Renderer::new().unwrap();
    let (mut gpu, mut ideal) = (RowLight::new(), RowLight::new());
    let mut worst = 0.0f64;
    for n in 0..=120 {
        let graph = exposed(&doc, &assets, n);
        let frame = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let e = edge_error(&frame, &exact);
        assert!(e.linear_max <= EDGE_MAX, "frame {n}: {e:?}");
        worst = worst.max(e.linear_max);
        gpu.push(&frame);
        ideal.push_reference(&reference_at(&graph, 256, Some(255)));
    }
    let (v, i) = (gpu.worst(), ideal.worst());
    let report = format!(
        "disjoint squares 0..=120: worst edge linear max {worst:.5}; {}\n  exact 8-bit \
         coverage: {}\n",
        flicker_line("Vello", &v).measured,
        flicker_line("exact 8-bit", &i).measured
    );
    std::fs::write(tmp().join("sliding-squares.txt"), &report).unwrap();
    assert!(
        v.worst <= FLICKER_MAX && v.worst <= i.worst + EDGE_MAX,
        "{report}"
    );
}

/// Overlapping subpaths of one fill (ADR 0061, ADR 0063). Vello sums each subpath's signed
/// area per pixel and clamps, so a pixel that two same-wound subpaths both cover partly would
/// count their overlap twice where the exact union counts it once: before ADR 0063 the
/// overlapping squares missed the gate at the overlap's two corners by the overlap's quarter
/// of the pixel times the contrast (0.2202). United before the rasterizer, they pass like the
/// disjoint ones, with exact 8-bit coverage's own error.
#[test]
fn overlapping_subpaths_are_united_before_the_rasterizer() {
    let mut renderer = Renderer::new().unwrap();
    // Paper #f2efe8 over ink #141311 in channel 0, in linear light: what the double count
    // was worth.
    let double_count = 0.25 * f64::from(decode(0xf2) - decode(0x14));
    assert!(
        double_count > 0.22 && double_count < 0.221,
        "{double_count}"
    );
    for svg in [DISJOINT_SQUARES, OVERLAPPING_SQUARES] {
        let (doc, assets) = sliding(svg);
        let graph = exposed(&doc, &assets, 0);
        let frame = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let e = edge_error(&frame, &exact);
        let over = pixels_over_the_gate(&frame, &exact);
        // Within f32's own precision of exact 8-bit coverage's error: the frame is f32.
        let ideal = edge_error(&reference_at(&graph, 256, Some(255)).frame(), &exact);
        assert!(
            over == 0 && e.linear_max <= EDGE_MAX && e.linear_max <= ideal.linear_max + 1e-6,
            "{over} px over the gate, {e:?} against exact 8-bit coverage's {ideal:?}"
        );
    }
}

/// The union's grid (ADR 0063): `i_overlay` snaps every vertex to a 29-bit integer grid of
/// the path's bounds, whose pitch is `2^(⌈log₂ r⌉ − 29)` px for a path of half extent `r`.
/// A chord's end moves at most half a pitch along each axis, `pitch / √2`; an intersection of
/// two snapped chords lies within that of each original chord and is snapped once more, so no
/// vertex the union returns lies farther than `√2 · pitch` from a chord that went in.
/// Measured on every distinct glyph of `text-frame.json`'s two settings, at the glyph's own
/// origin as the graph unites it. The measurement, with the time the union takes per glyph,
/// is `target/tmp/glyph-union.txt`.
#[test]
fn the_union_moves_no_chord_past_its_grid() {
    let font = text::font();
    let mut report = String::new();
    let mut worst = 0.0f64;
    let mut worst_ratio = 0.0f64;
    // `text-frame.json`'s `type.line` and `type.caps`.
    let settings = [
        ("type.line", 56.0, 400, 0, 1200),
        ("type.caps", 72.0, 600, -10, 1000),
    ];
    for (name, size_px, weight, tracking, line_height) in settings {
        let block = atelier_text::set(
            &font,
            &atelier_text::Setting {
                text: if name == "type.line" {
                    "Pijamalı hasta yağız şoföre çabucak güvendi."
                } else {
                    "İSTANBUL’DA FİYAT\nfiyat, ofis, kâğıt"
                },
                language: "tr",
                size_px,
                weight,
                tracking_milli_em: tracking,
                line_height_milli: line_height,
                align: atelier_text::Align::Center,
                optical_px: size_px,
            },
        )
        .unwrap();
        let scale = block.scale;
        let (mut glyphs, mut united_glyphs, mut merged) = (0, 0, 0);
        let mut micros = 0u32;
        let mut moved = 0.0f64;
        let mut ratio = 0.0f64;
        for outline in block.outlines.values().filter(|o| !o.is_empty()) {
            let source: Vec<PathEl> = outline
                .iter()
                .map(|seg| match seg.map(|p| [scale * p[0], -scale * p[1]]) {
                    atelier_text::Seg::Move(p) => PathEl::MoveTo(p),
                    atelier_text::Seg::Line(p) => PathEl::LineTo(p),
                    atelier_text::Seg::Quad(c, p) => PathEl::QuadTo(c, p),
                    atelier_text::Seg::Cubic(c1, c2, p) => PathEl::CubicTo(c1, c2, p),
                    atelier_text::Seg::Close => PathEl::Close,
                })
                .collect();
            let chords = flatten(&source, FLATTEN_TOLERANCE);
            let started = std::time::Instant::now();
            let out = united(&source, FillRule::NonZero, FLATTEN_TOLERANCE);
            micros += u32::try_from(started.elapsed().as_micros()).unwrap();
            glyphs += 1;
            let subpaths =
                |p: &[PathEl]| p.iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count();
            if subpaths(&out) < subpaths(&chords) {
                merged += 1;
            }
            let area = |p: &[PathEl]| polygon_area(p);
            if (area(&out) - area(&chords)).abs() > 1e-9 {
                united_glyphs += 1;
            }
            // The grid's pitch from the chords' bounds, as the adapter sets it: the half
            // extent rounded up to a power of two, over 2^29.
            let box_ = bounds(&chords);
            let half = ((box_[2] - box_[0]) / 2.0).max((box_[3] - box_[1]) / 2.0);
            // `half` is a few to a few hundred px: its log is a small integer.
            #[expect(clippy::cast_possible_truncation, reason = "⌈log₂ half⌉ is at most 12")]
            let exponent = half.log2().ceil() as i32;
            let pitch = 2f64.powi(exponent - i32::try_from(GRID_BITS).unwrap());
            let allowed = pitch * std::f64::consts::SQRT_2;
            let segments = segments(&chords);
            for el in &out {
                if let PathEl::MoveTo(p) | PathEl::LineTo(p) = *el {
                    let off = segments
                        .iter()
                        .map(|(a, b)| distance(p, *a, *b))
                        .fold(f64::INFINITY, f64::min);
                    moved = moved.max(off);
                    ratio = ratio.max(off / allowed);
                }
            }
        }
        let _ = writeln!(
            report,
            "{name} {size_px} px: {glyphs} distinct glyphs, {merged} with pieces merged, \
             {united_glyphs} with ink that overlapped; union {:.0} µs a glyph; a vertex moved at \
             most {moved:.2e} px off its chord, {ratio:.2} of what its grid allows",
            f64::from(micros) / f64::from(glyphs.max(1))
        );
        worst = worst.max(moved);
        worst_ratio = worst_ratio.max(ratio);
    }
    std::fs::write(tmp().join("glyph-union.txt"), &report).unwrap();
    assert!(worst_ratio <= 1.0, "{report}");
    assert!(worst < FLATTEN_TOLERANCE / 1000.0, "{report}");
}

/// `[left, top, right, bottom]` of a line path's points.
fn bounds(path: &[PathEl]) -> [f64; 4] {
    path.iter()
        .filter_map(|el| match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(p),
            _ => None,
        })
        .fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            },
        )
}

/// A closed line path's segments, each subpath's closing one included.
fn segments(path: &[PathEl]) -> Vec<([f64; 2], [f64; 2])> {
    let (mut out, mut start, mut at) = (Vec::new(), [0.0; 2], [0.0; 2]);
    for el in path {
        match *el {
            PathEl::MoveTo(p) => (start, at) = (p, p),
            PathEl::LineTo(p) => {
                out.push((at, p));
                at = p;
            }
            PathEl::Close => {
                out.push((at, start));
                at = start;
            }
            PathEl::QuadTo(..) | PathEl::CubicTo(..) => panic!("a curve among chords"),
        }
    }
    out
}

/// The area a closed line path covers, every subpath's signed area summed.
fn polygon_area(path: &[PathEl]) -> f64 {
    let mut sum = 0.0;
    for (a, b) in segments(path) {
        sum += a[0] * b[1] - b[0] * a[1];
    }
    (sum / 2.0).abs()
}

/// The distance from `p` to the segment `a b`.
fn distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    (ex * ex + ey * ey).sqrt()
}

/// Code-backed paths (ADR 0046, ADR 0063): `burst@1`'s rays are separate paths of one layer,
/// joined into one fill and united like any other. Their frames pass the edge gate; the
/// measurement is `target/tmp/burst-edges.txt`.
#[test]
fn code_backed_paths_pass_the_edge_gate() {
    let doc = crate::burst::document();
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    for frame in [
        crate::burst::MID_ENTER,
        crate::burst::HOLD,
        crate::burst::MID_EXIT,
    ] {
        let graph = exposed(&doc, &Assets::new(), frame);
        let drawn = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let line = edge_line(&format!("burst-frame {frame}"), &edge_error(&drawn, &exact));
        let _ = writeln!(
            report,
            "{} {}; {} px over the gate",
            if line.passed { "pass" } else { "FAIL" },
            line.measured,
            pixels_over_the_gate(&drawn, &exact)
        );
        assert!(line.passed, "{}", line.measured);
    }
    std::fs::write(tmp().join("burst-edges.txt"), &report).unwrap();
}

/// The mean and largest difference of two luma planes over `edge` pixels, in 8-bit luma codes.
fn luma_error(a: &atelier_media::Planes, b: &atelier_media::Planes, edge: &[bool]) -> (f64, f64) {
    let scale = f64::from(1u32 << (a.layout.bits() - 8));
    let (mut sum, mut max, mut n) = (0.0, 0.0f64, 0u32);
    for (i, _) in edge.iter().enumerate().filter(|(_, e)| **e) {
        let e = f64::from(a.y[i].abs_diff(b.y[i])) / scale;
        sum += e;
        max = max.max(e);
        n += 1;
    }
    (sum / f64::from(n.max(1)), max)
}

/// CRF 10's watch (ADR 0040, ADR 0055, ADR 0064): `text-frame.json`'s first second through
/// both codecs, its first frame decoded and its luma measured on the edge pixels, against our
/// frame's luma (the codec's error) and against the CPU reference's (all of it). Since
/// ADR 0063 the rasterizer's error is 0.22 luma codes and no lossy CRF reaches it, so the
/// watch holds the encoder to the knee the sweep found (`examples/crf_sweep`): the mean edge
/// error under one 8-bit code, the unit the edge gate is built on, and the worst edge pixel
/// under [`H264_WORST`], twice the plateau before the cliff (4–6 codes at CRF 6–11, 44–48
/// from CRF 12). ProRes has no CRF; what its error means for the delivery format is a
/// founder's decision, so its line is measured and written, not asserted. Luma, because
/// chroma's subsampling is the format's, not the encoder's quality. The measurement is
/// `target/tmp/encoded-edges.txt`.
#[test]
fn encoded_edges_are_measured_against_the_reference() {
    use atelier_media::dither::{Dither, Rounding};
    use atelier_media::{Codec, Ffmpeg, Layout, ycbcr, ycbcr_with};
    let doc = parse_document(text::DOC).unwrap();
    let mut assets = Assets::new();
    assets.insert(text::font());
    let mut renderer = Renderer::new().unwrap();
    let ffmpeg = Ffmpeg::system().unwrap();
    let graph = exposed(&doc, &assets, 0);
    let ours = renderer.render(&graph).unwrap().rgb16();
    let exact = reference(&graph);
    let mut report = String::new();
    for codec in [Codec::H264, Codec::ProRes422Hq] {
        let out = tmp().join(format!("encoded-edges.{}", codec.extension()));
        atelier_engine::render_video(&doc, 0..30, &assets, &mut renderer, &ffmpeg, codec, &out)
            .unwrap();
        let decoded = ffmpeg
            .decoder(&out, codec.layout())
            .unwrap()
            .sized(1280, 720)
            .next_frame()
            .unwrap()
            .unwrap();
        // What the encoder was given: 8 bits dithered where the frame has a slow gradient
        // (ADR 0069), none of it on these edges.
        let our_planes = match codec.layout() {
            Layout::Yuv420p8 => ycbcr_with(
                &ours,
                1280,
                720,
                Layout::Yuv420p8,
                &Dither::of(&ours, 1280, 720),
            ),
            Layout::Yuv422p10 => ycbcr_with(&ours, 1280, 720, Layout::Yuv422p10, &Rounding),
        }
        .unwrap();
        let reference_planes = ycbcr(&exact.rgb16(), 1280, 720, codec.layout()).unwrap();
        let encoder = luma_error(&decoded, &our_planes, &exact.edge);
        let total = luma_error(&decoded, &reference_planes, &exact.edge);
        let raster = luma_error(&our_planes, &reference_planes, &exact.edge);
        let _ = writeln!(
            report,
            "{codec:?}: decoded against our frame mean {:.2} max {:.2}; against the reference \
             mean {:.2} max {:.2}; our frame against the reference mean {:.2} max {:.2} (8-bit \
             luma codes, edge px)",
            encoder.0, encoder.1, total.0, total.1, raster.0, raster.1
        );
        if codec == Codec::H264 {
            assert!(
                encoder.0 < H264_MEAN && encoder.1 <= H264_WORST,
                "{codec:?} past the knee: {report}"
            );
        }
    }
    std::fs::write(tmp().join("encoded-edges.txt"), &report).unwrap();
}

/// The CRF watch (ADR 0064): H.264's mean luma error on the edge pixels stays under one 8-bit
/// code, and its worst edge pixel on the plateau side of the knee.
const H264_MEAN: f64 = 1.0;
const H264_WORST: f64 = 12.0;
