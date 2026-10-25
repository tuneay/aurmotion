//! The coded errors: never a partial frame.

use atelier_doc::parse_document;
use atelier_eval::{EvalCode, Offset, evaluate, evaluate_layers};
use atelier_solver::solve;

use crate::common::{at, film, mark, motion, solid, text};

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

#[test]
fn layer_by_layer_an_error_stays_its_layers() {
    // Telemetry (A3.2) reads every layer it can: the image mark waits for the image node, the
    // solid resolves.
    let doc = film(
        &format!(
            "{},{}",
            solid("s", "a", 1000, ""),
            mark("logo", "photo", 1000, "", "")
        ),
        "",
    );
    let solution = solve(&doc).unwrap();
    let whole = evaluate(&doc, &solution, 0).unwrap_err();
    let each = evaluate_layers(&doc, &solution, 0, Offset::ZERO).unwrap();
    let of = |id: &str| {
        each.layers
            .iter()
            .find(|(i, _)| i.as_str() == id)
            .map(|(_, layer)| layer)
            .unwrap()
    };
    assert_eq!(each.layers.len(), 2);
    assert!(of("s").is_ok());
    assert_eq!(of("logo").as_ref().unwrap_err(), &whole);
    assert_eq!(each.clips, Vec::new());
    // A frame's own error stops the frame.
    assert_eq!(
        evaluate_layers(&doc, &solution, 30, Offset::ZERO)
            .unwrap_err()
            .code,
        EvalCode::FrameRange
    );
}

#[test]
fn layer_by_layer_is_the_scene_where_every_layer_evaluates() {
    let fade = motion("enter", "enter", "ease.glide", Some(400), "");
    let doc = film(
        &format!(
            "{},{}",
            solid("s", "a", 1000, &fade),
            mark("m", "shape", 1000, "", "")
        ),
        "",
    );
    let solution = solve(&doc).unwrap();
    for frame in [0, 5, 12, 29] {
        let scene = evaluate(&doc, &solution, frame).unwrap();
        let each = evaluate_layers(&doc, &solution, frame, Offset::ZERO).unwrap();
        let layers: Vec<_> = each.layers.into_iter().map(|(_, l)| l.unwrap()).collect();
        assert_eq!(layers, scene.layers, "frame {frame}");
        assert_eq!(each.clips, scene.clips, "frame {frame}");
        assert_eq!(
            (each.width_px, each.height_px, each.frame, each.background),
            (
                scene.width_px,
                scene.height_px,
                scene.frame,
                scene.background
            )
        );
    }
}
