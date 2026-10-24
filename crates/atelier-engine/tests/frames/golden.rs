//! Golden frames (ADR 0056) and the engine's gates measured on them: edge accuracy against the
//! CPU reference (ADR 0055) and hairline flicker (ADR 0057).
//!
//! The golden frames' hashes are kept per backend in `golden.txt`. A hash that changes fails;
//! recording is a deliberate act (`ATELIER_BLESS=1`), never a threshold loosened. The edge and
//! flicker measurements are written to `target/tmp/`. The tests hold the measurement to
//! account (the reference is right, the thresholds admit an exact rasterizer behind 8-bit
//! coverage) and the renderer to the Vello gate's decision (ADR 0060): curves flattened on
//! the CPU and the fine shader's vertical edges mended, the mark, the polygon and the moving
//! text pass; the text frames still fail only where Fraunces' contours overlap (ADR 0061).

use std::fmt::Write as _;
use std::path::PathBuf;

use atelier_doc::{Document, parse_document};
use atelier_engine::gate::{
    EDGE_MAX, EDGE_MEAN, FLICKER_MAX, RowLight, edge_error, edge_line, flicker_line,
};
use atelier_engine::reference::{Reference, reference, reference_at};
use atelier_render::{Assets, RenderGraph, Renderer, compile, decode};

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
        let solution = atelier_solver::solve(&self.doc).unwrap();
        let scene = atelier_eval::evaluate(&self.doc, &solution, self.frame).unwrap();
        compile(&scene, &self.assets).unwrap()
    }
}

/// The golden set (ADR 0056):
/// - `first-frame`: a curved mark on paper; the fade's first, middle and last frames.
/// - `polygon-frame`: the same film with a star of straight edges: nothing to flatten.
/// - `text-frame`: two lines of Fraunces, at rest and a quarter pixel on.
/// - `text-sheet`: a full sheet, some 700 glyphs.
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
///   (ADR 0060), on the mark: the polygon frame and the three first frames pass.
/// - The text frames fail where Fraunces' contours overlap (ADR 0061); the pixels over the
///   gate are counted in `target/tmp/edge-accuracy.txt`.
#[test]
fn edge_accuracy_is_measured_against_the_cpu_reference() {
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    for g in golden_set() {
        let graph = g.graph();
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
        if g.name.starts_with("first-frame") || g.name == "polygon-frame 0" {
            assert!(line.passed, "{}", line.measured);
        }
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
    let solution = atelier_solver::solve(&doc).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let (mut gpu, mut exact, mut ideal) = (RowLight::new(), RowLight::new(), RowLight::new());
    for n in 0..=120 {
        let scene = atelier_eval::evaluate(&doc, &solution, n).unwrap();
        let graph = compile(&scene, &assets).unwrap();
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
    let solution = atelier_solver::solve(&doc).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let (mut gpu, mut ideal) = (RowLight::new(), RowLight::new());
    let mut worst = 0.0f64;
    for n in 0..=120 {
        let scene = atelier_eval::evaluate(&doc, &solution, n).unwrap();
        let graph = compile(&scene, &assets).unwrap();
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

/// Where the edge gate still fails (ADR 0061): subpaths of one fill that overlap. Vello sums
/// each subpath's signed area per pixel and clamps, so a pixel that two same-wound subpaths
/// both cover partly counts their overlap twice; the exact union does not. The overlapping
/// squares miss the gate at the overlap's two corners by the overlap's quarter of the pixel
/// times the contrast; the disjoint ones pass. Fraunces' outlines overlap, as variable fonts'
/// do: that is the text frames' remaining error.
#[test]
fn overlapping_subpaths_are_where_the_edge_gate_still_fails() {
    let mut renderer = Renderer::new().unwrap();
    for (svg, overlapping) in [(DISJOINT_SQUARES, false), (OVERLAPPING_SQUARES, true)] {
        let (doc, assets) = sliding(svg);
        let solution = atelier_solver::solve(&doc).unwrap();
        let scene = atelier_eval::evaluate(&doc, &solution, 0).unwrap();
        let graph = compile(&scene, &assets).unwrap();
        let frame = renderer.render(&graph).unwrap();
        let exact = reference(&graph);
        let e = edge_error(&frame, &exact);
        let over = pixels_over_the_gate(&frame, &exact);
        if overlapping {
            // Paper #f2efe8 over ink #141311 in channel 0, in linear light.
            let contrast = f64::from(decode(0xf2) - decode(0x14));
            assert!(
                over == 2 && (e.linear_max - 0.25 * contrast).abs() <= EDGE_MAX,
                "{over} px over the gate, {e:?}"
            );
        } else {
            assert!(
                over == 0 && e.linear_max <= EDGE_MAX,
                "{over} px over the gate, {e:?}"
            );
        }
    }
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

/// CRF 10's calibration (ADR 0040, ADR 0055): `text-frame.json`'s first second through both
/// codecs, its first frame decoded and its luma measured on the edge pixels, against our
/// frame's luma (the codec's error) and against the CPU reference's (all of it). H.264 must
/// not be the edges' larger error: while it is not, CRF 10 stands. Since ADR 0060 the
/// rasterizer's error is a tenth of what it was (0.61 luma codes, from 7.26): H.264 at CRF 10
/// (0.58) holds by a hair, ProRes 422 HQ (1.73) is now the larger error of the two. ProRes has
/// no CRF; what it means for the delivery format is a founder's decision (ADR 0060), so its
/// line is measured and written, not asserted. Luma, because chroma's subsampling is the
/// format's, not the encoder's quality. The measurement is `target/tmp/encoded-edges.txt`.
#[test]
fn encoded_edges_are_measured_against_the_reference() {
    use atelier_media::{Codec, Ffmpeg, ycbcr};
    let doc = parse_document(text::DOC).unwrap();
    let mut assets = Assets::new();
    assets.insert(text::font());
    let mut renderer = Renderer::new().unwrap();
    let ffmpeg = Ffmpeg::system().unwrap();
    let solution = atelier_solver::solve(&doc).unwrap();
    let scene = atelier_eval::evaluate(&doc, &solution, 0).unwrap();
    let graph = compile(&scene, &assets).unwrap();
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
        let our_planes = ycbcr(&ours, 1280, 720, codec.layout()).unwrap();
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
            assert!(encoder.0 < raster.0, "{codec:?}: {report}");
        }
    }
    std::fs::write(tmp().join("encoded-edges.txt"), &report).unwrap();
}
