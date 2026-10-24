//! The first code-backed primitive end to end (P5): `burst-frame.json` uses `burst@1`, whose
//! TypeScript logic draws the rays. Contract, accept pipeline, evaluator, render, PNG; the
//! same bits on every run.

use atelier_doc::{Document, PrimitiveContracts, parse_document};
use atelier_engine::render_frame;
use atelier_eval::{Content, Scene, Seg, evaluate};
use atelier_render::{Assets, Frame, Renderer, decode};

const DOC: &[u8] = include_bytes!("burst-frame.json");

/// The layer runs over frames [0, 45): enter [0, 18), hold, exit [33, 45).
pub(crate) const MID_ENTER: i64 = 9;
pub(crate) const HOLD: i64 = 25;
pub(crate) const MID_EXIT: i64 = 39;

pub(crate) fn document() -> Document {
    parse_document(DOC).unwrap()
}

fn scene(doc: &Document, frame: i64) -> Scene {
    evaluate(doc, &atelier_solver::solve(doc).unwrap(), frame).unwrap()
}

/// The rays of the only layer: each a rectangle's four corners.
fn rays(scene: &Scene) -> Vec<[[f64; 2]; 4]> {
    let Content::Vector { paths, .. } = &scene.layers[0].content else {
        panic!("burst@1 draws vector content");
    };
    paths
        .iter()
        .map(|p| {
            let corner = |i: usize| match p.segs[i] {
                Seg::Move(q) | Seg::Line(q) => q,
                _ => panic!("a rectangle"),
            };
            [corner(0), corner(1), corner(2), corner(3)]
        })
        .collect()
}

fn length(ray: &[[f64; 2]; 4]) -> f64 {
    (ray[1][0] - ray[0][0]).hypot(ray[1][1] - ray[0][1])
}

fn render(frame: i64) -> (Frame, String) {
    let mut renderer = Renderer::new().unwrap();
    let out = render_frame(&document(), frame, &Assets::new(), &mut renderer).unwrap();
    (out.frame, out.record.to_json().unwrap())
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}

/// The document passes the accept pipeline: the contract check sees `burst@1` like any other
/// primitive.
#[test]
fn the_document_is_accepted() {
    let doc = document();
    assert_eq!(atelier_doc::validate(&doc), vec![]);
    assert_eq!(atelier_motion::Contracts.check(&doc), vec![]);
    atelier_solver::solve(&doc).unwrap();
}

/// The logic reads the motions: rays grow on enter, hold, then the layer fades on exit.
#[test]
fn the_rays_follow_the_motions() {
    let doc = document();
    let (enter, hold, exit) = (
        scene(&doc, MID_ENTER),
        scene(&doc, HOLD),
        scene(&doc, MID_EXIT),
    );
    assert_eq!(rays(&hold).len(), 12);
    for (a, b) in rays(&enter).iter().zip(rays(&hold).iter()) {
        assert!(length(a) < length(b), "{} vs {}", length(a), length(b));
        assert!(length(b) <= 180.0 + 1e-9 && length(b) >= 180.0 * 0.7 - 1e-9);
    }
    assert_eq!(hold.layers[0].opacity, 1.0);
    assert!(exit.layers[0].opacity > 0.0 && exit.layers[0].opacity < 1.0);
    // The rays are the same on every frame of the hold: the seed, not the frame, places them.
    assert_eq!(rays(&scene(&doc, HOLD + 3)), rays(&hold));
}

/// Another seed, other rays; the same seed, the same rays.
#[test]
fn the_seed_places_the_rays() {
    let doc = document();
    let reseeded = parse_document(
        &String::from_utf8(DOC.to_vec())
            .unwrap()
            .replace(r#""seed": { "int": 7 }"#, r#""seed": { "int": 8 }"#)
            .into_bytes(),
    )
    .unwrap();
    assert_ne!(rays(&scene(&reseeded, HOLD)), rays(&scene(&doc, HOLD)));
    assert_eq!(rays(&scene(&document(), HOLD)), rays(&scene(&doc, HOLD)));
}

/// Three independent renders, each on a fresh device and a fresh sandbox, give the same bits:
/// the linear frame, the encoded frame, the PNG and the record.
#[test]
fn three_independent_renders_are_bit_identical() {
    for frame in [MID_ENTER, HOLD, MID_EXIT] {
        let runs: Vec<(Frame, Vec<u8>, String)> = (0..3)
            .map(|_| {
                let (f, record) = render(frame);
                let png = f.png().unwrap();
                (f, png, record)
            })
            .collect();
        let (first, png, record) = &runs[0];
        for (f, other_png, other_record) in &runs[1..] {
            assert_eq!(bits(&f.linear), bits(&first.linear), "frame {frame}");
            assert_eq!(bits(&f.encoded), bits(&first.encoded), "frame {frame}");
            assert_eq!(blake3::hash(other_png), blake3::hash(png), "frame {frame}");
            assert_eq!(other_record, record);
        }
        assert!(record.contains("QuickJS-ng"), "{record}");
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
        std::fs::write(dir.join(format!("burst-frame-{frame}.png")), png).unwrap();
    }
}

/// Inside the radius: the ground. Inside a ray: the ink, exactly; its edges antialiased.
#[test]
fn pixels_are_the_ground_and_the_ink() {
    let lin = |[r, g, b]: [u8; 3]| [decode(r), decode(g), decode(b), 1.0];
    let (paper, ink) = (lin([0xf2, 0xef, 0xe8]), lin([0x14, 0x13, 0x11]));
    let (still, _) = render(HOLD);
    let pixel = |x: usize, y: usize| {
        let i = (y * still.width as usize + x) * 4;
        [
            still.linear[i],
            still.linear[i + 1],
            still.linear[i + 2],
            still.linear[i + 3],
        ]
    };
    assert_eq!(pixel(640, 360), paper);
    for ray in rays(&scene(&document(), HOLD)) {
        let mid = |k: usize| (ray.iter().map(|c| c[k]).sum::<f64>() / 4.0).floor();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a ray's middle is on the canvas"
        )]
        let (x, y) = (mid(0) as usize, mid(1) as usize);
        assert_eq!(pixel(x, y), ink, "ray middle ({x}, {y})");
    }
    let partial = still
        .linear
        .chunks(4)
        .filter(|p| p[0] > ink[0] && p[0] < paper[0])
        .count();
    assert!(partial > 100, "{partial} antialiased pixels");
}
