//! The hairline measurement (ADR 0037): the thinnest stroke of a glyph.
//!
//! A stroke is a run of outline with two nearly parallel edges whose distance holds. The
//! measure walks each contour at a fixed step; at each sample it casts a ray inward and finds
//! where the ray leaves the filled region (nonzero rule, so overlapping contours of variable
//! fonts count as one shape). The distance is a thickness when the exit edge is within 15° of
//! parallel to the sample's edge. A thickness counts only if every sample within that same
//! distance along the contour also has one, all within a factor of 1.25. Over a run twice as
//! long as the stroke is thick, that bounds a taper to about 6°: so corners, tapered tips and
//! ball terminals, where the distance falls to zero, are not strokes.
//!
//! Only `+ − × ÷` and `sqrt` touch the numbers: the result is the same on every platform.

use crate::Seg;

/// Samples per em along a contour: the step is `units_per_em / STEPS_PER_EM`.
pub(crate) const STEPS_PER_EM: f64 = 1000.0;
/// sin 15°: the most two edges of one stroke may diverge.
const PARALLEL: f64 = 0.258_819_045_102_520_74;
/// The most a stroke's thickness may vary over a run as long as twice itself.
const STEADY: f64 = 1.25;

/// The thinnest stroke of a block's glyphs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hairline {
    /// The glyph it is in.
    pub glyph: u32,
    /// Where, in the glyph's font units (y up): the two edge points.
    pub stroke: Stroke,
    /// Its thickness in ems.
    pub em: f64,
    /// Its thickness in design pixels at the block's size.
    pub px: f64,
}

type P = [f64; 2];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn length(a: P) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}

fn along(o: P, u: P, t: f64) -> P {
    [o[0] + t * u[0], o[1] + t * u[1]]
}

/// A stroke's thickness and where it was measured, in the outline's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// The thickness.
    pub thickness: f64,
    /// The point on one edge.
    pub from: [f64; 2],
    /// The point across, on the other edge.
    pub to: [f64; 2],
}

/// The thinnest stroke of `outline`, sampled every `step` units; `None` if it has no stroke.
#[must_use]
pub fn thinnest(outline: &[Seg], step: f64) -> Option<Stroke> {
    let contours = flatten(outline, step);
    let edges: Vec<(P, P)> = contours
        .iter()
        .flat_map(|c| (0..c.len()).map(move |i| (c[i], c[(i + 1) % c.len()])))
        .filter(|&(a, b)| length(sub(b, a)) > 0.0)
        .collect();
    let eps = step / 64.0;
    let mut best: Option<Stroke> = None;
    for contour in &contours {
        let samples = samples(contour, step);
        let total = samples.last().map_or(0.0, |s| s.end);
        let across: Vec<Option<(f64, P)>> = samples
            .iter()
            .map(|s| measure(&edges, s.at, s.dir, eps))
            .collect();
        for (i, s) in samples.iter().enumerate() {
            let Some((t, inward)) = across[i] else {
                continue;
            };
            // The run reaches `t` each way, and at least two samples, so a thickness near the
            // step is not judged on its neighbours alone.
            let reach = t.max(2.0 * step);
            let (mut lo, mut hi, mut count, mut whole) = (t, t, 0usize, true);
            for (j, other) in samples.iter().enumerate() {
                let d = (other.arc - s.arc).abs();
                if d.min(total - d) > reach {
                    continue;
                }
                count += 1;
                match across[j] {
                    Some((u, _)) => {
                        lo = lo.min(u);
                        hi = hi.max(u);
                    }
                    None => whole = false,
                }
            }
            if whole && count >= 3 && hi <= STEADY * lo && best.is_none_or(|b| t < b.thickness) {
                best = Some(Stroke {
                    thickness: t,
                    from: s.at,
                    to: along(s.at, inward, t),
                });
            }
        }
    }
    best
}

/// The contours as closed polylines; curves split into pieces no longer than about `step`.
fn flatten(outline: &[Seg], step: f64) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    let mut current: Vec<P> = Vec::new();
    let mut last = [0.0, 0.0];
    let pieces = |len: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 1–256 first"
        )]
        let n = (len / step).ceil().clamp(1.0, 256.0) as u32;
        n
    };
    for seg in outline {
        match *seg {
            Seg::Move(p) => {
                if current.len() > 2 {
                    out.push(std::mem::take(&mut current));
                }
                current.clear();
                current.push(p);
                last = p;
            }
            Seg::Line(p) => {
                current.push(p);
                last = p;
            }
            Seg::Quad(control, end) => {
                let n = pieces(length(sub(control, last)) + length(sub(end, control)));
                current.extend(
                    (1..=n).map(|k| quad_at(last, control, end, f64::from(k) / f64::from(n))),
                );
                last = end;
            }
            Seg::Cubic(c1, c2, end) => {
                let n = pieces(length(sub(c1, last)) + length(sub(c2, c1)) + length(sub(end, c2)));
                current.extend(
                    (1..=n).map(|k| cubic_at([last, c1, c2, end], f64::from(k) / f64::from(n))),
                );
                last = end;
            }
            Seg::Close => {
                if current.len() > 2 {
                    out.push(std::mem::take(&mut current));
                }
                current.clear();
            }
        }
    }
    if current.len() > 2 {
        out.push(current);
    }
    for c in &mut out {
        if c.len() > 1 && c.first() == c.last() {
            c.pop();
        }
    }
    out
}

/// The quadratic bezier from `start` through `control` to `end` at `t`.
fn quad_at(start: P, control: P, end: P, t: f64) -> P {
    let u = 1.0 - t;
    let (w0, w1, w2) = (u * u, 2.0 * u * t, t * t);
    [
        w0 * start[0] + w1 * control[0] + w2 * end[0],
        w0 * start[1] + w1 * control[1] + w2 * end[1],
    ]
}

/// The cubic bezier on `points` at `t`.
fn cubic_at(points: [P; 4], t: f64) -> P {
    let u = 1.0 - t;
    let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    let mut out = [0.0, 0.0];
    for (w, p) in weights.iter().zip(points) {
        out[0] += w * p[0];
        out[1] += w * p[1];
    }
    out
}

/// A point on a contour: where, its edge's unit direction, its arc position, and the arc
/// length up to the end of its piece.
struct Sample {
    at: P,
    dir: P,
    arc: f64,
    end: f64,
}

fn samples(contour: &[P], step: f64) -> Vec<Sample> {
    let mut out = Vec::new();
    let mut arc = 0.0;
    for i in 0..contour.len() {
        let (a, b) = (contour[i], contour[(i + 1) % contour.len()]);
        let len = length(sub(b, a));
        if len == 0.0 {
            continue;
        }
        let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a positive count of pieces, far below u32::MAX"
        )]
        let n = (len / step).ceil().max(1.0) as u32;
        let piece = len / f64::from(n);
        for k in 0..n {
            let mid = piece * (f64::from(k) + 0.5);
            out.push(Sample {
                at: along(a, dir, mid),
                dir,
                arc: arc + mid,
                end: arc + piece * f64::from(k + 1),
            });
        }
        arc += len;
    }
    out
}

/// The nonzero winding number of `q`.
fn winding(edges: &[(P, P)], q: P) -> i32 {
    let mut w = 0;
    for &(a, b) in edges {
        let side = cross(sub(b, a), sub(q, a));
        if a[1] <= q[1] && q[1] < b[1] && side > 0.0 {
            w += 1;
        } else if b[1] <= q[1] && q[1] < a[1] && side < 0.0 {
            w -= 1;
        }
    }
    w
}

/// The distance from `p` across the filled region to where an inward ray leaves it, if the
/// exit edge runs parallel to `dir`; with the inward direction.
fn measure(edges: &[(P, P)], p: P, dir: P, eps: f64) -> Option<(f64, P)> {
    let left = [-dir[1], dir[0]];
    // An edge inside another contour (an overlap) is not a side of a stroke.
    let inward = match (
        winding(edges, along(p, left, eps)) != 0,
        winding(edges, along(p, left, -eps)) != 0,
    ) {
        (true, false) => left,
        (false, true) => [dir[1], -dir[0]],
        _ => return None,
    };
    let mut hits: Vec<(f64, P)> = edges
        .iter()
        .filter_map(|&(a, b)| {
            let e = sub(b, a);
            let denom = cross(inward, e);
            if denom == 0.0 {
                return None;
            }
            let ao = sub(a, p);
            let t = cross(ao, e) / denom;
            let s = cross(ao, inward) / denom;
            (t > eps && (0.0..=1.0).contains(&s)).then_some((t, e))
        })
        .collect();
    hits.sort_by(|x, y| x.0.total_cmp(&y.0));
    let (t, e) = hits
        .into_iter()
        .find(|&(t, _)| winding(edges, along(p, inward, t + eps)) == 0)?;
    (cross(dir, e).abs() <= PARALLEL * length(e)).then_some((t, inward))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polygon(points: &[P]) -> Vec<Seg> {
        let mut out = vec![Seg::Move(points[0])];
        out.extend(points[1..].iter().map(|&p| Seg::Line(p)));
        out.push(Seg::Close);
        out
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_bar_is_as_thick_as_its_short_side() {
        let bar = polygon(&[[0.0, 0.0], [400.0, 0.0], [400.0, 12.0], [0.0, 12.0]]);
        assert!(close(
            thinnest(&bar, 1.0).expect("a stroke").thickness,
            12.0
        ));
        // Winding does not matter.
        let reversed = polygon(&[[0.0, 0.0], [0.0, 12.0], [400.0, 12.0], [400.0, 0.0]]);
        assert!(close(
            thinnest(&reversed, 1.0).expect("a stroke").thickness,
            12.0
        ));
    }

    #[test]
    fn an_h_measures_its_crossbar_not_its_corners() {
        // Stems 80 wide, a crossbar 9 high.
        let h = polygon(&[
            [0.0, 0.0],
            [80.0, 0.0],
            [80.0, 300.0],
            [320.0, 300.0],
            [320.0, 0.0],
            [400.0, 0.0],
            [400.0, 700.0],
            [320.0, 700.0],
            [320.0, 309.0],
            [80.0, 309.0],
            [80.0, 700.0],
            [0.0, 700.0],
        ]);
        assert!(close(thinnest(&h, 1.0).expect("a stroke").thickness, 9.0));
    }

    #[test]
    fn a_ring_measures_its_wall_through_the_curve() {
        // Two concentric circles, outer r 100 and inner r 96, as 64-gons in opposite turns.
        let circle = |r: f64, turn: f64| {
            let n = 64;
            let points: Vec<P> = (0..n)
                .map(|k| {
                    let a = turn * std::f64::consts::TAU * f64::from(k) / f64::from(n);
                    [r * a.cos(), r * a.sin()]
                })
                .collect();
            polygon(&points)
        };
        let mut ring = circle(100.0, 1.0);
        ring.extend(circle(96.0, -1.0));
        let t = thinnest(&ring, 0.5).expect("a stroke").thickness;
        assert!((3.8..=4.2).contains(&t), "{t}");
    }

    #[test]
    fn a_wedge_has_no_stroke() {
        // Its edges diverge by 11°: thickness never holds.
        let wedge = polygon(&[[0.0, 0.0], [500.0, -50.0], [500.0, 50.0]]);
        assert_eq!(thinnest(&wedge, 1.0), None);
    }

    #[test]
    fn overlapping_contours_measure_as_one_shape() {
        // Two bars 20 thick overlapping in a cross: the overlap edges are not exits.
        let mut cross_shape = polygon(&[[0.0, 0.0], [400.0, 0.0], [400.0, 20.0], [0.0, 20.0]]);
        cross_shape.extend(polygon(&[
            [190.0, -200.0],
            [210.0, -200.0],
            [210.0, 220.0],
            [190.0, 220.0],
        ]));
        assert!(close(
            thinnest(&cross_shape, 1.0).expect("a stroke").thickness,
            20.0
        ));
    }
}
