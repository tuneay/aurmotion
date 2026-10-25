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

#[test]
fn layer_by_layer_an_error_stays_its_layers() {
    // Telemetry (A3.2) reads every layer it can: the iris has no meaning yet, the solid does.
    let iris = r#""iris": {
      "kind": "layer", "parent": "film", "order": "i", "use": "iris@1",
      "text_role": "none", "timing": { "mode": "fixed", "duration": { "ms": 1000 } },
      "props": { "x": { "px": 10 }, "y": { "px": 10 }, "end_size": { "px": 10 } },
      "motions": {}, "keyframes": {}
    }"#;
    let doc = film(&format!("{},{iris}", solid("s", "a", 1000, "")), "");
    let solution = solve(&doc).unwrap();
    let whole = evaluate(&doc, &solution, 0).unwrap_err();
    let each = evaluate_layers(&doc, &solution, 0, Offset::ZERO).unwrap();
    let ids: Vec<&str> = each.layers.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["s", "iris"]);
    assert!(each.layers[0].1.is_ok());
    assert_eq!(each.layers[1].1.as_ref().unwrap_err(), &whole);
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
