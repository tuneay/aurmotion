//! The CPU reference render (ADR 0055): the same render graph as the GPU, rasterized and
//! composited on the CPU in f64, independent of the GPU, Vello and the compositor. It is the
//! yardstick the edge accuracy gate measures against (`render-mimarisi.md` §12), not a gate
//! itself.
//!
//! Coverage is the exact area inside the fills, up to two approximations whose error the tests
//! measure:
//! - **Curves** are flattened to lines that stay within [`TOLERANCE`] px of the curve.
//! - **Rows** are integrated over [`SUBROWS`] horizontal lines per pixel row (the midpoint
//!   rule). Along each line, the inside of the fills is found exactly, as intervals in x, and
//!   the union of the node's fills is taken interval by interval; each pixel takes the exact
//!   length of the intervals over it.
//!
//! The midpoint rule is exact while a pixel's covered width changes linearly within one
//! subrow, which holds everywhere but where an edge has a vertex or crosses a pixel's side.
//!
//! A supersampled node (ADR 0069) is rasterized the same way at its samples, `factor` times the
//! frame along each axis with `SUBROWS / factor` lines per sample row, and resolved with the
//! node's filter in f64, its weights summing to exactly 1, the frame's edges repeated: what the
//! GPU's resolve computes, without its 8-bit samples. A node under an open shutter (ADR 0070)
//! is each instant's coverage at its share, summed. A blurred node (ADR 0084) is blurred with
//! the same Gaussian taps in f64, along rows then down columns, the frame's edges repeated; a
//! mask multiplies a composite's coverage; a group composites onto its own frame and merges
//! under its mask, as the compositor does.
//!
//! The output transform is the IEC 61966-2-1 curve in f64 with `powf`. The reference's bits may
//! therefore differ from platform to platform by an ulp; it never decides a pixel of a frame.

use std::collections::BTreeMap;

use atelier_render::{
    Fill, FillRule, Frame, Layering, NodeId, Op, PathEl, RenderGraph, Supersample, Taps,
};

/// The flattening tolerance, px: a flattened curve stays this close to the curve.
pub const TOLERANCE: f64 = 1e-4;

/// Sample lines per pixel row.
pub const SUBROWS: u32 = 256;

/// A frame rendered on the CPU.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Linear premultiplied RGBA, rows top to bottom.
    pub linear: Vec<f64>,
    /// Per pixel: some composited vector node covers it partly, neither 0 nor 1 (a resolved
    /// coverage past either counts too). These are the edge pixels.
    pub edge: Vec<bool>,
}

impl Reference {
    /// Quantized as `atelier_render::Frame::rgb16` quantizes: sRGB-encoded straight RGB,
    /// `⌊v · 65535 + ½⌋`.
    #[must_use]
    pub fn rgb16(&self) -> Vec<u16> {
        self.linear
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| {
                let a = p[3];
                let straight = |c: f64| if a > 0.0 { c / a } else { c };
                [p[0], p[1], p[2]].map(|c| quantize(oetf(straight(c))))
            })
            .collect()
    }

    /// As a frame, in the GPU frame's f32: to measure one reference against another with the
    /// gates that take frames.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the frame's precision is f32"
    )]
    pub fn frame(&self) -> Frame {
        let encoded = self
            .linear
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| {
                let a = p[3];
                let straight = |c: f64| if a > 0.0 { c / a } else { c };
                [
                    oetf(straight(p[0])),
                    oetf(straight(p[1])),
                    oetf(straight(p[2])),
                    a,
                ]
            })
            .map(|v| v as f32)
            .collect();
        Frame {
            width: self.width,
            height: self.height,
            linear: self.linear.iter().map(|&v| v as f32).collect(),
            encoded,
        }
    }
}

/// Renders `graph` on the CPU at [`SUBROWS`] lines per row.
#[must_use]
pub fn reference(graph: &RenderGraph) -> Reference {
    reference_at(graph, SUBROWS, None)
}

/// Renders `graph` on the CPU at `subrows` lines per row (at least 1). With `levels`, coverage
/// is rounded to `levels` steps before compositing, as an 8-bit coverage target (`Some(255)`)
/// stores it: what an exact rasterizer behind such a target would give.
#[must_use]
pub fn reference_at(graph: &RenderGraph, subrows: u32, levels: Option<u32>) -> Reference {
    let (w, h) = (graph.width, graph.height);
    let pixels = w as usize * h as usize;
    let mut linear = vec![0.0f64; pixels * 4];
    let mut edge = vec![false; pixels];
    let mut coverage: BTreeMap<&NodeId, Vec<f64>> = BTreeMap::new();
    // The frames under open groups, innermost last (ADR 0084).
    let mut open: Vec<Vec<f64>> = Vec::new();
    for node in &graph.nodes {
        match &node.op {
            op @ Op::Vector { .. } => {
                coverage.insert(&node.id, covered(op, (w, h), subrows, levels));
            }
            // WGSL has no CPU twin: a shader node is left out, and frames with one are not
            // measured against the reference (ADR 0071).
            Op::Shader { .. } => {}
            Op::Composite {
                color,
                coverage: cover,
                mask,
                layering,
            } => {
                let mask = mask.as_ref().and_then(|id| coverage.get(id));
                match layering {
                    Layering::Open => {
                        open.push(std::mem::replace(&mut linear, vec![0.0f64; pixels * 4]));
                        continue;
                    }
                    Layering::Merge => {
                        let grouped =
                            std::mem::replace(&mut linear, open.pop().unwrap_or_default());
                        for (i, (dst, src)) in linear
                            .as_chunks_mut::<4>()
                            .0
                            .iter_mut()
                            .zip(grouped.as_chunks::<4>().0)
                            .enumerate()
                        {
                            let m = mask.map_or(1.0, |m| m[i]);
                            mark(&mut edge[i], m);
                            let keep = 1.0 - src[3] * m;
                            for (d, s) in dst.iter_mut().zip(src) {
                                *d = s * m + *d * keep;
                            }
                        }
                        continue;
                    }
                    Layering::Over => {}
                }
                let color = color.map(f64::from);
                let cover = cover.as_ref().and_then(|id| coverage.get(id));
                for (i, dst) in linear.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let c = match (cover, mask) {
                        (Some(c), Some(m)) => c[i] * m[i],
                        (Some(c), None) => c[i],
                        (None, Some(m)) => m[i],
                        (None, None) => 1.0,
                    };
                    mark(&mut edge[i], c);
                    let keep = 1.0 - color[3] * c;
                    for (d, s) in dst.iter_mut().zip(color) {
                        *d = s * c + *d * keep;
                    }
                }
            }
        }
    }
    Reference {
        width: w,
        height: h,
        linear,
        edge,
    }
}

/// A vector node's coverage on the CPU: its curves rasterized (supersampled and resolved as the
/// GPU's are), each shutter instant at its share, then its blur (ADR 0084).
fn covered(op: &Op, (w, h): (u32, u32), subrows: u32, levels: Option<u32>) -> Vec<f64> {
    let Op::Vector {
        fills,
        supersample,
        moments,
        blur,
        ..
    } = op
    else {
        return Vec::new();
    };
    let cover = |fills: &[Fill]| -> Vec<f64> {
        let mut c = match supersample {
            None => rasterize(fills, w, h, subrows.max(1)),
            Some(s) => {
                let k = f64::from(s.factor);
                let scaled: Vec<Fill> = fills
                    .iter()
                    .map(|f| Fill {
                        path: f
                            .path
                            .iter()
                            .map(|el| el.map(|p| [k * p[0], k * p[1]]))
                            .collect(),
                        rule: f.rule,
                    })
                    .collect();
                rasterize(
                    &scaled,
                    w * s.factor,
                    h * s.factor,
                    (subrows / s.factor).max(1),
                )
            }
        };
        if let Some(levels) = levels {
            let n = f64::from(levels.max(1));
            for v in &mut c {
                *v = (*v * n).round() / n;
            }
        }
        match supersample {
            None => c,
            Some(s) => resolve(&c, (w, h), *s),
        }
    };
    // Under the shutter, each instant at its share (ADR 0070).
    let c = if moments.is_empty() {
        cover(fills)
    } else {
        let mut sum = vec![0.0; (w * h) as usize];
        for m in moments {
            let weight = f64::from(m.weight);
            for (s, v) in sum.iter_mut().zip(cover(&m.fills)) {
                *s += weight * v;
            }
        }
        sum
    };
    if *blur > 0.0 {
        blurred(&c, (w, h), &atelier_render::exact::gaussian(*blur))
    } else {
        c
    }
}

/// Marks a pixel an edge pixel when a composite's coverage there is neither 0 nor 1.
fn mark(edge: &mut bool, c: f64) {
    #[expect(clippy::float_cmp, reason = "a whole pixel resolves to exactly 0 or 1")]
    if c != 0.0 && c != 1.0 {
        *edge = true;
    }
}

/// A coverage blurred with `taps` along rows, then down columns, the frame's edges repeated: the
/// compositor's blur in f64 (ADR 0084).
fn blurred(coverage: &[f64], (width, height): (u32, u32), taps: &Taps<f64>) -> Vec<f64> {
    let (w, h) = (width as usize, height as usize);
    let at = |base: usize, t: usize, last: usize| {
        let j = i64::try_from(base).unwrap_or(i64::MAX)
            + i64::from(taps.first)
            + i64::try_from(t).unwrap_or(i64::MAX);
        usize::try_from(j.max(0)).unwrap_or(0).min(last)
    };
    let mut across = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            across[y * w + x] = taps
                .weights
                .iter()
                .enumerate()
                .map(|(t, wt)| wt * coverage[y * w + at(x, t, w - 1)])
                .fold(0.0, |a, v| a + v);
        }
    }
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = taps
                .weights
                .iter()
                .enumerate()
                .map(|(t, wt)| wt * across[at(y, t, h - 1) * w + x])
                .fold(0.0, |a, v| a + v);
        }
    }
    out
}

/// Sample coverage, `factor` times the frame along each axis, resolved to one value per pixel
/// with `supersample`'s filter: rows, then columns, the frame's edges repeated.
fn resolve(samples: &[f64], (width, height): (u32, u32), supersample: Supersample) -> Vec<f64> {
    let taps = supersample.taps();
    let factor = supersample.factor as usize;
    let (w, h) = (width as usize, height as usize);
    let (sw, sh) = (w * factor, h * factor);
    let at = |base: usize, t: usize, last: usize| {
        let j = i64::try_from(base).unwrap_or(i64::MAX)
            + i64::from(taps.first)
            + i64::try_from(t).unwrap_or(i64::MAX);
        usize::try_from(j.max(0)).unwrap_or(0).min(last)
    };
    let mut across = vec![0.0; w * sh];
    for row in 0..sh {
        for x in 0..w {
            across[row * w + x] = taps
                .weights
                .iter()
                .enumerate()
                .map(|(t, wt)| wt * samples[row * sw + at(x * factor, t, sw - 1)])
                .fold(0.0, |a, v| a + v);
        }
    }
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = taps
                .weights
                .iter()
                .enumerate()
                .map(|(t, wt)| wt * across[at(y * factor, t, sh - 1) * w + x])
                .fold(0.0, |a, v| a + v);
        }
    }
    out
}

/// The sRGB transfer function on `[0, 1]`.
fn oetf(v: f64) -> f64 {
    let x = v.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        12.92 * x
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to [0, 65535.5); truncation of a non-negative value is floor"
)]
fn quantize(v: f64) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}

/// A line of a flattened fill, `y0 < y1`, its winding `+1` downward, `−1` upward.
#[derive(Clone, Copy, Debug)]
struct Edge {
    fill: usize,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    winding: i32,
}

/// The union coverage of `fills` in a `width × height` frame.
#[expect(
    clippy::float_cmp,
    reason = "exactly horizontal lines cross no sample line"
)]
fn rasterize(fills: &[Fill], width: u32, height: u32, subrows: u32) -> Vec<f64> {
    let (w, h) = (width as usize, height);
    let mut edges = Vec::new();
    for (i, fill) in fills.iter().enumerate() {
        flatten(&fill.path, &mut |a, b| {
            if a[1] != b[1] {
                let (top, bottom, winding) = if a[1] < b[1] { (a, b, 1) } else { (b, a, -1) };
                edges.push(Edge {
                    fill: i,
                    x0: top[0],
                    y0: top[1],
                    x1: bottom[0],
                    y1: bottom[1],
                    winding,
                });
            }
        });
    }
    edges.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    let mut out = vec![0.0f64; w * h as usize];
    let weight = 1.0 / f64::from(subrows);
    let mut next = 0;
    let mut active: Vec<Edge> = Vec::new();
    let mut crossings: Vec<(usize, f64, i32)> = Vec::new();
    let mut spans: Vec<(f64, f64)> = Vec::new();
    for row in 0..h {
        for k in 0..subrows {
            let line_y = f64::from(row) + (f64::from(k) + 0.5) * weight;
            while next < edges.len() && edges[next].y0 <= line_y {
                active.push(edges[next]);
                next += 1;
            }
            // Half open: an edge spans [y0, y1), so a vertex on the line counts once.
            active.retain(|e| e.y1 > line_y);
            if active.is_empty() {
                continue;
            }
            crossings.clear();
            crossings.extend(active.iter().map(|e| {
                let x = e.x0 + (line_y - e.y0) * (e.x1 - e.x0) / (e.y1 - e.y0);
                (e.fill, x, e.winding)
            }));
            crossings.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            spans.clear();
            for group in crossings.chunk_by(|a, b| a.0 == b.0) {
                let rule = fills[group[0].0].rule;
                let mut winding = 0;
                for pair in group.windows(2) {
                    winding += pair[0].2;
                    let inside = match rule {
                        FillRule::NonZero => winding != 0,
                        FillRule::EvenOdd => winding % 2 != 0,
                    };
                    if inside && pair[1].1 > pair[0].1 {
                        spans.push((pair[0].1, pair[1].1));
                    }
                }
            }
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let line = &mut out[row as usize * w..(row as usize + 1) * w];
            let mut open: Option<(f64, f64)> = None;
            for &(a, b) in &spans {
                match open {
                    Some((s, e)) if a <= e => open = Some((s, e.max(b))),
                    Some(done) => {
                        add_span(line, done, weight);
                        open = Some((a, b));
                    }
                    None => open = Some((a, b)),
                }
            }
            if let Some(done) = open {
                add_span(line, done, weight);
            }
        }
    }
    for c in &mut out {
        // Sums of 64 weights of exactly representable lengths can land an ulp past 1.
        *c = c.clamp(0.0, 1.0);
    }
    out
}

/// Adds `weight ×` the length of `[a, b]` over each pixel of `line`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to the line's pixels before the cast"
)]
fn add_span(line: &mut [f64], (a, b): (f64, f64), weight: f64) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a frame's width is far below 2^53"
    )]
    let width = line.len() as f64;
    let (a, b) = (a.clamp(0.0, width), b.clamp(0.0, width));
    if b <= a {
        return;
    }
    let first = a.floor() as usize;
    let last = (b.ceil() as usize).min(line.len());
    for (x, c) in line.iter_mut().enumerate().take(last).skip(first) {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a frame's width is far below 2^53"
        )]
        let left = x as f64;
        let overlap = b.min(left + 1.0) - a.max(left);
        if overlap > 0.0 {
            *c += weight * overlap;
        }
    }
}

/// Calls `line` for each line of `path` flattened within [`TOLERANCE`]; every subpath closed.
#[expect(
    clippy::float_cmp,
    reason = "a subpath is closed unless it ends exactly at its start"
)]
fn flatten(path: &[PathEl], line: &mut impl FnMut([f64; 2], [f64; 2])) {
    let (mut start, mut at) = ([0.0; 2], [0.0; 2]);
    let mut open = false;
    for el in path {
        match *el {
            PathEl::MoveTo(p) => {
                if open && at != start {
                    line(at, start);
                }
                (start, at, open) = (p, p, true);
            }
            PathEl::LineTo(p) => {
                line(at, p);
                at = p;
            }
            PathEl::QuadTo(ctrl, end) => {
                // B'' = 2(p0 − 2c + p): chords over n even steps stay within |B''| / (8n²).
                let n = steps(2.0 * norm(second(at, ctrl, end)));
                let from = at;
                curve(n, at, line, |t| {
                    let u = 1.0 - t;
                    mix(&[(u * u, from), (2.0 * u * t, ctrl), (t * t, end)])
                });
                at = end;
            }
            PathEl::CubicTo(c1, c2, end) => {
                // |B''| ≤ 6 · max(|p0 − 2c1 + c2|, |c1 − 2c2 + p|).
                let bound = norm(second(at, c1, c2)).max(norm(second(c1, c2, end)));
                let n = steps(6.0 * bound);
                let from = at;
                curve(n, at, line, |t| {
                    let u = 1.0 - t;
                    mix(&[
                        (u * u * u, from),
                        (3.0 * u * u * t, c1),
                        (3.0 * u * t * t, c2),
                        (t * t * t, end),
                    ])
                });
                at = end;
            }
            PathEl::Close => {
                if at != start {
                    line(at, start);
                }
                at = start;
            }
        }
    }
    if open && at != start {
        line(at, start);
    }
}

/// Steps so chords stay within [`TOLERANCE`] of a curve whose second derivative is at most
/// `bound`: `bound / (8n²) ≤ TOLERANCE`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a positive count, far below u32::MAX for any canvas"
)]
fn steps(bound: f64) -> u32 {
    ((bound / (8.0 * TOLERANCE)).sqrt().ceil() as u32).max(1)
}

fn curve(
    n: u32,
    from: [f64; 2],
    line: &mut impl FnMut([f64; 2], [f64; 2]),
    at: impl Fn(f64) -> [f64; 2],
) {
    let mut prev = from;
    for i in 1..=n {
        let p = at(f64::from(i) / f64::from(n));
        line(prev, p);
        prev = p;
    }
}

fn second(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> [f64; 2] {
    [a[0] - 2.0 * b[0] + c[0], a[1] - 2.0 * b[1] + c[1]]
}

fn norm(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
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

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Fill {
        Fill {
            path: vec![
                PathEl::MoveTo([x0, y0]),
                PathEl::LineTo([x1, y0]),
                PathEl::LineTo([x1, y1]),
                PathEl::LineTo([x0, y1]),
                PathEl::Close,
            ],
            rule: FillRule::NonZero,
        }
    }

    fn total(c: &[f64]) -> f64 {
        c.iter().sum()
    }

    #[test]
    fn a_rectangle_covers_its_exact_area() {
        let c = rasterize(&[rect(1.25, 2.5, 4.75, 5.0)], 8, 8, SUBROWS);
        assert!((total(&c) - 3.5 * 2.5).abs() < 1e-12, "{}", total(&c));
        // Row 2 is half covered, from x = 1.25: pixel 1 a quarter of it.
        assert!((c[2 * 8 + 1] - 0.75 * 0.5).abs() < 1e-12);
        assert!((c[3 * 8 + 2] - 1.0).abs() < 1e-12);
        assert_eq!(c[3 * 8 + 5], 0.0);
    }

    #[test]
    fn a_triangle_is_exact_away_from_its_vertices() {
        // A slanted edge through pixels: the midpoint rule is exact for its linear width.
        let tri = Fill {
            path: vec![
                PathEl::MoveTo([0.0, 0.0]),
                PathEl::LineTo([8.0, 0.0]),
                PathEl::LineTo([0.0, 8.0]),
                PathEl::Close,
            ],
            rule: FillRule::NonZero,
        };
        let c = rasterize(&[tri], 8, 8, SUBROWS);
        assert!((total(&c) - 32.0).abs() < 1e-9);
        // Diagonal pixels are half covered.
        for i in 0..8 {
            assert!(
                (c[i * 8 + (7 - i)] - 0.5).abs() < 1e-9,
                "{i}: {}",
                c[i * 8 + 7 - i]
            );
        }
    }

    #[test]
    fn overlapping_fills_cover_their_union_once() {
        let c = rasterize(
            &[rect(0.0, 0.0, 3.0, 2.0), rect(2.0, 0.0, 5.0, 2.0)],
            8,
            4,
            SUBROWS,
        );
        assert!((total(&c) - 10.0).abs() < 1e-12);
        assert!(c.iter().all(|&v| v <= 1.0));
    }

    #[test]
    fn rules_decide_the_hole() {
        // Two nested squares wound the same way: nonzero fills the hole, even-odd leaves it.
        let mut nested = rect(0.0, 0.0, 6.0, 6.0);
        nested.path.extend(rect(2.0, 2.0, 4.0, 4.0).path);
        let nonzero = rasterize(std::slice::from_ref(&nested), 6, 6, SUBROWS);
        nested.rule = FillRule::EvenOdd;
        let evenodd = rasterize(&[nested], 6, 6, SUBROWS);
        assert!((total(&nonzero) - 36.0).abs() < 1e-12);
        assert!((total(&evenodd) - 32.0).abs() < 1e-12);
    }

    #[test]
    fn a_disc_converges_to_its_area() {
        // Four cubic arcs of radius 3 at (4, 4); the cubic circle's own area, not π r².
        let (r, k) = (3.0, 0.552_284_749_830_793_4 * 3.0);
        let (cx, cy) = (4.0, 4.0);
        let disc = Fill {
            path: vec![
                PathEl::MoveTo([cx + r, cy]),
                PathEl::CubicTo([cx + r, cy + k], [cx + k, cy + r], [cx, cy + r]),
                PathEl::CubicTo([cx - k, cy + r], [cx - r, cy + k], [cx - r, cy]),
                PathEl::CubicTo([cx - r, cy - k], [cx - k, cy - r], [cx, cy - r]),
                PathEl::CubicTo([cx + k, cy - r], [cx + r, cy - k], [cx + r, cy]),
                PathEl::Close,
            ],
            rule: FillRule::NonZero,
        };
        // The cubic approximation of a quarter circle encloses 2.7e-4 r² more than the arc
        // (Bézier circle, k = 0.5523); its area is π r² (1 + 2.7e-4 · 4/π) closely.
        let fine = rasterize(std::slice::from_ref(&disc), 8, 8, 1024);
        let coarse = rasterize(&[disc], 8, 8, SUBROWS);
        let worst = fine
            .iter()
            .zip(&coarse)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(worst < 2e-4, "{SUBROWS} against 1024 subrows: {worst}");
        let area = std::f64::consts::PI * r * r;
        assert!(
            (total(&fine) - area).abs() / area < 1e-3,
            "{}",
            total(&fine)
        );
    }

    #[test]
    fn quantization_and_encoding_match_the_renderer() {
        assert_eq!(quantize(0.0), 0);
        assert_eq!(quantize(1.0), 65535);
        assert!((oetf(0.5) - 0.735_356_983_052_449_8).abs() < 1e-12);
        assert!((oetf(0.001) - 0.012_92).abs() < 1e-15);
    }
}
