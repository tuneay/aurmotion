//! Motion progress and the opacity channel.

use atelier_solver::{Curve, spring};

use crate::common::{at, film, motion, solid};

fn opacity(doc: &atelier_doc::Document, frame: i64) -> f64 {
    at(doc, frame).unwrap().layers[0].opacity
}

#[test]
fn an_enter_fades_opacity_in_along_its_curve() {
    // Linear over 1000 ms: 30 frames.
    let doc = film(
        &solid(
            "s",
            "a",
            2000,
            &motion("enter", "enter", "ease.even", Some(1000), ""),
        ),
        "",
    );
    assert_eq!(opacity(&doc, 0).to_bits(), 0.0f64.to_bits());
    assert_eq!(opacity(&doc, 15).to_bits(), 0.5f64.to_bits());
    assert_eq!(opacity(&doc, 30).to_bits(), 1.0f64.to_bits());
    let state = at(&doc, 15).unwrap().layers[0].motions["enter"];
    assert_eq!(state.progress.to_bits(), 0.5f64.to_bits());
}

#[test]
fn a_bezier_enter_is_the_solvers_curve() {
    let doc = film(
        &solid(
            "s",
            "a",
            2000,
            &motion("enter", "enter", "ease.glide", Some(600), ""),
        ),
        "",
    );
    let token = &doc.tokens["ease.glide"];
    let curve = Curve::of(token, atelier_doc::Rational { num: 600, den: 1 }).unwrap();
    let fps = atelier_doc::Fps { num: 30, den: 1 };
    for frame in 0..20 {
        assert_eq!(
            opacity(&doc, frame).to_bits(),
            curve.at(0, 18, frame, fps).to_bits()
        );
    }
}

#[test]
fn an_exit_fades_opacity_out_by_the_end() {
    // A 1000 ms node with a 300 ms exit: frames [21, 30).
    let doc = film(
        &solid(
            "s",
            "a",
            1000,
            &motion("exit", "exit", "ease.even", Some(300), ""),
        ),
        "",
    );
    assert_eq!(opacity(&doc, 21).to_bits(), 1.0f64.to_bits());
    assert_eq!(opacity(&doc, 24).to_bits(), (1.0 - 3.0 / 9.0f64).to_bits());
}

#[test]
fn a_springs_tail_holds_when_the_next_motion_on_its_property_starts() {
    // 600 ms node: a 500 ms spring enter, a 300 ms exit from 300 ms (frame 9).
    let motions = [
        motion("enter", "enter", "spring.smooth", None, ""),
        motion("exit", "exit", "ease.even", Some(300), ""),
    ]
    .join(",");
    let doc = film(&solid("s", "a", 600, &motions), "");
    let held = spring(300.0, 500.0, 0.0);
    let before = spring(8.0 * 1000.0 / 30.0, 500.0, 0.0);
    let state = |frame| at(&doc, frame).unwrap().layers[0].motions["enter"].progress;
    assert_eq!(state(8).to_bits(), before.to_bits());
    assert_eq!(state(9).to_bits(), held.to_bits());
    assert_eq!(state(15).to_bits(), held.to_bits());
    assert_eq!(
        opacity(&doc, 12).to_bits(),
        (held * (1.0 - 3.0 / 9.0)).to_bits()
    );
}
