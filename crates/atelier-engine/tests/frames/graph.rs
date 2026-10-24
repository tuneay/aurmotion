//! The render graph of the first film: only the nodes a frame needs, keys stable across frames.

use atelier_render::Op;

use crate::graph;

fn ids(frame: i64) -> Vec<String> {
    graph(frame)
        .nodes
        .iter()
        .map(|n| n.id.to_string())
        .collect()
}

#[test]
fn a_frame_compiles_only_the_nodes_it_needs() {
    assert_eq!(ids(0), ["background", "mark/vector", "mark/composite"]);
    // The fade's first frame is at progress 0: opacity 0 adds nothing, so no node.
    assert_eq!(ids(42), ["background", "mark/vector", "mark/composite"]);
    assert_eq!(
        ids(crate::MID_FADE),
        [
            "background",
            "mark/vector",
            "mark/composite",
            "fade/composite"
        ]
    );
}

#[test]
fn keys_hold_while_nothing_changes_and_move_when_a_value_does() {
    let key = |frame, id: &str| {
        graph(frame)
            .nodes
            .into_iter()
            .find(|n| n.id.as_str() == id)
            .unwrap()
            .key
    };
    // A still mark has the same vector and composite keys on every frame.
    assert_eq!(key(0, "mark/vector"), key(50, "mark/vector"));
    assert_eq!(key(0, "mark/composite"), key(50, "mark/composite"));
    // The fade's opacity moves from frame to frame, and so does its key.
    assert_ne!(key(50, "fade/composite"), key(51, "fade/composite"));
    // Every key in a graph is distinct.
    let g = graph(crate::MID_FADE);
    let mut keys: Vec<_> = g.nodes.iter().map(|n| n.key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), g.nodes.len());
}

#[test]
fn the_mark_is_centered_at_its_size() {
    let g = graph(0);
    let Op::Vector { fills, drawn, .. } = &g.nodes[1].op else {
        panic!("the mark rasterizes");
    };
    // The sparkle's bounds are [18, 23, 68, 73]: 50 units → 240 px about (640, 360).
    let points: Vec<[f64; 2]> = fills[0]
        .path
        .iter()
        .filter_map(|el| match *el {
            atelier_render::PathEl::MoveTo(p) | atelier_render::PathEl::CubicTo(_, _, p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(points[0], [640.0, 240.0]);
    assert!(points.contains(&[760.0, 360.0]));
    // What the backend draws is the same mark flattened and united (ADR 0063): lines only,
    // and the four tips, chord ends on the grid's own origin and powers of two, are exact.
    let tips: Vec<[f64; 2]> = drawn[0]
        .path
        .iter()
        .filter_map(|el| match *el {
            atelier_render::PathEl::MoveTo(p) | atelier_render::PathEl::LineTo(p) => Some(p),
            atelier_render::PathEl::Close => None,
            _ => panic!("a curve reached the backend"),
        })
        .collect();
    for tip in [
        [640.0, 240.0],
        [760.0, 360.0],
        [520.0, 360.0],
        [640.0, 480.0],
    ] {
        assert!(tips.contains(&tip), "{tip:?}");
    }
    assert!(points.contains(&[520.0, 360.0]));
    assert!(points.contains(&[640.0, 480.0]));
}
