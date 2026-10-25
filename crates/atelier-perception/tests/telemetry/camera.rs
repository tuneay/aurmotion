//! The film's camera in telemetry (ADR 0096): positions are the eye's, on the frame; a camera
//! move is one motion of the frame, measured on the camera's own curve in every element and
//! counted once; no motion, speed or jump is read across a cut.

use atelier_perception::telemetry::{Property, Source};

use crate::common::{camera_film, film, mark, measured, none, of, travel};

/// A camera keyframe member on `property` at `ms` after the film's start; with `from`,
/// reached on that curve.
fn key(id: &str, property: &str, ms: i64, value: &str, from: Option<(&str, &str)>) -> String {
    let from = from.map_or(String::new(), |(f, curve)| {
        format!(r#", "from": "{f}", "curve": "{curve}""#)
    });
    format!(
        r#""{id}": {{ "property": "{property}", "at": {{ "anchor": "film.start", "offset": {{ "ms": {ms} }} }}, "value": {value}{from} }}"#
    )
}

fn camera(keys: &[String]) -> String {
    format!(r#"{{ "keyframes": {{ {} }} }}"#, keys.join(", "))
}

/// Four still marks, 2 s, across the frame.
fn marks(keyframes: &dyn Fn(&str) -> String) -> String {
    ["m1", "m2", "m3", "m4"]
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let x = 600 + 240 * i64::try_from(i).unwrap();
            mark(id, "film", 2000, (x, 540, 120), &keyframes(id))
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// A pan moves every still element on the frame, on the camera's curve: one motion each, the
/// camera's, which the eye reads as the frame moving. Four elements starting together are not
/// four independent starts (HRK-01), and the camera's curve is not their easing (HRK-06).
#[test]
fn a_pan_is_one_motion_of_the_frame() {
    let pan = camera(&[
        key("a", "x", 0, r#"{"px": 960}"#, None),
        key("b", "x", 500, r#"{"px": 1160}"#, Some(("a", "ease.glide"))),
    ]);
    let (tel, analysis, critiques) = measured(&camera_film(&marks(&|_| String::new()), &pan));
    for id in ["m1", "m2", "m3", "m4"] {
        let element = tel.element(id).unwrap();
        // On the frame: 200 px left by frame 15.
        let travel = element.at(15).unwrap().x - element.at(0).unwrap().x;
        assert_eq!(travel, -200.0, "{id}");
        let moves: Vec<_> = analysis.of(id).collect();
        assert_eq!(moves.len(), 1, "{moves:?}");
        let motion = moves[0];
        assert!(
            motion.camera && motion.property == Property::X,
            "{motion:?}"
        );
        assert_eq!(motion.frames, (0, 15));
        let window = &element.windows[motion.window.unwrap()];
        assert!(matches!(window.source, Source::Camera { .. }));
        assert_eq!(
            motion.class, window.class,
            "the camera's own curve, replayed"
        );
    }
    none(&critiques, "HRK-01");
    none(&critiques, "HRK-06");
    // The eye sees the frame's speed: `ease.glide`'s first frame of a 200 px pan strobes.
    assert_eq!(of(&critiques, "HRK-16").len(), 4);
    // The same four marks moving themselves together are four starts.
    let own = film(&marks(&|id| {
        travel(id, "x", (0, 600), (500, 400), "ease.glide")
    }));
    let (_, _, c) = measured(&own);
    assert_eq!(of(&c, "HRK-01").len(), 1);
}

/// A cut frames the scene anew on one frame: the sample says so, and nothing reads a motion,
/// a strobing speed or a jump across it. A pan into the cut ends on the frame before it.
#[test]
fn a_cut_is_not_a_motion() {
    let cut = camera(&[
        key("hold", "x", 0, r#"{"px": 960}"#, None),
        key(
            "into",
            "x",
            500,
            r#"{"px": 1060}"#,
            Some(("hold", "ease.even")),
        ),
        key("cut", "x", 500, r#"{"px": 1600}"#, None),
    ]);
    let (t, a, c) = measured(&camera_film(
        &mark("m", "film", 2000, (960, 540, 120), ""),
        &cut,
    ));
    assert_eq!(t.cuts, [15]);
    let e = t.element("m").unwrap();
    assert!(e.at(15).unwrap().cut && !e.at(14).unwrap().cut);
    // 540 px in one frame: the cut, not a motion.
    let jump = e.at(14).unwrap().x - e.at(15).unwrap().x;
    assert!(jump > 400.0, "{jump}");
    let moves: Vec<_> = a.of("m").collect();
    assert_eq!(moves.len(), 1, "{moves:?}");
    assert_eq!(moves[0].frames, (0, 14));
    assert!(moves[0].camera);
    none(&c, "HRK-16");
    none(&c, "HRK-14");
}

/// The safe area is the frame's: a still mark the camera brings past it is outside it.
#[test]
fn the_safe_area_is_read_on_the_frame() {
    let node = mark("m", "film", 2000, (1500, 540, 120), "");
    let (_, _, c) = measured(&film(&node));
    none(&c, "GRS-12");
    let zoom = camera(&[key("z", "zoom", 0, r#"{"milli": 1800}"#, None)]);
    let (t, _, c) = measured(&camera_film(&node, &zoom));
    // 960 + 1.8 · 540: the mark's center is at 1932, past the frame's right edge.
    assert_eq!(
        t.element("m").unwrap().at(0).unwrap().x,
        960.0 + 1.8 * 540.0
    );
    assert_eq!(of(&c, "GRS-12").len(), 1);
}
