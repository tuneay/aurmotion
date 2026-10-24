//! The A2.5 measurement (ADR 0060): the golden set (ADR 0056) rendered with curves flattened
//! either by Vello's shader (its fixed tolerance, patched or not) or on the CPU within a
//! tolerance, and for every frame: edge error against the CPU reference (ADR 0055), whether
//! three renders agree bit for bit, the render time, and Vello's line and per-tile segment
//! counts against its buffers; then hairline flicker on the moving text (ADR 0057). Since
//! ADR 0063 the graph unites a glyph's overlapping contours before the backend sees them, so
//! the time to compile the graph (shaping, flattening and the union) is measured too, apart
//! from the render.
//!
//! ```text
//! cargo run --release -p atelier-engine --example flatten_gate -- [cpu=<px>] [repeat=<n>] [count] [4k]
//! ```
//!
//! - `cpu=<px>`: flatten curves on the CPU within that tolerance; without it Vello's shader
//!   flattens.
//! - `repeat=<n>`: renders per frame behind the time, a median; 5 without it.
//! - `count`: read Vello's bump counters (lines, per-tile segments, failed stages). Vello
//!   downloads them only with `--features vello/debug_layers`; without the feature it prints
//!   `n/a`.
//! - `4k`: add the first frame and the sheet at 3840 × 2160, every pixel value scaled.
//!
//! The reports behind the decision are in ADR 0060.

#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "a measurement run from the shell: a panic is its failure, stdout its report"
)]

use std::fmt::Write as _;
use std::time::Instant;

use atelier_doc::{Document, parse_document};
use atelier_engine::gate::{RowLight, edge_error, edge_line, flicker_line};
use atelier_engine::reference::reference;
use atelier_render::{
    Assets, Fill, FillRule, Gpu, Op, PathEl, RenderGraph, Renderer, VELLO_CAPACITY, Vello, compile,
    flatten,
};
use vello::kurbo::{Affine, BezPath, Point};
use vello::peniko::{Color, Fill as Rule};
use vello::{AaConfig, AaSupport, RenderParams, RendererOptions, Scene};

const FIRST: &[u8] = include_bytes!("../tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../tests/frames/sparkle.svg");
const POLYGON: &[u8] = include_bytes!("../tests/frames/polygon.svg");
const TEXT: &[u8] = include_bytes!("../tests/frames/text-frame.json");
const SHEET: &[u8] = include_bytes!("../tests/frames/text-sheet.json");
const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);

struct Case {
    name: String,
    doc: Document,
    assets: Assets,
    frame: i64,
}

impl Case {
    fn graph(&self) -> RenderGraph {
        let solution = atelier_solver::solve(&self.doc).unwrap();
        let scene = atelier_eval::evaluate(&self.doc, &solution, self.frame).unwrap();
        compile(&scene, &self.assets).unwrap()
    }
}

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

fn mark(svg: &[u8], scale: u64) -> (Document, Assets) {
    let mut assets = Assets::new();
    let hash = assets.insert(svg.to_vec());
    let json = scale_px(FIRST, scale).replace(SPARKLE_HASH, &hash);
    (parse_document(json.as_bytes()).unwrap(), assets)
}

fn text(json: &[u8], scale: u64) -> (Document, Assets) {
    let mut assets = Assets::new();
    assets.insert(std::fs::read(FONT).unwrap_or_else(|e| panic!("{FONT}: {e}")));
    (
        parse_document(scale_px(json, scale).as_bytes()).unwrap(),
        assets,
    )
}

fn cases(with_4k: bool) -> Vec<Case> {
    let mut set = Vec::new();
    let mut push = |name: &str, (doc, assets): (Document, Assets), frame: i64| {
        set.push(Case {
            name: format!("{name} {frame}"),
            doc,
            assets,
            frame,
        });
    };
    for frame in [0, 51, 59] {
        push("first-frame", mark(SPARKLE, 1), frame);
    }
    push("polygon-frame", mark(POLYGON, 1), 0);
    for frame in [0, 30] {
        push("text-frame", text(TEXT, 1), frame);
    }
    push("text-sheet", text(SHEET, 1), 0);
    if with_4k {
        push("first-frame-4k", mark(SPARKLE, 3), 0);
        push("text-sheet-4k", text(SHEET, 2), 0);
    }
    set
}

/// Vello's bump counters after one render of a graph's vector nodes, summed.
struct Counter {
    gpu: Gpu,
    renderer: vello::Renderer,
}

#[derive(Default)]
struct Bump {
    lines: u64,
    seg_counts: u64,
    segments: u64,
    failed: u32,
}

impl Counter {
    fn new() -> Counter {
        let gpu = Gpu::new().unwrap();
        let renderer = vello::Renderer::new(
            &gpu.device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: AaSupport::area_only(),
                num_init_threads: std::num::NonZeroUsize::new(1),
                pipeline_cache: None,
            },
        )
        .unwrap();
        Counter { gpu, renderer }
    }

    #[expect(
        deprecated,
        reason = "render_to_texture_async is the only way to read the bump counters"
    )]
    fn count(&mut self, graph: &RenderGraph, cpu: Option<f64>) -> Option<Bump> {
        let mut total = Bump::default();
        for node in &graph.nodes {
            let Op::Vector { drawn, .. } = &node.op else {
                continue;
            };
            // What the backend draws: since ADR 0063 lines only, so `cpu` has nothing left
            // to flatten here and the counts are the shipped renderer's.
            let scene = scene(drawn, cpu);
            let texture = self
                .gpu
                .device
                .create_texture(&vello::wgpu::TextureDescriptor {
                    label: Some("count"),
                    size: vello::wgpu::Extent3d {
                        width: graph.width,
                        height: graph.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: vello::wgpu::TextureDimension::D2,
                    format: vello::wgpu::TextureFormat::Rgba8Unorm,
                    usage: vello::wgpu::TextureUsages::STORAGE_BINDING
                        | vello::wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
            let view = texture.create_view(&vello::wgpu::TextureViewDescriptor::default());
            // wgpu's readback callback fires only while the device is polled: Vello's helper.
            let bump = vello::util::block_on_wgpu(
                &self.gpu.device,
                self.renderer.render_to_texture_async(
                    &self.gpu.device,
                    &self.gpu.queue,
                    &scene,
                    &view,
                    &RenderParams {
                        base_color: Color::TRANSPARENT,
                        width: graph.width,
                        height: graph.height,
                        antialiasing_method: AaConfig::Area,
                    },
                    vello::low_level::DebugLayers::none(),
                ),
            )
            .unwrap()?;
            total.lines += u64::from(bump.lines);
            total.seg_counts += u64::from(bump.seg_counts);
            total.segments += u64::from(bump.segments);
            total.failed |= bump.failed;
        }
        Some(total)
    }
}

/// The scene the backend encodes: the fills, flattened on the CPU within `cpu` if asked.
fn scene(fills: &[Fill], cpu: Option<f64>) -> Scene {
    let mut scene = Scene::new();
    for fill in fills {
        let rule = match fill.rule {
            FillRule::NonZero => Rule::NonZero,
            FillRule::EvenOdd => Rule::EvenOdd,
        };
        let path = cpu.map_or_else(|| fill.path.clone(), |t| flatten(&fill.path, t));
        scene.fill(rule, Affine::IDENTITY, Color::WHITE, None, &bez(&path));
    }
    scene
}

fn bez(path: &[PathEl]) -> BezPath {
    let p = |q: [f64; 2]| Point::new(q[0], q[1]);
    let mut b = BezPath::new();
    for el in path {
        match *el {
            PathEl::MoveTo(a) => b.move_to(p(a)),
            PathEl::LineTo(a) => b.line_to(p(a)),
            PathEl::QuadTo(c, a) => b.quad_to(p(c), p(a)),
            PathEl::CubicTo(c1, c2, a) => b.curve_to(p(c1), p(c2), p(a)),
            PathEl::Close => b.close_path(),
        }
    }
    b
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| {
        args.iter()
            .find_map(|a| a.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
    };
    let cpu: Option<f64> = value("cpu").map(|v| v.parse().unwrap());
    let repeat: usize = value("repeat").map_or(5, |v| v.parse().unwrap());
    let with_count = args.iter().any(|a| a == "count");
    let with_4k = args.iter().any(|a| a == "4k");

    let gpu = Gpu::new().unwrap();
    let vello = Vello::with_flattening(&gpu, cpu).unwrap();
    let mut renderer = Renderer::with_backend(gpu, Box::new(vello));
    let mut counter = with_count.then(Counter::new);
    let set = cases(with_4k);
    println!(
        "backend: {}; {repeat} renders per frame; Vello's capacity {VELLO_CAPACITY} lines and \
         per-tile segments",
        renderer.record(&set[0].graph()).vector
    );

    for case in &set {
        // The graph once per render, as a frame of a film would be: shaping, the glyph union
        // (ADR 0063) and the keys; its median time is reported beside the render's.
        let solution = atelier_solver::solve(&case.doc).unwrap();
        let scene = atelier_eval::evaluate(&case.doc, &solution, case.frame).unwrap();
        let mut compiles = Vec::with_capacity(repeat);
        let mut graph = None;
        for _ in 0..repeat.max(3) {
            let t = Instant::now();
            graph = Some(compile(&scene, &case.assets).unwrap());
            compiles.push(t.elapsed().as_secs_f64() * 1e3);
        }
        compiles.sort_by(f64::total_cmp);
        let compile_median = compiles[compiles.len() / 2];
        let graph = graph.unwrap();
        let mut times = Vec::with_capacity(repeat);
        let mut hashes = Vec::new();
        let mut frame = None;
        for _ in 0..repeat.max(3) {
            let t = Instant::now();
            let f = renderer.render(&graph).unwrap();
            times.push(t.elapsed().as_secs_f64() * 1e3);
            if hashes.len() < 3 {
                hashes.push(f.hash().to_string());
            }
            frame = Some(f);
        }
        times.sort_by(f64::total_cmp);
        let median = times[times.len() / 2];
        let frame = frame.unwrap();
        let exact = reference(&graph);
        let e = edge_error(&frame, &exact);
        let line = edge_line(&case.name, &e);
        let same = hashes.iter().all(|h| h == &hashes[0]);
        let counts = counter.as_mut().map_or_else(
            || "n/a".to_owned(),
            |c| match c.count(&graph, cpu) {
                Some(n) => format!(
                    "lines {} seg_counts {} segments {} failed {:#x}",
                    n.lines, n.seg_counts, n.segments, n.failed
                ),
                None => "n/a (build with --features vello/debug_layers)".to_owned(),
            },
        );
        println!(
            "{} {}: {}x{}, edge linear mean {:.5} max {:.5} (flat {:.5}), sRGB mean {:.2} max \
             {:.2}; compile {compile_median:.2} ms, render {median:.2} ms/frame; three renders \
             {}; {counts}",
            if line.passed { "pass" } else { "FAIL" },
            case.name,
            graph.width,
            graph.height,
            e.linear_mean,
            e.linear_max,
            e.flat_linear_max,
            e.mean,
            e.max,
            if same { "bit-identical" } else { "DIFFER" },
        );
    }

    // Hairline flicker: text-frame.json's line slides 1 px over 4 s (ADR 0057).
    let (doc, assets) = text(TEXT, 1);
    let solution = atelier_solver::solve(&doc).unwrap();
    let mut light = RowLight::new();
    let t = Instant::now();
    for n in 0..=120 {
        let scene = atelier_eval::evaluate(&doc, &solution, n).unwrap();
        let graph = compile(&scene, &assets).unwrap();
        light.push(&renderer.render(&graph).unwrap());
    }
    let per_frame = t.elapsed().as_secs_f64() * 1e3 / 121.0;
    let line = flicker_line("text-frame 0..=120", &light.worst());
    println!(
        "{} flicker: {} ({per_frame:.2} ms/frame with the row sums)",
        if line.passed { "pass" } else { "FAIL" },
        line.measured
    );
}
