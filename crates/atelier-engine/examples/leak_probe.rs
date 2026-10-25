//! Vello's coverage against the exact coverage of the same lines, sample by sample: the A3.1b
//! measurement of the stray coverage (ADR 0077).
//!
//! - `[sheet|text] [k=<1|2|4>]`: each vector node of a golden frame drawn at `k × k` samples in
//!   the compositor's bands, read back and compared with the CPU reference of its `drawn`
//!   lines (not its curves) at 256 lines per sample row: samples off by more than half a level,
//!   samples that took ink where the shape gives none, the worst listed with their 16 × 16 tile.
//! - `classes`: the chords that reach `fine` as slivers, as Vello's f32 in each band: vertical
//!   on a tile's left edge across a tile row (`path_tiling.wgsl` clamps where it clips them to
//!   1e-3 px right of the edge); crossing a tile row's edge within 1e-3 px of a tile's left
//!   edge (clamped too); steep, `|dx/dy| < 5e-4`, not vertical.
//! - `poly=<x,y;…>`: one polygon alone on a 480 × 960 canvas against its reference. With
//!   `tile=<tx,ty>[,<px>,<py>]`, `path_count`, `path_tiling` and the patched `fill_path` of that
//!   tile emulated on the CPU in f32 and compared with the GPU's 8 bits; `strict` takes the
//!   segment's width as written, the default as fast math reassociates it; `unmended` leaves
//!   out ADR 0077's branch; `px,py` traces each segment's contribution at that pixel.
//!
//! ```text
//! cargo run --release -p atelier-engine --example leak_probe -- [sheet|text] [k=4] [classes]
//! cargo run --release -p atelier-engine --example leak_probe -- poly=<x,y;…> [tile=26,56] [strict] [unmended]
//! ```

#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::float_cmp,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::manual_midpoint,
    reason = "a measurement run from the shell: a panic is its failure, stdout its report; the \
              casts, comparisons and sums are Vello's own f32 and tile arithmetic, as its \
              shaders write it"
)]

use std::fmt::Write as _;

use atelier_doc::parse_document;
use atelier_engine::exposure::{Shutter, frame_graph};
use atelier_engine::reference::reference_at;
use atelier_render::{
    Assets, Fill, FillRule, Op, PathEl, RenderGraph, Renderer, VectorBackend, Vello,
};

const TEXT: &[u8] = include_bytes!("../tests/frames/text-frame.json");
const SHEET: &[u8] = include_bytes!("../tests/frames/text-sheet.json");
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);

fn moved(fills: &[Fill], k: f64, dy: f64) -> Vec<Fill> {
    fills
        .iter()
        .map(|f| Fill {
            path: f
                .path
                .iter()
                .map(|el| el.map(|p| [k * p[0], k * p[1] - dy]))
                .collect(),
            rule: f.rule,
        })
        .collect()
}

/// `graph` reduced to vector node `v` and its composite, white, on a `width × height` canvas,
/// the node drawing `fills` at one sample.
fn alone(graph: &RenderGraph, v: usize, fills: &[Fill], width: u32, height: u32) -> RenderGraph {
    let id = graph.nodes[v].id.clone();
    let mut g = graph.clone();
    g.width = width;
    g.height = height;
    g.nodes.retain(|n| match &n.op {
        Op::Vector { .. } => n.id == id,
        Op::Composite { coverage, .. } => coverage.as_ref() == Some(&id),
        Op::Shader { .. } => false,
    });
    for n in &mut g.nodes {
        match &mut n.op {
            Op::Vector {
                fills: f,
                drawn,
                supersample,
                moments,
                ..
            } => {
                f.clone_from(&fills.to_vec());
                drawn.clone_from(&fills.to_vec());
                *supersample = None;
                moments.clear();
            }
            Op::Composite { color, .. } => *color = [1.0, 1.0, 1.0, 1.0],
            Op::Shader { .. } => {}
        }
    }
    g
}

/// A path's lines, as Vello's f32, every subpath closed.
fn lines(path: &[PathEl]) -> Vec<([f32; 2], [f32; 2])> {
    let f = |p: [f64; 2]| [p[0] as f32, p[1] as f32];
    let (mut start, mut at) = ([0.0f32; 2], [0.0f32; 2]);
    let mut out = Vec::new();
    for el in path {
        match *el {
            PathEl::MoveTo(p) => {
                if at != start {
                    out.push((at, start));
                }
                (start, at) = (f(p), f(p));
            }
            PathEl::LineTo(p) => {
                out.push((at, f(p)));
                at = f(p);
            }
            PathEl::Close => {
                if at != start {
                    out.push((at, start));
                }
                at = start;
            }
            PathEl::QuadTo(..) | PathEl::CubicTo(..) => unreachable!("drawn paths are lines"),
        }
    }
    if at != start {
        out.push((at, start));
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().find_map(|a| a.strip_prefix(name));
    let has = |name: &str| args.iter().any(|a| a == name);
    let doc = parse_document(if has("text") { TEXT } else { SHEET }).unwrap();
    let mut assets = Assets::new();
    assets.insert(std::fs::read(FONT).unwrap_or_else(|e| panic!("{FONT}: {e}")));
    let solution = atelier_solver::solve(&doc).unwrap();
    let graph = frame_graph(&doc, &solution, 0, &assets, Shutter::CLOSED).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let v = graph
        .nodes
        .iter()
        .position(|n| matches!(n.op, Op::Vector { .. }))
        .unwrap();
    if let Some(spec) = arg("poly=") {
        polygon(&mut renderer, &graph, v, spec, &args);
        return;
    }
    let k: u32 = arg("k=").map_or(4, |a| a.parse().unwrap());
    let vello = Vello::new(renderer.gpu()).unwrap();
    let kf = f64::from(k);
    let (sw, sh) = (graph.width * k, graph.height * k);
    let band = vello.max_rows(sw).clamp(16, 8192);
    println!(
        "{} frame 0, {k}×{k}: {sw}×{sh} samples, bands of {band} rows ({} tiles across)",
        if has("text") {
            "text-frame"
        } else {
            "text-sheet"
        },
        sw.div_ceil(16)
    );
    for (v, node) in graph.nodes.iter().enumerate() {
        let Op::Vector { drawn, .. } = &node.op else {
            continue;
        };
        if has("classes") {
            classes(&node.id.to_string(), drawn, kf, (sh, band));
            continue;
        }
        let mut worst: Vec<(f64, u32, u32, f32, f64)> = Vec::new();
        let (mut over, mut took, mut lost, mut ink) = (0usize, 0usize, 0usize, 0.0f64);
        let mut first = 0;
        while first < sh {
            let height = band.min(sh - first);
            let g = alone(&graph, v, &moved(drawn, kf, f64::from(first)), sw, height);
            let gpu = renderer.render(&g).unwrap();
            // The reference in windows of 512 rows, the whole width.
            let mut top = 0;
            while top < height {
                let rows = 512.min(height - top);
                let r = alone(
                    &graph,
                    v,
                    &moved(drawn, kf, f64::from(first + top)),
                    sw,
                    rows,
                );
                let exact = reference_at(&r, 256, None);
                for y in 0..rows {
                    for x in 0..sw {
                        let e = exact.linear[4 * (y * sw + x) as usize + 3];
                        let a = gpu.linear[4 * ((top + y) * sw + x) as usize + 3];
                        if e == 0.0 && a > 0.0 {
                            took += 1;
                            ink += f64::from(a);
                        }
                        lost += usize::from(e == 1.0 && a < 1.0);
                        let d = (f64::from(a) - e).abs();
                        if d > 0.5 / 255.0 + 1e-6 {
                            over += 1;
                            worst.push((d, x, first + top + y, a, e));
                        }
                    }
                }
                top += rows;
            }
            first += height;
        }
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!(
            "node {}: {over} samples off by more than half a level; {took} took ink the shape \
             does not give ({ink:.4} sample² in all), {lost} lost ink it does",
            node.id
        );
        for &(d, x, y, a, e) in worst.iter().take(12) {
            println!(
                "  ({x}, {y}), px ({}, {}): drawn {:.2}/255, exact {:.2}/255, off {:.2}; tile \
                 ({}, {}) at ({}, {}) in band {}",
                x / k,
                y / k,
                a * 255.0,
                e * 255.0,
                d * 255.0,
                x / 16,
                (y % band) / 16,
                x % 16,
                (y % band) % 16,
                y / band
            );
        }
    }
}

/// The chord classes that reach `fine` as slivers, in each band.
fn classes(node: &str, drawn: &[Fill], k: f64, (sh, band): (u32, u32)) {
    let (mut on_edge, mut clamped, mut steep, mut total) = (0u64, 0u64, 0u64, 0u64);
    let mut first = 0;
    while first < sh {
        let height = band.min(sh - first);
        for f in moved(drawn, k, f64::from(first)) {
            for (a, b) in lines(&f.path) {
                let (lo, hi) = (a[1].min(b[1]), a[1].max(b[1]));
                if hi < 0.0 || lo > height as f32 || a == b {
                    continue;
                }
                total += 1;
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                if dx == 0.0 {
                    if a[0] % 16.0 == 0.0 && (lo / 16.0).floor() != (hi / 16.0).ceil() - 1.0 {
                        on_edge += 1;
                    }
                } else if dy != 0.0 && (dx / dy).abs() < 5e-4 {
                    steep += 1;
                }
                if dx != 0.0 && dy != 0.0 {
                    let mut y = (lo / 16.0).floor() * 16.0 + 16.0;
                    while y < hi {
                        let x = a[0] + dx * (y - a[1]) / dy;
                        if x - (x / 16.0).floor() * 16.0 < 1e-3 {
                            clamped += 1;
                        }
                        y += 16.0;
                    }
                }
            }
        }
        first += height;
    }
    println!(
        "node {node}: {total} chords; vertical on a tile's left edge across a tile row \
         {on_edge}; crossing a row edge within 1e-3 px of a tile's left edge {clamped}; steep, \
         not vertical {steep}"
    );
}

/// One polygon alone against its reference; with `tile=`, the CPU emulation of that tile.
fn polygon(renderer: &mut Renderer, graph: &RenderGraph, v: usize, spec: &str, args: &[String]) {
    let pts: Vec<[f64; 2]> = spec
        .split(';')
        .map(|p| {
            let c: Vec<f64> = p.split(',').map(|c| c.parse().unwrap()).collect();
            [c[0], c[1]]
        })
        .collect();
    let mut path = vec![PathEl::MoveTo(pts[0])];
    path.extend(pts[1..].iter().map(|&p| PathEl::LineTo(p)));
    path.push(PathEl::Close);
    let (w, h) = (480, 960);
    let fills = [Fill {
        path: path.clone(),
        rule: FillRule::NonZero,
    }];
    let g = alone(graph, v, &fills, w, h);
    let gpu = renderer.render(&g).unwrap();
    let exact = reference_at(&g, 256, None);
    let (mut took, mut worst) = (Vec::new(), 0.0f64);
    for i in 0..(w * h) as usize {
        let (a, e) = (gpu.linear[4 * i + 3], exact.linear[4 * i + 3]);
        worst = worst.max((f64::from(a) - e).abs());
        if e == 0.0 && a > 0.0 {
            took.push((i as u32 % w, i as u32 / w, a * 255.0));
        }
    }
    println!(
        "polygon: worst {:.3}/255; {} px took ink: {:?}",
        worst * 255.0,
        took.len(),
        &took[..took.len().min(12)]
    );
    let Some(t) = args.iter().find_map(|a| a.strip_prefix("tile=")) else {
        return;
    };
    let t: Vec<i32> = t.split(',').map(|c| c.parse().unwrap()).collect();
    let how = Arithmetic {
        fast: !args.iter().any(|a| a == "strict"),
        mended: !args.iter().any(|a| a == "unmended"),
    };
    let (segs, backdrop) = tile_segments(&lines(&path), t[0], t[1]);
    println!("tile ({}, {}): backdrop {backdrop}, {how:?}", t[0], t[1]);
    for s in &segs {
        println!("  {s:?}");
    }
    let trace = (t.len() > 3).then(|| (t[2] as usize, t[3] as usize));
    let cpu = fine(&segs, backdrop, how, trace);
    let mut differ = 0;
    for (r, row) in cpu.iter().enumerate() {
        let mut line = String::new();
        for (c, value) in row.iter().enumerate() {
            let x = t[0] as u32 * 16 + c as u32;
            let y = t[1] as u32 * 16 + r as u32;
            let g = gpu.linear[4 * (y * w + x) as usize + 3];
            differ += usize::from(((value * 255.0).round() / 255.0 - g).abs() > 1e-6);
            let _ = write!(line, " {:6.2}", value * 255.0);
        }
        println!("  {:4}{line}", t[1] * 16 + r as i32);
    }
    println!("emulation against the GPU's 8 bits: {differ} of 256 px differ");
}

/// Vello's segment in a tile: tile-relative points and `y_edge` (`path_tiling.wgsl`).
#[derive(Clone, Copy, Debug)]
struct Seg {
    p0: [f32; 2],
    p1: [f32; 2],
    y_edge: f32,
    line: usize,
}

fn span(a: f32, b: f32) -> u32 {
    (a.max(b).ceil() - a.min(b).floor()).max(1.0) as u32
}

/// `path_count.wgsl` and `path_tiling.wgsl` for `lines` (f32, as Vello's flatten stage emits
/// them), the tile `(tx, ty)` alone: its segments and its backdrop. The bbox is the lines'
/// own, in tiles.
fn tile_segments(lines: &[([f32; 2], [f32; 2])], tx: i32, ty: i32) -> (Vec<Seg>, i32) {
    const ONE_MINUS_ULP: f32 = 0.999_999_94;
    const ROBUST_EPSILON: f32 = 2e-7;
    let bbox_z = lines
        .iter()
        .map(|(a, b)| (a[0].max(b[0]) / 16.0).ceil() as i32)
        .max()
        .unwrap();
    let mut segs = Vec::new();
    let mut backdrop = 0;
    for (ix, &(lp0, lp1)) in lines.iter().enumerate() {
        let is_down = lp1[1] >= lp0[1];
        let (xy0, xy1) = if is_down { (lp0, lp1) } else { (lp1, lp0) };
        let s0 = [xy0[0] * (1.0 / 16.0), xy0[1] * (1.0 / 16.0)];
        let s1 = [xy1[0] * (1.0 / 16.0), xy1[1] * (1.0 / 16.0)];
        let count_x = span(s0[0], s1[0]) - 1;
        let count = count_x + span(s0[1], s1[1]);
        let dx = (s1[0] - s0[0]).abs();
        let dy = s1[1] - s0[1];
        if dx + dy == 0.0 {
            continue;
        }
        if dy == 0.0 && s0[1].floor() == s0[1] {
            continue;
        }
        let idxdy = 1.0 / (dx + dy);
        let mut a = dx * idxdy;
        let is_positive_slope = s1[0] >= s0[0];
        let x_sign: f32 = if is_positive_slope { 1.0 } else { -1.0 };
        let xt0 = (s0[0] * x_sign).floor();
        let c = s0[0] * x_sign - xt0;
        let y0 = s0[1].floor();
        let ytop = if s0[1] == s1[1] {
            s0[1].ceil()
        } else {
            y0 + 1.0
        };
        let b = ((dy * c + dx * (ytop - s0[1])) * idxdy).min(ONE_MINUS_ULP);
        let robust_err = (a * (count as f32 - 1.0) + b).floor() - count_x as f32;
        if robust_err != 0.0 {
            a -= ROBUST_EPSILON * robust_err.signum();
        }
        let x0 = xt0 * x_sign + if is_positive_slope { 0.0 } else { -1.0 };
        let delta = if is_down { -1 } else { 1 };
        let mut last_z = (a * (0.0 - 1.0) + b).floor();
        for i in 0..count {
            let z = (a * i as f32 + b).floor();
            let y = (y0 + i as f32 - z) as i32;
            let x = (x0 + x_sign * z) as i32;
            let top_edge = if i == 0 { y0 == s0[1] } else { last_z == z };
            if top_edge && x + 1 < bbox_z && y == ty && x < tx {
                backdrop += delta;
            }
            if x == tx && y == ty {
                segs.push(tiling(lp0, lp1, i, ix));
            }
            last_z = z;
        }
    }
    (segs, backdrop)
}

/// `path_tiling.wgsl` for segment `seg_within_line` of a line.
fn tiling(lp0: [f32; 2], lp1: [f32; 2], seg_within_line: u32, line: usize) -> Seg {
    const EPSILON: f32 = 1e-6;
    const ONE_MINUS_ULP: f32 = 0.999_999_94;
    const ROBUST_EPSILON: f32 = 2e-7;
    let is_down = lp1[1] >= lp0[1];
    let (mut xy0, mut xy1) = if is_down { (lp0, lp1) } else { (lp1, lp0) };
    let s0 = [xy0[0] * (1.0 / 16.0), xy0[1] * (1.0 / 16.0)];
    let s1 = [xy1[0] * (1.0 / 16.0), xy1[1] * (1.0 / 16.0)];
    let count_x = span(s0[0], s1[0]) - 1;
    let count = count_x + span(s0[1], s1[1]);
    let dx = (s1[0] - s0[0]).abs();
    let dy = s1[1] - s0[1];
    let idxdy = 1.0 / (dx + dy);
    let mut a = dx * idxdy;
    let is_positive_slope = s1[0] >= s0[0];
    let x_sign: f32 = if is_positive_slope { 1.0 } else { -1.0 };
    let xt0 = (s0[0] * x_sign).floor();
    let c = s0[0] * x_sign - xt0;
    let y0i = s0[1].floor();
    let ytop = if s0[1] == s1[1] {
        s0[1].ceil()
    } else {
        y0i + 1.0
    };
    let b = ((dy * c + dx * (ytop - s0[1])) * idxdy).min(ONE_MINUS_ULP);
    let robust_err = (a * (count as f32 - 1.0) + b).floor() - count_x as f32;
    if robust_err != 0.0 {
        a -= ROBUST_EPSILON * robust_err.signum();
    }
    let x0i = (xt0 * x_sign + 0.5 * (x_sign - 1.0)) as i32;
    let z = (a * seg_within_line as f32 + b).floor();
    let x = x0i + (x_sign * z) as i32;
    let y = (y0i + seg_within_line as f32 - z) as i32;
    let tile_xy = [x as f32 * 16.0, y as f32 * 16.0];
    let tile_xy1 = [tile_xy[0] + 16.0, tile_xy[1] + 16.0];
    if seg_within_line > 0 {
        let z_prev = (a * (seg_within_line as f32 - 1.0) + b).floor();
        if z == z_prev {
            let mut xt = xy0[0] + (xy1[0] - xy0[0]) * (tile_xy[1] - xy0[1]) / (xy1[1] - xy0[1]);
            xt = xt.clamp(tile_xy[0] + 1e-3, tile_xy1[0]);
            xy0 = [xt, tile_xy[1]];
        } else {
            let x_clip = if is_positive_slope {
                tile_xy[0]
            } else {
                tile_xy1[0]
            };
            let mut yt = xy0[1] + (xy1[1] - xy0[1]) * (x_clip - xy0[0]) / (xy1[0] - xy0[0]);
            yt = yt.clamp(tile_xy[1] + 1e-3, tile_xy1[1]);
            xy0 = [x_clip, yt];
        }
    }
    if seg_within_line < count - 1 {
        let z_next = (a * (seg_within_line as f32 + 1.0) + b).floor();
        if z == z_next {
            let mut xt = xy0[0] + (xy1[0] - xy0[0]) * (tile_xy1[1] - xy0[1]) / (xy1[1] - xy0[1]);
            xt = xt.clamp(tile_xy[0] + 1e-3, tile_xy1[0]);
            xy1 = [xt, tile_xy1[1]];
        } else {
            let x_clip = if is_positive_slope {
                tile_xy1[0]
            } else {
                tile_xy[0]
            };
            let mut yt = xy0[1] + (xy1[1] - xy0[1]) * (x_clip - xy0[0]) / (xy1[0] - xy0[0]);
            yt = yt.clamp(tile_xy[1] + 1e-3, tile_xy1[1]);
            xy1 = [x_clip, yt];
        }
    }
    let mut y_edge = 1e9;
    let mut p0 = [xy0[0] - tile_xy[0], xy0[1] - tile_xy[1]];
    let mut p1 = [xy1[0] - tile_xy[0], xy1[1] - tile_xy[1]];
    if p0[0] == 0.0 {
        if p1[0] == 0.0 {
            p0[0] = EPSILON;
            if p0[1] == 0.0 {
                p1[0] = EPSILON;
                p1[1] = 16.0;
            } else {
                p1[0] = 2.0 * EPSILON;
                p1[1] = p0[1];
            }
        } else if p0[1] == 0.0 {
            p0[0] = EPSILON;
        } else {
            y_edge = p0[1];
        }
    } else if p1[0] == 0.0 {
        if p1[1] == 0.0 {
            p1[0] = EPSILON;
        } else {
            y_edge = p1[1];
        }
    }
    if p0[0] == p0[0].floor() && p0[0] != 0.0 {
        p0[0] -= EPSILON;
    }
    if p1[0] == p1[0].floor() && p1[0] != 0.0 {
        p1[0] -= EPSILON;
    }
    if !is_down {
        std::mem::swap(&mut p0, &mut p1);
    }
    Seg {
        p0,
        p1,
        y_edge,
        line,
    }
}

/// How the emulated `fill_path` computes a segment's area in a pixel.
#[derive(Clone, Copy, Debug)]
struct Arithmetic {
    /// The segment's width as Metal's fast math may reassociate it, `xmax0 − xmin0`, rather
    /// than `xr − xl` as written.
    fast: bool,
    /// ADR 0077's branch: a segment wholly left of the pixel gives exactly 1, wholly right 0.
    mended: bool,
}

/// The patched `fill_path` of `fine.wgsl` (ADR 0039, ADR 0060, and ADR 0077 when `mended`), the
/// tile's 16 × 16 pixels, four per thread; with `trace`, each segment's contribution at pixel
/// `trace`.
fn fine(
    segs: &[Seg],
    backdrop: i32,
    how: Arithmetic,
    trace: Option<(usize, usize)>,
) -> [[f32; 16]; 16] {
    const AREA_ONE: f32 = 65536.0;
    let mut out = [[0.0f32; 16]; 16];
    for (row, out_row) in out.iter_mut().enumerate() {
        for thread in 0..4usize {
            let xy = [(thread * 4) as f32, row as f32];
            let mut acc = [backdrop * AREA_ONE as i32; 4];
            for s in segs {
                let y = s.p0[1] - xy[1];
                let delta = [s.p1[0] - s.p0[0], s.p1[1] - s.p0[1]];
                let y0 = y.clamp(0.0, 1.0);
                let y1 = (y + delta[1]).clamp(0.0, 1.0);
                let dy = y0 - y1;
                if dy != 0.0 {
                    let vec_y_recip = 1.0 / delta[1];
                    let t0 = (y0 - y) * vec_y_recip;
                    let t1 = (y1 - y) * vec_y_recip;
                    let startx = s.p0[0] - xy[0];
                    let x0 = startx + t0 * delta[0];
                    let x1 = startx + t1 * delta[0];
                    let xmin0 = x0.min(x1);
                    let xmax0 = x0.max(x1);
                    for (i, acc) in acc.iter_mut().enumerate() {
                        let i_f = i as f32;
                        let xl = xmin0 - i_f;
                        let xr = xmax0 - i_f;
                        let w = if how.fast { xmax0 - xmin0 } else { xr - xl };
                        let a = if how.mended && xr <= 0.0 {
                            1.0
                        } else if how.mended && xl >= 1.0 {
                            0.0
                        } else if w == 0.0 {
                            (1.0 - xl).clamp(0.0, 1.0)
                        } else {
                            let left = (xr.min(0.0) - xl).max(0.0);
                            let ml = xl.clamp(0.0, 1.0);
                            let mr = xr.clamp(0.0, 1.0);
                            (left + (mr - ml) * (1.0 - 0.5 * (ml + mr))) / w
                        };
                        let add = (a * dy * AREA_ONE).round() as i32;
                        if trace == Some((thread * 4 + i, row)) && add != 0 {
                            println!(
                                "    line {} seg {:?}->{:?} y_edge {}: area {add}",
                                s.line, s.p0, s.p1, s.y_edge
                            );
                        }
                        *acc += add;
                    }
                }
                let y_edge = delta[0].signum() * (xy[1] - s.y_edge + 1.0).clamp(0.0, 1.0);
                let add = (y_edge * AREA_ONE).round() as i32;
                for (i, acc) in acc.iter_mut().enumerate() {
                    if trace == Some((thread * 4 + i, row)) && add != 0 {
                        println!(
                            "    line {} seg {:?}->{:?}: y_edge {} adds {add}",
                            s.line, s.p0, s.p1, s.y_edge
                        );
                    }
                    *acc += add;
                }
            }
            for i in 0..4 {
                out_row[thread * 4 + i] = (acc[i] as f32 / AREA_ONE).abs().min(1.0);
            }
        }
    }
    out
}
