//! The coded errors: never a partial frame.

use atelier_doc::parse_document;
use atelier_eval::{EvalCode, evaluate};
use atelier_solver::solve;

use crate::common::{at, film, mark, solid, text};

#[test]
fn a_frame_outside_the_film_is_coded() {
    let doc = film(&solid("s", "a", 1000, ""), "");
    assert_eq!(at(&doc, 30).unwrap_err().code, EvalCode::FrameRange);
    assert_eq!(at(&doc, -1).unwrap_err().code, EvalCode::FrameRange);
}

#[test]
fn a_mark_drawn_from_an_image_waits_for_the_image_node() {
    // An image shape is the image node's (render-mimarisi §6), a later step.
    let doc = film(&mark("logo", "photo", 1000, "", ""), "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::UnsupportedPrimitive, "nodes/logo/use")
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
fn an_asset_asked_for_closes_the_render_gate() {
    let doc = film(&mark("logo", "asked", 1000, "", ""), "");
    let err = at(&doc, 0).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        (EvalCode::AssetNotProvided, "assets/asked")
    );
}
