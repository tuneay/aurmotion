//! Golden frames (ADR 0052) and the engine's gates measured on them: edge accuracy against the
//! CPU reference (ADR 0051) and hairline flicker (ADR 0053).
//!
//! The golden frames' hashes are kept per backend in `golden.txt`. A hash that changes fails;
//! recording is a deliberate act (`ATELIER_BLESS=1`), never a threshold loosened. The edge and
//! flicker measurements are written to `target/tmp/`; whether the renderer passes them is the
//! Vello gate's decision (A2.5), so these tests hold the measurement to account instead: the
//! reference is right, and the thresholds admit an exact rasterizer behind 8-bit coverage.

use std::fmt::Write as _;
use std::path::PathBuf;

use atelier_doc::{Document, parse_document};
use atelier_engine::gate::{
    EDGE_MAX, EDGE_MEAN, FLICKER_MAX, RowLight, edge_error, edge_line, flicker_line,
};
use atelier_engine::reference::{reference, reference_at};
use atelier_render::{Assets, RenderGraph, Renderer, compile};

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

/// The golden set (ADR 0052):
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
         `ATELIER_BLESS=1 cargo test -p atelier-engine --test frames golden_frames` (ADR 0052)",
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
         re-record with ATELIER_BLESS=1 and say why in the commit (ADR 0052).",
        changed.join("\n")
    );
}

/// Edge accuracy (`render-mimarisi.md` §12): every golden frame against its CPU reference.
/// - The reference converges: 256 against 1024 sample lines per row.
/// - The thresholds admit an exact rasterizer behind 8-bit coverage: the reference with its
///   coverage rounded to 8 bits passes on every frame.
/// - Vello is that rasterizer on straight edges: the polygon frame passes. Its curves are what
///   A2.5 decides on; their measurement is `target/tmp/edge-accuracy.txt`.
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
            "{} {}: {}",
            if line.passed { "pass" } else { "FAIL" },
            g.name,
            line.measured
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
        if g.name == "polygon-frame 0" {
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
/// 8-bit coverage within the threshold.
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

/// CRF 10's calibration (ADR 0040, ADR 0051): `text-frame.json`'s first second through both
/// codecs, its first frame decoded and its luma measured on the edge pixels, against our
/// frame's luma (the codec's error) and against the CPU reference's (all of it). The codec must
/// not be the edges' larger error: while it is not, CRF 10 stands. Luma, because chroma's
/// subsampling is the format's, not the encoder's quality. The measurement is
/// `target/tmp/encoded-edges.txt`.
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
        assert!(encoder.0 < raster.0, "{codec:?}: {report}");
    }
    std::fs::write(tmp().join("encoded-edges.txt"), &report).unwrap();
}
