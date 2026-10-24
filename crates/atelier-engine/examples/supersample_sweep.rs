//! The supersampling measurement (ADR 0069): the text of the golden set (ADR 0056) drawn at one
//! sample per pixel and at 2 × 2 and 4 × 4 samples resolved with Mitchell–Netravali, and at
//! 4 × 4 with Lanczos-3. For each: edge error against the CPU reference resolved with the same
//! filter (ADR 0055) and against an exact rasterizer behind 8-bit samples; hairline flicker on
//! the moving text (ADR 0057) and on the sliding squares; whether three renders agree bit for
//! bit; render time, also at 4K. Then each filter's own step response: overshoot and the width
//! over which a pixel goes from 10 % to 90 % as an edge crosses it.
//!
//! ```text
//! cargo run --release -p atelier-engine --example supersample_sweep -- [4k]
//! ```

#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::many_single_char_names,
    reason = "a measurement run from the shell: a panic is its failure, stdout its report; \
              s, e, k, d, a, b name what they name"
)]

use std::fmt::Write as _;
use std::time::Instant;

use atelier_doc::{Document, parse_document};
use atelier_engine::gate::{RowLight, edge_error};
use atelier_engine::reference::{reference, reference_at};
use atelier_render::{Assets, Filter, Op, RenderGraph, Renderer, Supersample, compile};

const FIRST: &[u8] = include_bytes!("../tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../tests/frames/sparkle.svg");
const TEXT: &[u8] = include_bytes!("../tests/frames/text-frame.json");
const SHEET: &[u8] = include_bytes!("../tests/frames/text-sheet.json");
const SLIDE: &[u8] = include_bytes!("../tests/frames/slide-frame.json");
const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";
/// The golden test's two disjoint squares: every edge on a half pixel at frame 0.
const SQUARES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M0 0H9V9H0Z M11 11H20V20H11Z" fill="#000"/></svg>"##;
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);

/// `json` with every `…px": N` value multiplied by `k`: canvas, sizes and positions.
fn scale_px(json: &[u8], k: u64) -> String {
    let mut rest = std::str::from_utf8(json).unwrap();
    let mut out = String::with_capacity(rest.len());
    while let Some(i) = rest.find("px\": ") {
        let (head, tail) = rest.split_at(i + 5);
        let digits = tail.len() - tail.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (num, tail) = tail.split_at(digits);
        let n: u64 = num.parse().unwrap();
        let _ = write!(out, "{head}{}", n * k);
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn graph(
    doc: &Document,
    assets: &Assets,
    frame: i64,
    s: Option<Supersample>,
    all: bool,
) -> RenderGraph {
    let solution = atelier_solver::solve(doc).unwrap();
    let scene = atelier_eval::evaluate(doc, &solution, frame).unwrap();
    let mut g = compile(&scene, assets).unwrap();
    for node in &mut g.nodes {
        if let Op::Vector { supersample, .. } = &mut node.op
            && (all || supersample.is_some())
        {
            *supersample = s;
        }
    }
    g
}

/// A pixel's resolved coverage as a straight edge at `e` px from its center crosses it; the
/// samples' own coverage is exact area.
fn step(s: Option<Supersample>, e: f64) -> f64 {
    let Some(s) = s else {
        return (e + 0.5).clamp(0.0, 1.0);
    };
    let taps = s.taps();
    let k = f64::from(s.factor);
    taps.weights
        .iter()
        .enumerate()
        .map(|(t, w)| {
            // Sample d covers [d/k, (d+1)/k) − ½ in pixel units around the center.
            let d = f64::from(taps.first) + f64::from(u32::try_from(t).unwrap());
            let (a, b) = (d / k - 0.5, (d + 1.0) / k - 0.5);
            w * ((e.clamp(a, b) - a) / (b - a))
        })
        .sum::<f64>()
}

#[expect(clippy::too_many_lines, reason = "one measurement, read top to bottom")]
fn main() {
    let with_4k = std::env::args().any(|a| a == "4k");
    let configs: [(&str, Option<Supersample>); 4] = [
        ("1×1", None),
        (
            "2×2 Mitchell",
            Some(Supersample {
                factor: 2,
                filter: Filter::Mitchell,
            }),
        ),
        (
            "4×4 Mitchell",
            Some(Supersample {
                factor: 4,
                filter: Filter::Mitchell,
            }),
        ),
        (
            "4×4 Lanczos-3",
            Some(Supersample {
                factor: 4,
                filter: Filter::Lanczos3,
            }),
        ),
    ];
    let font = std::fs::read(FONT).unwrap_or_else(|e| panic!("{FONT}: {e}"));
    let fraunces = || {
        let mut a = Assets::new();
        a.insert(font.clone());
        a
    };
    let mut mark_assets = Assets::new();
    mark_assets.insert(SPARKLE.to_vec());
    let text = parse_document(TEXT).unwrap();
    let sheet = parse_document(SHEET).unwrap();
    let sheet_4k = parse_document(scale_px(SHEET, 2).as_bytes()).unwrap();
    let first = parse_document(FIRST).unwrap();
    let mut slide_assets = Assets::new();
    let squares = slide_assets.insert(SQUARES.as_bytes().to_vec());
    let slide = parse_document(
        String::from_utf8(SLIDE.to_vec())
            .unwrap()
            .replace(SPARKLE_HASH, &squares)
            .as_bytes(),
    )
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    let mut out = String::new();

    // The filters' step responses, from the taps alone.
    let _ = writeln!(out, "step response (edge crossing one pixel):");
    for (name, s) in configs {
        let grid: Vec<f64> = (0..=6000).map(|i| -3.0 + f64::from(i) / 1000.0).collect();
        let values: Vec<f64> = grid.iter().map(|&e| step(s, e)).collect();
        let (lo, hi) = values
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        let cross = |level: f64| grid[values.iter().position(|&v| v > level).unwrap()];
        let _ = writeln!(
            out,
            "  {name}: overshoot {:.4} / undershoot {:.4}; 10–90 % over {:.3} px",
            hi - 1.0,
            -lo,
            cross(0.9) - cross(0.1)
        );
    }
    print!("{out}");
    out.clear();

    for (name, s) in configs {
        let _ = writeln!(out, "\n{name}");
        // Edge accuracy on the text frames and, all nodes forced, on the mark.
        let cases: Vec<(String, RenderGraph)> = vec![
            ("text-frame 0".into(), graph(&text, &fraunces(), 0, s, true)),
            (
                "text-frame 30".into(),
                graph(&text, &fraunces(), 30, s, true),
            ),
            (
                "text-sheet 0".into(),
                graph(&sheet, &fraunces(), 0, s, true),
            ),
            (
                "first-frame 0 (forced)".into(),
                graph(&first, &mark_assets, 0, s, true),
            ),
        ];
        for (case, g) in &cases {
            let mut times = Vec::new();
            let mut frames = Vec::new();
            for _ in 0..3 {
                let t = Instant::now();
                frames.push(renderer.render(g).unwrap());
                times.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(f64::total_cmp);
            let same = frames.windows(2).all(|p| p[0].hash() == p[1].hash());
            let e = edge_error(&frames[0], &reference(g));
            let ideal = edge_error(&reference_at(g, 256, Some(255)).frame(), &reference(g));
            let _ = writeln!(
                out,
                "  {case}: linear mean {:.5} max {:.5}; exact behind 8-bit samples {:.5} / {:.5}; {} edge px; three renders {}; {:.1} ms",
                e.linear_mean,
                e.linear_max,
                ideal.linear_mean,
                ideal.linear_max,
                e.edge_pixels,
                if same { "equal" } else { "DIFFER" },
                times[1]
            );
            print!("{out}");
            out.clear();
        }
        // Flicker: the moving text, 121 frames; the sliding squares, all nodes forced.
        let mut rows = RowLight::new();
        for frame in 0..=120 {
            rows.push(
                &renderer
                    .render(&graph(&text, &fraunces(), frame, s, true))
                    .unwrap(),
            );
        }
        let mut squares = RowLight::new();
        for frame in 0..=120 {
            squares.push(
                &renderer
                    .render(&graph(&slide, &slide_assets, frame, s, true))
                    .unwrap(),
            );
        }
        let _ = writeln!(
            out,
            "  flicker: text {:.4} (frame {}, row {}); sliding squares {:.4}",
            rows.worst().worst,
            rows.worst().frame,
            rows.worst().row,
            squares.worst().worst
        );
        if with_4k {
            let g = graph(&sheet_4k, &fraunces(), 0, s, true);
            let mut times = Vec::new();
            for _ in 0..3 {
                let t = Instant::now();
                renderer.render(&g).unwrap();
                times.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(f64::total_cmp);
            let _ = writeln!(out, "  text-sheet 4K 0: {:.1} ms", times[1]);
        }
        print!("{out}");
        out.clear();
    }
}
