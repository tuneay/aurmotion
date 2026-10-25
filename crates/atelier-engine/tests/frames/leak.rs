//! Vello's stray coverage (ADR 0077). Two shapes small enough to read, each drawn alone as
//! white on transparent at one sample and compared pixel by pixel with the CPU reference of the
//! same lines: no pixel the shape misses may take ink, none it covers may lose any, and every
//! pixel stays within 8-bit coverage's own half level plus f32's share.
//!
//! - **A vertical chord on a tile's left edge:** x = 416 = 26 × 16, as a stem's side where a bar
//!   leaves it. `path_tiling.wgsl` clamps the point where it clips the chord to a tile's top or
//!   bottom to 1e-3 px right of the tile's edge, so the chord reaches `fine` as a sliver
//!   0.001 px wide over 11.7 rows. Before the patch, pixels right of it took 1/255 they do not
//!   have: 21 pixels of this shape; on the golden sheet the same chord put the 4 × 4 frame past
//!   the edge gate (0.0053).
//! - **Steep chords that end inside a tile,** away from any tile edge: the same sliver without
//!   the clamp. Before the patch, up to 2/255 in up to 48 pixels per shape.
//!
//! The cause is `fine`'s area of a segment left of the pixel, which must be exactly 1; under
//! Metal's fast math it was `left / w` with `w` reassociated, off by the rounding of
//! `x − i` over the sliver's width.

use atelier_engine::reference::reference_at;
use atelier_render::{Fill, FillRule, Op, PathEl, RenderGraph, Renderer};

/// The first frame's graph reduced to its mark's vector node and composite, white, on a
/// `width × height` canvas, the node drawing `polygons` at one sample.
fn alone(polygons: &[Vec<[f64; 2]>], width: u32, height: u32) -> RenderGraph {
    let mut g = crate::graph(0);
    let id = g
        .nodes
        .iter()
        .find(|n| matches!(n.op, Op::Vector { .. }))
        .unwrap()
        .id
        .clone();
    g.width = width;
    g.height = height;
    g.nodes.retain(|n| match &n.op {
        Op::Vector { .. } => n.id == id,
        Op::Composite { coverage, .. } => coverage.as_ref() == Some(&id),
        Op::Shader { .. } => false,
    });
    let fills: Vec<Fill> = polygons
        .iter()
        .map(|p| {
            let mut path = vec![PathEl::MoveTo(p[0])];
            path.extend(p[1..].iter().map(|&q| PathEl::LineTo(q)));
            path.push(PathEl::Close);
            Fill {
                path,
                rule: FillRule::NonZero,
            }
        })
        .collect();
    for n in &mut g.nodes {
        match &mut n.op {
            Op::Vector {
                fills: f,
                drawn,
                supersample,
                moments,
                ..
            } => {
                f.clone_from(&fills);
                drawn.clone_from(&fills);
                *supersample = None;
                moments.clear();
            }
            Op::Composite { color, .. } => *color = [1.0, 1.0, 1.0, 1.0],
            Op::Shader { .. } => {}
        }
    }
    g
}

/// Pixels that took ink the shape does not give them, pixels that lost ink it does, and the
/// largest difference in levels of 255.
#[expect(
    clippy::float_cmp,
    reason = "the reference gives a pixel the shape misses, or covers wholly, exactly 0 or 1"
)]
fn strays(renderer: &mut Renderer, graph: &RenderGraph) -> (usize, usize, f64) {
    let frame = renderer.render(graph).unwrap();
    let exact = reference_at(graph, 256, None);
    let (mut took, mut lost, mut worst) = (0, 0, 0.0f64);
    for (f, e) in frame
        .linear
        .as_chunks::<4>()
        .0
        .iter()
        .zip(exact.linear.as_chunks::<4>().0)
    {
        let (a, x) = (f64::from(f[3]), e[3]);
        took += usize::from(x == 0.0 && a > 0.0);
        lost += usize::from(x == 1.0 && a < 1.0);
        worst = worst.max((a - x).abs() * 255.0);
    }
    (took, lost, worst)
}

/// 8-bit coverage's half level, and f32's share at these coordinates (measured: 0.72 at most).
const WITHIN: f64 = 0.75;

#[test]
fn a_vertical_chord_on_a_tile_edge_leaks_no_ink() {
    let mut renderer = Renderer::new().unwrap();
    let notch = vec![
        [400.0, 860.0],
        [416.0, 860.0],
        [416.0, 898.84],
        [430.0, 898.84],
        [430.0, 900.28],
        [416.0, 900.28],
        [416.0, 930.0],
        [400.0, 930.0],
    ];
    let (took, lost, worst) = strays(&mut renderer, &alone(&[notch], 480, 960));
    assert!(
        took == 0 && lost == 0 && worst <= WITHIN,
        "{took} px took ink, {lost} lost some; worst {worst:.3}/255"
    );
}

#[test]
fn steep_chords_that_end_inside_a_tile_leak_no_ink() {
    let mut renderer = Renderer::new().unwrap();
    for dx in [0.0011, 0.0037] {
        for x in [
            417.3719, 418.61373, 420.83911, 421.4142, 422.27183, 425.7071, 427.1828,
        ] {
            let wedge = vec![
                [400.0, 861.37],
                [x, 861.37],
                [x + dx, 869.71],
                [x + dx, 890.3],
                [x, 901.23],
                [400.0, 901.23],
            ];
            let (took, lost, worst) = strays(&mut renderer, &alone(&[wedge], 480, 960));
            assert!(
                took == 0 && lost == 0 && worst <= WITHIN,
                "x {x}, dx {dx}: {took} px took ink, {lost} lost some; worst {worst:.3}/255"
            );
        }
    }
}
