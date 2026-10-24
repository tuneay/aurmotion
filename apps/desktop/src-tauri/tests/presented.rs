//! The viewer's bit-equality contract (ADR 0068, A2.6 §6a): every frame of `first-frame.json`,
//! `text-frame.json` and `polygon-frame.json` is rendered by `atelier_engine::render_frame`,
//! put in the texture the canvas loads, read back and hashed: the hash is `Frame::hash`. Then
//! the presenter draws it one to one into a drawable-format target: every pixel is its texel's
//! nearest 8-bit code, and nothing else. Needs a GPU; CI renders on software Vulkan (ADR 0033).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use std::fmt::Write as _;

use atelier_desktop::layout::{PxRect, Scale};
use atelier_desktop::present::{Batch, Presenter, Quad, offscreen, read_rgba8, to_8bit};
use atelier_desktop::time::float;
use atelier_doc::{Document, parse_document};
use atelier_engine::{film_frames, render_frame};
use atelier_render::{Assets, Renderer};

const FIRST: &[u8] =
    include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");
const POLYGON: &[u8] = include_bytes!("../../../../crates/atelier-engine/tests/frames/polygon.svg");
const TEXT: &[u8] =
    include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");
const SPARKLE_HASH: &str = "22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec";
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);

fn mark(svg: &[u8]) -> (Document, Assets) {
    let mut assets = Assets::new();
    let hash = assets.insert(svg.to_vec());
    let json = String::from_utf8(FIRST.to_vec())
        .unwrap()
        .replace(SPARKLE_HASH, &hash);
    (parse_document(json.as_bytes()).unwrap(), assets)
}

fn text() -> (Document, Assets) {
    let mut assets = Assets::new();
    let font = std::fs::read(FONT)
        .unwrap_or_else(|e| panic!("{FONT}: {e}; copy the fonts in first (ADR 0020)"));
    assets.insert(font);
    (parse_document(TEXT).unwrap(), assets)
}

/// The documents and what each is called in the report.
fn documents() -> Vec<(&'static str, Document, Assets)> {
    let (first, sparkle) = mark(SPARKLE);
    let (polygon, star) = mark(POLYGON);
    let (text, fraunces) = text();
    vec![
        ("first-frame", first, sparkle),
        ("text-frame", text, fraunces),
        ("polygon-frame", polygon, star),
    ]
}

#[test]
fn every_frame_the_canvas_loads_and_shows_is_the_engines() {
    let mut renderer = Renderer::new().unwrap();
    let (device, queue) = (renderer.gpu().device.clone(), renderer.gpu().queue.clone());
    let presenter = Presenter::new(&device, wgpu::TextureFormat::Bgra8Unorm);
    let mut report = String::new();
    for (name, doc, assets) in documents() {
        let frames = film_frames(&doc).unwrap();
        let mut target = None;
        let mut upload_ms = 0.0;
        let mut draw_ms = 0.0;
        for n in frames.clone() {
            let made = render_frame(&doc, n, &assets, &mut renderer).unwrap();
            let frame = &made.frame;
            // The texture the canvas loads holds the codes: read back, they hash to the frame.
            let t = std::time::Instant::now();
            let texture = frame.texture(renderer.gpu()).unwrap();
            let back = renderer.gpu().read_rgba16(&texture).unwrap();
            upload_ms += t.elapsed().as_secs_f64() * 1e3;
            assert_eq!(
                back,
                frame.rgba16(),
                "{name} {n}: the texture is not the frame"
            );
            let rgb: Vec<u16> = back
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2]])
                .collect();
            assert_eq!(rgb, frame.rgb16(), "{name} {n}");
            // Drawn one to one into the drawable's format, every pixel is its texel's nearest
            // 8-bit code: the display's quantization of the frame, nothing else.
            let (w, h) = (frame.width, frame.height);
            let out = target
                .get_or_insert_with(|| offscreen(&device, wgpu::TextureFormat::Bgra8Unorm, w, h));
            let view = out.create_view(&wgpu::TextureViewDescriptor::default());
            let quad = Quad::frame(
                PxRect {
                    x: 0,
                    y: 0,
                    w: i64::from(w),
                    h: i64::from(h),
                },
                Scale::Up(1),
                w,
                h,
                0.0,
            );
            let t = std::time::Instant::now();
            presenter.draw(
                &device,
                &queue,
                &view,
                (w, h),
                wgpu::Color::TRANSPARENT,
                &[Batch {
                    clip: None,
                    frame: Some(&texture),
                    overlay: None,
                    quads: vec![quad],
                }],
            );
            let shown = read_rgba8(&device, &queue, out).unwrap();
            draw_ms += t.elapsed().as_secs_f64() * 1e3;
            let expected: Vec<u8> = rgb
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [to_8bit(p[2]), to_8bit(p[1]), to_8bit(p[0]), 255])
                .collect();
            if shown != expected {
                let first_bad = shown
                    .iter()
                    .zip(&expected)
                    .position(|(a, b)| a != b)
                    .unwrap();
                panic!(
                    "{name} {n}: pixel {} differs: shown {:?}, expected {:?}",
                    first_bad / 4,
                    &shown[first_bad / 4 * 4..first_bad / 4 * 4 + 4],
                    &expected[first_bad / 4 * 4..first_bad / 4 * 4 + 4]
                );
            }
        }
        let count = frames.end - frames.start;
        // The times include the readbacks' CPU loops in this test's unoptimized build; the
        // viewer's own present cost is measured in the app (docs/a2.6-goruntuleyici-raporu.md).
        let _ = writeln!(
            report,
            "{name}: {count} frames, every texture hashes to its frame and every pixel is its \
             texel's nearest 8-bit code; upload and readback {:.2} ms/frame, draw and readback \
             {:.2} ms/frame (test build)",
            upload_ms / float(count),
            draw_ms / float(count)
        );
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("presented.txt"), &report).unwrap();
}
