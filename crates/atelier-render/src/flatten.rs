//! Curves flattened on the CPU before the rasterizer sees them (ADR 0060).
//!
//! Vello flattens curves on the GPU within a fixed quarter pixel (`flatten.wgsl`), and that is
//! where its edge error on curves came from (ADR 0055). Here every curve becomes chords within a
//! tolerance of it before the backend encodes the path, so the rasterizer only ever draws lines,
//! whose coverage it computes exactly.
//!
//! The step count comes from a bound on the curve's second derivative: chords over `n` even
//! parameter steps lie within `max|B''| / (8 n²)` of the curve. For a cubic
//! `|B''| ≤ 6 · max(|p0 − 2c1 + c2|, |c1 − 2c2 + p|)`; for a quadratic `|B''| = 2 |p0 − 2c + p|`.
//! The bound is conservative: the chords lie closer than the tolerance, never farther.
//!
//! Only IEEE-exact operations touch the points: +, −, ×, ÷, `sqrt` and `ceil`. The chords are
//! the same bits on every platform (`CLAUDE.md` §5: no platform-dependent float on the frame's
//! path), so the rasterizer's own flattening is out of the frame.

use crate::vector::PathEl;

/// How far a chord may lie from its curve, px, in the renderer that ships.
///
/// A chord within `t` of its curve moves at most `√2 · t` of a pixel's coverage: a band `t` wide
/// along the pixel's diagonal. At 0.001 px that is 0.36 of one 1/255 coverage level; with the
/// half level 8-bit coverage itself may round by, an edge stays under the gate's one level
/// (ADR 0055) at any contrast. The measurement behind the number is ADR 0060.
pub const TOLERANCE: f64 = 0.001;

/// The lines [`flatten`] gives `path` within `tolerance` (> 0), counting every move, line and
/// close as one: what a backend checks against its buffers before it flattens. A curve whose
/// count does not fit `u32` saturates, so the sum is never short.
#[must_use]
pub fn line_count(path: &[PathEl], tolerance: f64) -> u64 {
    let mut at = [0.0; 2];
    let mut n = 0u64;
    for el in path {
        match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => {
                n += 1;
                at = p;
            }
            PathEl::QuadTo(c, p) => {
                n += u64::from(steps(quad_bound(at, c, p), tolerance));
                at = p;
            }
            PathEl::CubicTo(c1, c2, p) => {
                n += u64::from(steps(cubic_bound(at, c1, c2, p), tolerance));
                at = p;
            }
            PathEl::Close => n += 1,
        }
    }
    n
}

/// `path` with every curve replaced by chords within `tolerance` px (> 0) of it; moves, lines
/// and closes pass through. Each curve's last chord ends exactly on the curve's end point.
#[must_use]
pub fn flatten(path: &[PathEl], tolerance: f64) -> Vec<PathEl> {
    let mut out = Vec::with_capacity(path.len());
    let (mut start, mut at) = ([0.0; 2], [0.0; 2]);
    for el in path {
        match *el {
            PathEl::MoveTo(p) => {
                out.push(*el);
                (start, at) = (p, p);
            }
            PathEl::LineTo(p) => {
                out.push(*el);
                at = p;
            }
            PathEl::QuadTo(c, p) => {
                let n = steps(quad_bound(at, c, p), tolerance);
                let from = at;
                chords(&mut out, n, p, |t| {
                    let u = 1.0 - t;
                    mix(&[(u * u, from), (2.0 * u * t, c), (t * t, p)])
                });
                at = p;
            }
            PathEl::CubicTo(c1, c2, p) => {
                let n = steps(cubic_bound(at, c1, c2, p), tolerance);
                let from = at;
                chords(&mut out, n, p, |t| {
                    let u = 1.0 - t;
                    mix(&[
                        (u * u * u, from),
                        (3.0 * u * u * t, c1),
                        (3.0 * u * t * t, c2),
                        (t * t * t, p),
                    ])
                });
                at = p;
            }
            PathEl::Close => {
                out.push(PathEl::Close);
                at = start;
            }
        }
    }
    out
}

/// Lines to the curve at `1/n, 2/n, …`, the last one to `end` itself.
fn chords(out: &mut Vec<PathEl>, n: u32, end: [f64; 2], at: impl Fn(f64) -> [f64; 2]) {
    for i in 1..n {
        out.push(PathEl::LineTo(at(f64::from(i) / f64::from(n))));
    }
    out.push(PathEl::LineTo(end));
}

/// Steps so chords stay within `tolerance` of a curve whose second derivative is at most
/// `bound`: `bound / (8n²) ≤ tolerance`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a positive count; a count past u32::MAX saturates, which the line count reports"
)]
fn steps(bound: f64, tolerance: f64) -> u32 {
    ((bound / (8.0 * tolerance)).sqrt().ceil() as u32).max(1)
}

/// `max|B''|` of the quadratic `a, c, p`: `2 |a − 2c + p|`.
fn quad_bound(a: [f64; 2], c: [f64; 2], p: [f64; 2]) -> f64 {
    2.0 * norm(second(a, c, p))
}

/// A bound on `max|B''|` of the cubic `a, c1, c2, p`: `6 · max(|a − 2c1 + c2|, |c1 − 2c2 + p|)`.
fn cubic_bound(a: [f64; 2], c1: [f64; 2], c2: [f64; 2], p: [f64; 2]) -> f64 {
    6.0 * norm(second(a, c1, c2)).max(norm(second(c1, c2, p)))
}

fn second(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> [f64; 2] {
    [a[0] - 2.0 * b[0] + c[0], a[1] - 2.0 * b[1] + c[1]]
}

/// `|v|` with `sqrt`, not `hypot`: `hypot` is the platform's libm.
fn norm(v: [f64; 2]) -> f64 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

/// `Σ weight · point`, in order.
fn mix(terms: &[(f64, [f64; 2])]) -> [f64; 2] {
    terms.iter().fold([0.0, 0.0], |acc, (k, p)| {
        [acc[0] + k * p[0], acc[1] + k * p[1]]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four cubic arcs: the Bézier circle of radius `r` at `(cx, cy)`.
    fn disc(cx: f64, cy: f64, r: f64) -> Vec<PathEl> {
        let k = 0.552_284_749_830_793_4 * r;
        vec![
            PathEl::MoveTo([cx + r, cy]),
            PathEl::CubicTo([cx + r, cy + k], [cx + k, cy + r], [cx, cy + r]),
            PathEl::CubicTo([cx - k, cy + r], [cx - r, cy + k], [cx - r, cy]),
            PathEl::CubicTo([cx - r, cy - k], [cx - k, cy - r], [cx, cy - r]),
            PathEl::CubicTo([cx + k, cy - r], [cx + r, cy - k], [cx + r, cy]),
            PathEl::Close,
        ]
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

    #[test]
    fn moves_lines_and_closes_pass_through_unchanged() {
        let square = vec![
            PathEl::MoveTo([1.0, 1.0]),
            PathEl::LineTo([9.0, 1.0]),
            PathEl::LineTo([9.0, 9.0]),
            PathEl::LineTo([1.0, 9.0]),
            PathEl::Close,
        ];
        assert_eq!(flatten(&square, TOLERANCE), square);
        assert_eq!(line_count(&square, TOLERANCE), 5);
    }

    #[test]
    fn the_step_count_follows_the_second_derivative_bound() {
        // |a − 2c + p| = 200, so |B''| = 400 and 400 / (8 n²) ≤ 0.001 needs n ≥ 223.6.
        let quad = vec![
            PathEl::MoveTo([0.0, 0.0]),
            PathEl::QuadTo([50.0, 100.0], [100.0, 0.0]),
        ];
        assert_eq!(line_count(&quad, 0.001), 1 + 224);
        assert_eq!(flatten(&quad, 0.001).len(), 1 + 224);
        // A tolerance a hundred times coarser takes a tenth of the chords.
        assert_eq!(line_count(&quad, 0.1), 1 + 23);
        // A degenerate curve is still one line.
        let flat = vec![
            PathEl::MoveTo([0.0, 0.0]),
            PathEl::QuadTo([1.0, 0.0], [2.0, 0.0]),
        ];
        assert_eq!(
            flatten(&flat, 0.001),
            vec![PathEl::MoveTo([0.0, 0.0]), PathEl::LineTo([2.0, 0.0])]
        );
    }

    #[test]
    fn chords_stay_within_the_tolerance_and_end_on_the_curve() {
        let (cx, cy, radius) = (640.0, 360.0, 100.0);
        let circle = disc(cx, cy, radius);
        let tolerance = 0.001;
        let lines = flatten(&circle, tolerance);
        assert_eq!(line_count(&circle, tolerance), lines.len() as u64);
        // Every chord's endpoints are on the circle's cubics; sample each cubic densely and
        // measure the distance to the nearest chord.
        let mut points = Vec::new();
        for el in &lines {
            match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push(p),
                PathEl::Close => {}
                PathEl::QuadTo(..) | PathEl::CubicTo(..) => panic!("a curve survived"),
            }
        }
        // The arcs end exactly where the cubics do.
        assert!(points.contains(&[cx, cy + radius]));
        assert!(points.contains(&[cx - radius, cy]));
        assert!(points.contains(&[cx, cy - radius]));
        let mut at = [0.0; 2];
        let mut worst = 0.0f64;
        for el in &circle {
            match *el {
                PathEl::MoveTo(p) => at = p,
                PathEl::CubicTo(c1, c2, p) => {
                    for i in 0..=2000 {
                        let t = f64::from(i) / 2000.0;
                        let u = 1.0 - t;
                        let on_curve = mix(&[
                            (u * u * u, at),
                            (3.0 * u * u * t, c1),
                            (3.0 * u * t * t, c2),
                            (t * t * t, p),
                        ]);
                        let nearest = points
                            .windows(2)
                            .map(|chord| distance(on_curve, chord[0], chord[1]))
                            .fold(f64::INFINITY, f64::min);
                        worst = worst.max(nearest);
                    }
                    at = p;
                }
                _ => {}
            }
        }
        assert!(worst <= tolerance, "a chord lies {worst} from the circle");
        // The bound is conservative: the chords lie well inside the tolerance.
        assert!(worst > tolerance / 10.0, "{worst}");
    }
}
