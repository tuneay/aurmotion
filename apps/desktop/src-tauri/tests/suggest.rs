//! Suggestion branches measured (ADR 0098), without a window: on the first-frame document and
//! on A4.2's film-1 (the brain's film from a brief, its font provided), a two-change suggestion
//! is made on its branch, worked out over the main state (each change alone and both), and
//! taken whole on the main branch; and a frame of each is rendered, the unit of a proof (every
//! frame of a state). Ignored by default:
//! `cargo test --release -p atelier-desktop --test suggest -- --ignored --nocapture`.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use std::time::Instant;

use atelier_desktop::brain::Cost;
use atelier_desktop::edit::Editor;
use atelier_desktop::suggest::{Origin, SuggestionBranch};
use atelier_doc::{Document, Op, Path, Set, Value, parse_document};
use atelier_engine::{film_frames, render_frame};
use atelier_render::{Assets, Renderer};

const FIRST: &[u8] =
    include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");
const FILM_1: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../services/api-brain/experiment/a4.2/runs/film-1/document.json"
);
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../fonts/fraunces/Fraunces[SOFT,WONK,opsz,wght].ttf"
);

fn set(path: &str, json: &str) -> Op {
    Op::Set(Set {
        path: Path::new(path).unwrap(),
        value: atelier_doc::parse(json.as_bytes()).unwrap(),
    })
}

fn pct(mut v: Vec<f64>, p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "an index into a short list"
    )]
    let i = ((v.len() - 1) as f64 * p).round() as usize;
    v[i]
}

/// The first-frame document, its sparkle and a two-change suggestion: the mark's place and size.
fn first() -> (Document, Assets, Vec<(String, Op)>) {
    let mut assets = Assets::new();
    assets.insert(SPARKLE.to_vec());
    let changes = vec![
        ("x".into(), set("nodes/mark/props/x", r#"{"px":660}"#)),
        ("size".into(), set("nodes/mark/props/size", r#"{"px":250}"#)),
    ];
    (parse_document(FIRST).unwrap(), assets, changes)
}

/// Film-1 with its font provided (the slot's hash written, as the desktop writes it) and a
/// two-change suggestion: A4.2's first edit (a card's words) and the iris's end size.
fn film_1() -> (Document, Assets, Vec<(String, Op)>) {
    let font = std::fs::read(FONT)
        .unwrap_or_else(|e| panic!("{FONT}: {e}; copy the fonts in first (ADR 0020)"));
    let hash = blake3::hash(&font).to_hex().to_string();
    let text = std::fs::read_to_string(FILM_1).unwrap().replacen(
        "\"kind\":\"font\",",
        &format!("\"kind\":\"font\",\"hash\":\"{hash}\","),
        1,
    );
    let mut assets = Assets::new();
    assets.insert(font);
    let changes = vec![
        (
            "kart".into(),
            set(
                "nodes/kart_duzelir/props/text",
                r#"{"text":"Tek kare düzelir."}"#,
            ),
        ),
        (
            "iris".into(),
            set("nodes/isaret/props/end_size", r#"{"px":240}"#),
        ),
    ];
    (parse_document(text.as_bytes()).unwrap(), assets, changes)
}

#[test]
#[ignore = "a measurement: cargo test --release -p atelier-desktop --test suggest -- --ignored --nocapture"]
fn measure() {
    let origin = Origin::Director {
        ask: "ölçüm".into(),
        reading: "ölçüm".into(),
        actor: "editor@1".into(),
        alternative: false,
        cost: Cost::default(),
    };
    let mut renderer = Renderer::new().unwrap();
    for (name, (doc, assets, changes)) in [("first-frame", first()), ("film-1", film_1())] {
        let main = Editor::open(&doc).unwrap();
        let canonical = main.snapshot().unwrap().canonical;
        let (mut made, mut worked, mut taken) = (Vec::new(), Vec::new(), Vec::new());
        for n in 0..40u64 {
            let t = Instant::now();
            let mut s =
                SuggestionBranch::new(&main, origin.clone(), "ölçüm", 0, changes.clone(), n)
                    .unwrap();
            made.push(t.elapsed().as_secs_f64() * 1e3);
            let t = Instant::now();
            s.work_out(&main);
            worked.push(t.elapsed().as_secs_f64() * 1e3);
            assert!(s.over.as_ref().unwrap().head.is_ok());
            let mut m = main.clone();
            let t = Instant::now();
            s.take(&mut m, &[0, 1]).unwrap();
            taken.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let frames = film_frames(&doc).unwrap();
        let count = frames.end - frames.start;
        let step = usize::try_from((count / 30).max(1)).unwrap();
        let mut render = Vec::new();
        for n in frames.clone().step_by(step).take(30) {
            let t = Instant::now();
            render_frame(&doc, n, &assets, &mut renderer).unwrap();
            render.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let per_frame = pct(render.clone(), 0.5);
        #[expect(clippy::cast_precision_loss, reason = "a frame count")]
        let state_s = per_frame * count as f64 / 1e3;
        println!(
            "{name}: {} bytes, {count} frames; suggestion of 2 changes: made p50 {:.2} p95 {:.2} ms, worked out (3 states) p50 {:.2} p95 {:.2} ms, taken p50 {:.2} p95 {:.2} ms; a frame p50 {per_frame:.1} p95 {:.1} ms, every frame of one state ~{state_s:.1} s, a tried 2-change suggestion (3 new states) ~{:.1} s",
            canonical.len(),
            pct(made.clone(), 0.5),
            pct(made, 0.95),
            pct(worked.clone(), 0.5),
            pct(worked, 0.95),
            pct(taken.clone(), 0.5),
            pct(taken, 0.95),
            pct(render, 0.95),
            state_s * 3.0,
        );
        // The request the brain gets carries the whole state.
        let _: Value = atelier_doc::parse(&canonical).unwrap();
    }
}
