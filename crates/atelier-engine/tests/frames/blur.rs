//! Motion blur (ADR 0070): a moving layer under an open shutter is the mean of its instants.
//!
//! Two disjoint squares (the golden test's) slide across the frame fast: `slide-frame.json` with
//! its keyframe moved, 640 → 640 + `travel` px over the first second. Their vertical edges are
//! straight, so under a box shutter each spreads into a linear ramp exactly as wide as the edge
//! travels while the shutter is open: `v · angle / 360`. The measurement is
//! `target/tmp/motion-blur.txt`.

use std::fmt::Write as _;

use atelier_doc::{Document, parse_document};
use atelier_engine::exposure::{MAX_INSTANTS, Shutter, frame_graph_with};
use atelier_engine::gate::{EDGE_MAX, EDGE_MEAN, edge_error};
use atelier_engine::reference::reference;
use atelier_render::{Assets, Frame, Op, RenderGraph, Renderer};

use crate::gates::tmp;

const SLIDE: &[u8] = include_bytes!("slide-frame.json");
const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";
const SQUARES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M0 0H9V9H0Z M11 11H20V20H11Z" fill="#000"/></svg>"##;

/// The squares sliding `travel` px over the first second (30 frames), then still.
pub(crate) fn sliding(travel: u32) -> (Document, Assets) {
    let mut assets = Assets::new();
    let hash = assets.insert(SQUARES.as_bytes().to_vec());
    let json = String::from_utf8(SLIDE.to_vec())
        .unwrap()
        .replace(SPARKLE_HASH, &hash)
        .replace(r#""ms": 4000"#, r#""ms": 1000"#)
        .replace(r#""px": 641"#, &format!(r#""px": {}"#, 640 + travel));
    (parse_document(json.as_bytes()).unwrap(), assets)
}

fn graph(doc: &Document, assets: &Assets, frame: i64, shutter: Shutter) -> RenderGraph {
    let solution = atelier_solver::solve(doc).unwrap();
    frame_graph_with(doc, &solution, frame, assets, shutter).unwrap()
}

/// The coverage along row `y` of a frame of ink on paper: 0 on paper, 1 on ink, from the
/// green channel's linear light.
pub(crate) fn coverage_row(frame: &Frame, y: u32) -> Vec<f64> {
    let (paper, ink) = (
        f64::from(atelier_render::decode(0xef)),
        f64::from(atelier_render::decode(0x13)),
    );
    (0..frame.width)
        .map(|x| {
            let g = f64::from(frame.linear[4 * (y * frame.width + x) as usize + 1]);
            (paper - g) / (paper - ink)
        })
        .collect()
}

/// The width of a ramp from its slope: a least-squares line through the samples of `row` whose
/// coverage lies in `[0.2, 0.8]` along its first rising edge; the ramp is `1 / slope` wide.
pub(crate) fn ramp_width(row: &[f64]) -> f64 {
    let start = row.iter().position(|&c| c > 0.2).unwrap();
    let end = start + row[start..].iter().position(|&c| c > 0.8).unwrap();
    #[expect(clippy::cast_precision_loss, reason = "pixel indices")]
    let points: Vec<(f64, f64)> = (start..end).map(|x| (x as f64, row[x])).collect();
    #[expect(clippy::cast_precision_loss, reason = "a few dozen points")]
    let n = points.len() as f64;
    let (sx, sy) = points
        .iter()
        .fold((0.0, 0.0), |(a, b), p| (a + p.0, b + p.1));
    let (mx, my) = (sx / n, sy / n);
    let (num, den) = points.iter().fold((0.0, 0.0), |(a, b), p| {
        (a + (p.0 - mx) * (p.1 - my), b + (p.0 - mx) * (p.0 - mx))
    });
    den / num
}

pub(crate) fn instants(graph: &RenderGraph) -> usize {
    graph
        .nodes
        .iter()
        .find_map(|n| match &n.op {
            Op::Vector { moments, .. } => Some(moments.len()),
            Op::Composite { .. } | Op::Shader { .. } => None,
        })
        .unwrap()
}

/// With the shutter closed, or on a still frame, nothing changes: the frame is the one rendered
/// without motion blur at all (cırcır).
#[test]
fn a_closed_shutter_or_a_still_frame_keeps_its_bits() {
    let (doc, assets) = sliding(400);
    let mut renderer = Renderer::new().unwrap();
    // Frame 10 moves; frame 40 is past the keyframes and still.
    let moving = graph(&doc, &assets, 10, Shutter::CLOSED);
    assert_eq!(instants(&moving), 0);
    let plain = atelier_engine::render_frame(&doc, 10, &assets, &mut renderer).unwrap();
    assert_eq!(renderer.render(&moving).unwrap().hash(), plain.frame.hash());
    // The graphs differ only in the shutter they record: their nodes are the same.
    let still = graph(&doc, &assets, 40, Shutter::HALF);
    assert_eq!(instants(&still), 0);
    assert_eq!(still.shutter_mdeg, 180_000);
    assert_eq!(still.nodes, graph(&doc, &assets, 40, Shutter::CLOSED).nodes);
    // The first film's mark never moves: an open shutter leaves every frame alone.
    let first = crate::document();
    for frame in [0, crate::MID_FADE, 59] {
        assert_eq!(
            graph(&first, &crate::assets(), frame, Shutter::HALF).nodes,
            graph(&first, &crate::assets(), frame, Shutter::CLOSED).nodes
        );
    }
}

/// Under a 180° shutter an edge moving `v` px a frame spreads into a ramp `v / 2` px wide; the
/// frame passes the edge gate against the reference of the same instants, and three renders
/// agree.
#[test]
fn an_open_shutter_spreads_an_edge_over_its_travel() {
    let mut renderer = Renderer::new().unwrap();
    let mut report = String::new();
    // 400 px over 30 frames: 13.3 px a frame; 1200 px: 40 px a frame.
    for (travel, frame) in [(400u32, 12i64), (1200, 12)] {
        let (doc, assets) = sliding(travel);
        let g = graph(&doc, &assets, frame, Shutter::HALF);
        let v = f64::from(travel) / 30.0;
        let expected = v * 180.0 / 360.0;
        let n = instants(&g);
        assert_eq!(
            u32::try_from(n).unwrap(),
            atelier_engine::exposure::instants(expected).min(MAX_INSTANTS)
        );
        let frames: Vec<Frame> = (0..3).map(|_| renderer.render(&g).unwrap()).collect();
        assert!(frames.windows(2).all(|p| p[0].hash() == p[1].hash()));
        let e = edge_error(&frames[0], &reference(&g));
        // The upper square's middle row, its left edge.
        let measured = ramp_width(&coverage_row(&frames[0], 300));
        let _ = writeln!(
            report,
            "travel {travel} px/s, frame {frame}: {v:.2} px a frame, 180°: {n} instants; ramp {measured:.2} px for {expected:.2}; edge linear mean {:.5} max {:.5}",
            e.linear_mean, e.linear_max
        );
        assert!(
            e.linear_mean <= EDGE_MEAN && e.linear_max <= EDGE_MAX,
            "{report}{e:?}"
        );
        assert!((measured / expected - 1.0).abs() < 0.05, "{report}");
    }
    std::fs::write(tmp().join("motion-blur.txt"), &report).unwrap();
}
