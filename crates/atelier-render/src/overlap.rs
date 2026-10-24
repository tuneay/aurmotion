//! Every path's subpaths united on the CPU before the rasterizer sees them (ADR 0063).
//!
//! Vello's area antialiasing sums every subpath's signed area per pixel and clamps the sum
//! (`fine.wgsl`), so a pixel that two same-wound pieces of one path both cover partly counts
//! their overlap twice; the exact union counts it once (ADR 0061). Variable fonts draw a glyph
//! as overlapping pieces so each piece can interpolate on its own, and a single contour may
//! cross itself where a piece joins; Fraunces does both, and the text frames failed the edge
//! gate at those pixels alone.
//!
//! Here a path is flattened to chords (ADR 0060) and the chords' union is taken with
//! `i_overlay` under the path's own fill rule, on an integer grid of the path's extent. What
//! comes back is subpaths that overlap nowhere, holes wound against their outer contour, lines
//! only; the rasterizer then sums exactly what the union covers.
//!
//! **Every path, no test first.** The font's overlap flag (`glyf` `OVERLAP_SIMPLE`,
//! `OVERLAP_COMPOUND`) is `false` for all 698 of Fraunces' glyphs while 413 of them have
//! pieces whose bounds intersect and 18 of the text frame's single contours cross themselves.
//! Bounds catch the pieces, nothing cheap catches the crossings, and the union costs 38 µs a
//! glyph and a tenth of a millisecond for the 4K mark (measured, release): less than any test
//! that would be worth trusting. A path with nothing to unite comes back as its own chords.
//!
//! **The grid:** `i_overlay` maps the path's bounding box onto its conservative 29-bit `i32`
//! grid, so the pitch is `2^(⌈log₂ r⌉ − 29)` px for a box of half extent `r`: 2⁻²² ≈ 2.4 × 10⁻⁷
//! px for anything up to 256 px across. A vertex moves at most half a pitch along each axis.
//! The chords stay within the flattening tolerance by three orders of magnitude; the engine's
//! tests measure it on Fraunces (`glyph-union.txt`).

use i_overlay::core::fill_rule::FillRule as OverlayRule;
use i_overlay::core::overlay_rule::OverlayRule as Boolean;
use i_overlay::core::solver::Solver;
use i_overlay::float::overlay::{FloatOverlay, OverlayOptions};

use crate::flatten::flatten;
use crate::vector::{FillRule, PathEl};

/// The `i_overlay` version the workspace pins; `Cargo.toml` and this must agree (a test checks).
pub const I_OVERLAY_VERSION: &str = "9.1.0";

/// The integer grid's coordinate budget: `FloatPointAdapter::CONSERVATIVE_COORDINATE_BITS` for
/// `i32`, the adapter `FloatOverlay::from_subj_custom` builds. The pitch follows from it.
pub const GRID_BITS: u32 = 29;

/// What the render record says about this stage.
pub const UNION: &str = "every path's subpaths united on the CPU before the rasterizer, under \
                         its fill rule, i_overlay 9.1.0, 29-bit grid of the path's bounds";

/// `path` as the rasterizer should see it: its curves flattened within `tolerance` px
/// (ADR 0060) and its subpaths united under `rule`, so that no two of them overlap and holes
/// are wound against their outer contour. Lines only; nonzero and even-odd agree on it.
#[must_use]
pub fn united(path: &[PathEl], rule: FillRule, tolerance: f64) -> Vec<PathEl> {
    let contours = contours(&flatten(path, tolerance));
    if contours.is_empty() {
        return Vec::new();
    }
    let mut options = OverlayOptions::<f64, i32>::default();
    // The geometry is the chords' except where an intersection adds a vertex, each snapped to
    // the grid: no collinear point dropped, no "nearly identical" point merged.
    options.preserve_input_collinear = true;
    options.preserve_output_collinear = true;
    options.clean_result = false;
    let mut overlay =
        FloatOverlay::<[f64; 2], i32>::from_subj_custom(&contours, options, Solver::default());
    let rule = match rule {
        FillRule::NonZero => OverlayRule::NonZero,
        FillRule::EvenOdd => OverlayRule::EvenOdd,
    };
    let shapes = overlay.overlay(Boolean::Union, rule);
    let mut out = Vec::new();
    for contour in shapes.iter().flatten() {
        let mut points = contour.iter().copied();
        if let Some(first) = points.next() {
            out.push(PathEl::MoveTo(first));
            out.extend(points.map(PathEl::LineTo));
            out.push(PathEl::Close);
        }
    }
    out
}

/// A flattened path's subpaths as closed polygons; a subpath of fewer than three points covers
/// nothing and is dropped.
fn contours(lines: &[PathEl]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut current: Vec<[f64; 2]> = Vec::new();
    let mut finish = |current: &mut Vec<[f64; 2]>| {
        if current.len() >= 3 {
            out.push(std::mem::take(current));
        } else {
            current.clear();
        }
    };
    for el in lines {
        match *el {
            PathEl::MoveTo(p) => {
                finish(&mut current);
                current.push(p);
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CubicTo(_, _, p) => {
                current.push(p);
            }
            PathEl::Close => finish(&mut current),
        }
    }
    finish(&mut current);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> [PathEl; 5] {
        [
            PathEl::MoveTo([x0, y0]),
            PathEl::LineTo([x1, y0]),
            PathEl::LineTo([x1, y1]),
            PathEl::LineTo([x0, y1]),
            PathEl::Close,
        ]
    }

    fn subpaths(path: &[PathEl]) -> usize {
        path.iter()
            .filter(|e| matches!(e, PathEl::MoveTo(_)))
            .count()
    }

    /// The area of a closed line path, every subpath's signed area summed, so a hole
    /// subtracts.
    fn area(path: &[PathEl]) -> f64 {
        contours(path)
            .iter()
            .map(|c| {
                let n = c.len();
                (0..n).fold(0.0, |s, i| {
                    let (a, b) = (c[i], c[(i + 1) % n]);
                    s + (a[0] * b[1] - b[0] * a[1])
                }) / 2.0
            })
            .sum::<f64>()
            .abs()
    }

    /// Every vertex of `path` lies within `within` of one of `corners`.
    fn on_corners(path: &[PathEl], corners: &[[f64; 2]], within: f64) {
        for el in path {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = *el {
                let nearest = corners
                    .iter()
                    .map(|q| ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt())
                    .fold(f64::INFINITY, f64::min);
                assert!(nearest <= within, "{p:?} is {nearest} from any corner");
            }
        }
    }

    const UNION_OF_TWO_SQUARES: [[f64; 2]; 8] = [
        [0.0, 0.0],
        [12.0, 0.0],
        [12.0, 8.0],
        [20.0, 8.0],
        [20.0, 20.0],
        [8.0, 20.0],
        [8.0, 12.0],
        [0.0, 12.0],
    ];

    #[test]
    fn what_does_not_overlap_comes_back_as_it_went_in() {
        // Two squares apart: two subpaths, the same eight corners, the same area.
        let mut disjoint = square(0.0, 0.0, 9.0, 9.0).to_vec();
        disjoint.extend(square(11.0, 11.0, 20.0, 20.0));
        let out = united(&disjoint, FillRule::NonZero, 0.001);
        assert_eq!(subpaths(&out), 2);
        assert_eq!(out.len(), disjoint.len());
        assert!((area(&out) - 162.0).abs() < 1e-9, "{}", area(&out));
        on_corners(
            &out,
            &[
                [0.0, 0.0],
                [9.0, 0.0],
                [9.0, 9.0],
                [0.0, 9.0],
                [11.0, 11.0],
                [20.0, 11.0],
                [20.0, 20.0],
                [11.0, 20.0],
            ],
            1e-6,
        );
        // A counter wound against its bowl stays a hole: two subpaths, the ring's area.
        let mut ring = square(0.0, 0.0, 20.0, 20.0).to_vec();
        ring.extend([
            PathEl::MoveTo([5.0, 5.0]),
            PathEl::LineTo([5.0, 15.0]),
            PathEl::LineTo([15.0, 15.0]),
            PathEl::LineTo([15.0, 5.0]),
            PathEl::Close,
        ]);
        let out = united(&ring, FillRule::NonZero, 0.001);
        assert_eq!(subpaths(&out), 2);
        assert!((area(&out) - 300.0).abs() < 1e-9, "{}", area(&out));
        // Nothing covers nothing.
        assert_eq!(united(&[], FillRule::NonZero, 0.001), Vec::<PathEl>::new());
        assert_eq!(
            united(
                &[PathEl::MoveTo([1.0, 1.0]), PathEl::LineTo([2.0, 2.0])],
                FillRule::NonZero,
                0.001
            ),
            Vec::<PathEl>::new()
        );
    }

    #[test]
    fn two_overlapping_squares_become_one_outline_of_the_union_area() {
        // The probe of ADR 0061: `[0, 12]²` and `[8, 20]²`, both wound the same way.
        let mut path = square(0.0, 0.0, 12.0, 12.0).to_vec();
        path.extend(square(8.0, 8.0, 20.0, 20.0));
        let out = united(&path, FillRule::NonZero, 0.001);
        // One subpath of eight vertices, every one an input corner or an intersection.
        assert_eq!(subpaths(&out), 1);
        assert_eq!(out.len(), 1 + 7 + 1, "{out:?}");
        on_corners(&out, &UNION_OF_TWO_SQUARES, 1e-6);
        // 144 + 144 − 16.
        assert!((area(&out) - 272.0).abs() < 1e-6, "{}", area(&out));
        // Even-odd: the overlap is a hole, two subpaths, 144 + 144 − 32.
        let xor = united(&path, FillRule::EvenOdd, 0.001);
        assert_eq!(subpaths(&xor), 2);
        assert!((area(&xor) - 256.0).abs() < 1e-6, "{}", area(&xor));
    }

    #[test]
    fn a_contour_that_crosses_itself_is_resolved() {
        // One subpath drawing the same two squares, joined by a bridge it walks both ways:
        // how a variable font's pieces can meet inside one contour.
        let path = [
            PathEl::MoveTo([0.0, 0.0]),
            PathEl::LineTo([12.0, 0.0]),
            PathEl::LineTo([12.0, 12.0]),
            PathEl::LineTo([0.0, 12.0]),
            PathEl::LineTo([0.0, 0.0]),
            PathEl::LineTo([8.0, 8.0]),
            PathEl::LineTo([20.0, 8.0]),
            PathEl::LineTo([20.0, 20.0]),
            PathEl::LineTo([8.0, 20.0]),
            PathEl::LineTo([8.0, 8.0]),
            PathEl::Close,
        ];
        let out = united(&path, FillRule::NonZero, 0.001);
        assert_eq!(subpaths(&out), 1, "{out:?}");
        assert!((area(&out) - 272.0).abs() < 1e-6, "{}", area(&out));
        on_corners(&out, &UNION_OF_TWO_SQUARES, 1e-6);
    }

    #[test]
    fn curves_are_flattened_within_the_tolerance_before_the_union() {
        // Two discs of radius 10 whose centers are 12 apart: one outline, lines only, within
        // the tolerance of the circles where it follows them.
        let disc = |cx: f64| {
            let (r, k) = (10.0, 0.552_284_749_830_793_4 * 10.0);
            [
                PathEl::MoveTo([cx + r, 0.0]),
                PathEl::CubicTo([cx + r, k], [cx + k, r], [cx, r]),
                PathEl::CubicTo([cx - k, r], [cx - r, k], [cx - r, 0.0]),
                PathEl::CubicTo([cx - r, -k], [cx - k, -r], [cx, -r]),
                PathEl::CubicTo([cx + k, -r], [cx + r, -k], [cx + r, 0.0]),
                PathEl::Close,
            ]
        };
        let mut path = disc(0.0).to_vec();
        path.extend(disc(12.0));
        let out = united(&path, FillRule::NonZero, 0.001);
        assert!(
            out.iter()
                .all(|e| !matches!(e, PathEl::QuadTo(..) | PathEl::CubicTo(..)))
        );
        assert_eq!(subpaths(&out), 1);
        // Every vertex lies on one circle (a chord's endpoint, snapped) or on both (an
        // intersection): its distance to the nearer circle is the Bézier circle's own error
        // (2.7 × 10⁻⁴ of r) at most, plus the grid.
        for el in &out {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = *el {
                let d0 = (p[0] * p[0] + p[1] * p[1]).sqrt();
                let d1 = ((p[0] - 12.0).powi(2) + p[1] * p[1]).sqrt();
                let off = (d0 - 10.0).abs().min((d1 - 10.0).abs());
                assert!(off < 0.003, "{p:?} is {off} off both circles");
            }
        }
    }
}
