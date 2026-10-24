//! Instants between frames, for motion blur (ADR 0070): the same curves on a finer grid.

use atelier_eval::{EvalCode, Offset, evaluate_at};
use atelier_solver::{Curve, solve};

use crate::common::{at, film, mark, motion, solid};

fn key(id: &str, ms: i64, px: i64, from: Option<&str>) -> String {
    let from = from.map_or(String::new(), |f| {
        format!(r#", "from": "{f}", "curve": "ease.even""#)
    });
    format!(
        r#""{id}": {{ "property": "x", "at": {{ "anchor": "logo.start", "offset": {{ "ms": {ms} }} }},
        "value": {{ "px": {px} }}{from} }}"#
    )
}

#[test]
fn the_frame_itself_is_the_frame_bit_for_bit() {
    let keys = [key("k1", 0, 100, None), key("k2", 1000, 300, Some("k1"))].join(",");
    // A keyframed mark beside a solid fading in on a spring.
    let nodes = [
        mark("logo", "shape", 2000, "", &keys),
        solid(
            "s",
            "b",
            2000,
            &motion("enter", "enter", "spring.smooth", None, ""),
        ),
    ]
    .join(",");
    let doc = film(&nodes, "");
    let solution = solve(&doc).unwrap();
    for frame in [0, 7, 15, 29, 40] {
        let still = at(&doc, frame).unwrap();
        for den in [1, 2, 64, 720 * 32] {
            let instant = evaluate_at(&doc, &solution, frame, Offset { num: 0, den }).unwrap();
            assert_eq!(instant, still, "frame {frame}, den {den}");
        }
    }
}

#[test]
fn between_frames_the_curve_goes_on() {
    // x runs 100 → 300 linearly over frames [0, 30): 20/3 px a frame.
    let keys = [key("k1", 0, 100, None), key("k2", 1000, 300, Some("k1"))].join(",");
    let doc = film(&mark("logo", "shape", 2000, "", &keys), "");
    let solution = solve(&doc).unwrap();
    let x = |frame, num, den| {
        evaluate_at(&doc, &solution, frame, Offset { num, den })
            .unwrap()
            .layers[0]
            .transform
            .translate[0]
    };
    // Half a frame past 15 is frame 15.5: 100 + 200 · 15.5 / 30.
    assert!((x(15, 1, 2) - (100.0 + 200.0 * 15.5 / 30.0)).abs() < 1e-12);
    assert!((x(15, -1, 4) - (100.0 + 200.0 * 14.75 / 30.0)).abs() < 1e-12);
    // A fade's opacity, and a spring's, at a quarter frame: the solver's curve there.
    let doc = film(
        &solid(
            "s",
            "a",
            2000,
            &motion("enter", "enter", "spring.smooth", None, ""),
        ),
        "",
    );
    let solution = solve(&doc).unwrap();
    let token = &doc.tokens["spring.smooth"];
    let curve = Curve::of(token, atelier_doc::Rational { num: 500, den: 1 }).unwrap();
    let instant = evaluate_at(&doc, &solution, 6, Offset { num: 1, den: 4 }).unwrap();
    let fps = atelier_doc::Fps { num: 120, den: 1 };
    assert_eq!(
        instant.layers[0].opacity.to_bits(),
        curve.at(0, 4 * 15, 25, fps).clamp(0.0, 1.0).to_bits()
    );
}

#[test]
fn a_layer_is_where_its_frame_is_and_offsets_stay_within_half_a_frame() {
    // The node spans frames [0, 30): at frame 29, half a frame on, it is still there; at 30,
    // half a frame back, it is not.
    let doc = film(&solid("s", "a", 1000, ""), "");
    let solution = solve(&doc).unwrap();
    let half = Offset { num: 1, den: 2 };
    let back = Offset { num: -1, den: 2 };
    assert_eq!(
        evaluate_at(&doc, &solution, 29, half).unwrap().layers.len(),
        1
    );
    assert_eq!(
        evaluate_at(&doc, &solution, 30, back).unwrap_err().code,
        EvalCode::FrameRange
    );
    for bad in [
        Offset { num: 3, den: 4 },
        Offset { num: 0, den: 0 },
        Offset { num: -2, den: 3 },
    ] {
        let err = evaluate_at(&doc, &solution, 10, bad).unwrap_err();
        assert_eq!(err.code, EvalCode::Inconsistent, "{bad:?}");
    }
}
