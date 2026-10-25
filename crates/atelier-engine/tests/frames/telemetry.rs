//! Telemetry against the renderer (A3.2, ADR 0081): the bounds telemetry reads without
//! rendering are those of the geometry the render graph draws: a mark, a line of text and a
//! code-backed primitive's rays, frame by frame. No GPU.

use atelier_doc::{Document, parse_document};
use atelier_perception::sample::telemetry;
use atelier_render::{Assets, Op, PathEl, compile};

use crate::text::font;

/// The bounds of every point of a layer's drawn (flattened, united) geometry.
fn drawn_bounds(graph: &atelier_render::RenderGraph, layer: &str) -> Option<[f64; 4]> {
    let node = graph
        .nodes
        .iter()
        .find(|n| n.id.as_str() == format!("{layer}/vector"))?;
    let Op::Vector { drawn, .. } = &node.op else {
        return None;
    };
    let mut b: Option<[f64; 4]> = None;
    for fill in drawn {
        for el in &fill.path {
            let p = match *el {
                PathEl::MoveTo(p)
                | PathEl::LineTo(p)
                | PathEl::QuadTo(_, p)
                | PathEl::CubicTo(_, _, p) => p,
                PathEl::Close => continue,
            };
            b = Some(b.map_or([p[0], p[1], p[0], p[1]], |b| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            }));
        }
    }
    b
}

fn check(
    doc: &Document,
    render: &Assets,
    sampled: &atelier_perception::sample::Assets,
    frames: &[i64],
) -> f64 {
    let solution = atelier_solver::solve(doc).unwrap();
    let t = telemetry(doc, &solution, sampled).unwrap();
    let mut worst: f64 = 0.0;
    for &frame in frames {
        let scene = atelier_eval::evaluate(doc, &solution, frame).unwrap();
        let graph = compile(&scene, render).unwrap();
        for layer in &scene.layers {
            let Some(want) = drawn_bounds(&graph, layer.id.as_str()) else {
                continue;
            };
            let e = t.element(layer.id.as_str()).unwrap();
            let got = e
                .at(frame)
                .unwrap()
                .bounds
                .unwrap_or_else(|| panic!("{}: {:?}", layer.id.as_str(), e.bounds));
            for k in 0..4 {
                worst = worst.max((got[k] - want[k]).abs());
            }
        }
    }
    worst
}

#[test]
fn telemetry_bounds_are_the_drawn_geometrys() {
    // Telemetry reads the curves' own extrema, the renderer flattens them within 0.001 px
    // (ADR 0060) and unites them on its grid (ADR 0063). Measured: 0, 2.5e-8 and 1.2e-7 px.
    const WITHIN: f64 = 1e-6;
    // A mark (first-frame.json, sparkle.svg).
    let doc = crate::document();
    let mut sampled = atelier_perception::sample::Assets::new();
    sampled.insert(include_bytes!("sparkle.svg").to_vec());
    let mark = check(&doc, &crate::assets(), &sampled, &[0, crate::MID_FADE]);
    // A line of text in Fraunces (text-frame.json), at rest and a quarter pixel on.
    let text = parse_document(crate::text::DOC).unwrap();
    let mut render = Assets::new();
    render.insert(font());
    let mut sampled = atelier_perception::sample::Assets::new();
    sampled.insert(font());
    let line = check(&text, &render, &sampled, &[0, 30]);
    // A code-backed primitive's rays (burst-frame.json), opening and held.
    let burst = crate::burst::document();
    let rays = check(
        &burst,
        &Assets::new(),
        &atelier_perception::sample::Assets::new(),
        &[crate::burst::MID_ENTER, crate::burst::HOLD],
    );
    let report = format!(
        "telemetry bounds against the drawn geometry, worst edge (px): mark {mark:.2e}, text \
         {line:.2e}, rays {rays:.2e}\n"
    );
    std::fs::write(crate::gates::tmp().join("telemetry-bounds.txt"), &report).unwrap();
    assert!(mark < WITHIN && line < WITHIN && rays < WITHIN, "{report}");
}
