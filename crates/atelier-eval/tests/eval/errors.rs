//! The coded errors: never a partial frame.

use atelier_doc::parse_document;
use atelier_eval::{EvalCode, evaluate};
use atelier_solver::solve;

use crate::common::{at, film, mark, motion, solid};

#[test]
fn a_frame_outside_the_film_is_coded() {
    let doc = film(&solid("s", "a", 1000, ""), "");
    assert_eq!(at(&doc, 30).unwrap_err().code, EvalCode::FrameRange);
    assert_eq!(at(&doc, -1).unwrap_err().code, EvalCode::FrameRange);
}

#[test]
fn a_text_layer_waits_for_a2_2() {
    let doc = parse_document(include_bytes!(
        "../../../../spec/ornekler/01-tek-baslik.json"
    ))
    .unwrap();
    let err = evaluate(&doc, &solve(&doc).unwrap(), 10).unwrap_err();
    assert_eq!(err.code, EvalCode::UnsupportedPrimitive);
    assert_eq!(err.path, "nodes/title/use");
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
