//! The coded errors: never a partial frame.

use atelier_doc::parse_document;
use atelier_eval::{EvalCode, evaluate};
use atelier_solver::solve;

use crate::common::{at, film, mark, motion, solid, text};

#[test]
fn a_frame_outside_the_film_is_coded() {
    let doc = film(&solid("s", "a", 1000, ""), "");
    assert_eq!(at(&doc, 30).unwrap_err().code, EvalCode::FrameRange);
    assert_eq!(at(&doc, -1).unwrap_err().code, EvalCode::FrameRange);
}

#[test]
fn a_primitive_without_a_meaning_yet_is_coded() {
    // iris@1's meaning comes with masks; word_swap@1 waits the same way for its swap
    // channels and the grain gradient (ADR 0036).
    let iris = r#""iris": {
      "kind": "layer", "parent": "film", "order": "i", "use": "iris@1",
      "text_role": "none", "timing": { "mode": "fixed", "duration": { "ms": 1000 } },
      "props": { "x": { "px": 10 }, "y": { "px": 10 }, "end_size": { "px": 10 } },
      "motions": {}, "keyframes": {}
    }"#;
    let doc = film(iris, "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::UnsupportedPrimitive, "nodes/iris/use")
    );
}

#[test]
fn a_font_asked_for_closes_the_render_gate() {
    let doc = film(&text("title", "type.asked", "", ""), "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::AssetNotProvided, "assets/font_asked")
    );
    // The first example names its display font but has not bound it yet.
    let doc = parse_document(include_bytes!(
        "../../../../spec/ornekler/01-tek-baslik.json"
    ))
    .unwrap();
    let err = evaluate(&doc, &solve(&doc).unwrap(), 10).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::AssetNotProvided, "assets/font_display")
    );
}

#[test]
fn a_text_motion_waits_for_its_channels() {
    // reveal fades, blurs and lifts the glyphs: blur and translate come in A3.3, and half a
    // reveal (opacity alone) would be another motion.
    let reveal = motion(
        "enter",
        "enter",
        "spring.smooth",
        None,
        r#""style": { "enum": "reveal" }"#,
    );
    let doc = film(&text("title", "type.title", &reveal, ""), "");
    let err = at(&doc, 5).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::UnsupportedChannel, "nodes/title/motions/enter")
    );
}

#[test]
fn an_asset_asked_for_closes_the_render_gate() {
    let doc = film(&mark("logo", "asked", 1000, "", ""), "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::AssetNotProvided, "assets/asked")
    );
}

#[test]
fn a_channel_without_a_meaning_yet_is_coded() {
    // mark@1's cover grows the mark (a scale channel): A3.3.
    let cover = motion(
        "cover",
        "standard",
        "ease.glide",
        Some(600),
        r#""to_size": { "px": 900 }"#,
    );
    let doc = film(&mark("logo", "shape", 1000, &cover, ""), "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::UnsupportedChannel, "nodes/logo/motions/cover")
    );
}
