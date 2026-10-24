//! Hand-pinned keyframes take a property over for the node's whole span.

use crate::common::{at, film, mark};

fn x(doc: &atelier_doc::Document, frame: i64) -> f64 {
    at(doc, frame).unwrap().layers[0].transform.translate[0]
}

fn key(id: &str, anchor: &str, ms: i64, px: i64, from: Option<&str>) -> String {
    let from = from.map_or(String::new(), |f| {
        format!(r#", "from": "{f}", "curve": "ease.even""#)
    });
    format!(
        r#""{id}": {{ "property": "x", "at": {{ "anchor": "{anchor}", "offset": {{ "ms": {ms} }} }},
        "value": {{ "px": {px} }}{from} }}"#
    )
}

#[test]
fn keyframes_travel_hold_and_jump() {
    // k1 → k2 along a linear curve over frames [0, 30); k3 jumps at 1500 ms (frame 45).
    let keys = [
        key("k1", "logo.start", 0, 100, None),
        key("k2", "logo.start", 1000, 300, Some("k1")),
        key("k3", "logo.start", 1500, 500, None),
    ]
    .join(",");
    let doc = film(&mark("logo", "shape", 2000, "", &keys), "");
    assert_eq!(x(&doc, 0).to_bits(), 100.0f64.to_bits());
    assert_eq!(x(&doc, 15).to_bits(), 200.0f64.to_bits());
    assert_eq!(x(&doc, 30).to_bits(), 300.0f64.to_bits());
    assert_eq!(x(&doc, 44).to_bits(), 300.0f64.to_bits());
    assert_eq!(x(&doc, 45).to_bits(), 500.0f64.to_bits());
    // The static prop (320) never shows; y has no keyframes and keeps its prop.
    assert_eq!(
        at(&doc, 59).unwrap().layers[0].transform.translate,
        [500.0, 180.0]
    );
}

#[test]
fn a_single_keyframe_pins_the_property_for_the_whole_span() {
    let doc = film(
        &mark(
            "logo",
            "shape",
            1000,
            "",
            &key("k", "logo.start", 500, 40, None),
        ),
        "",
    );
    assert_eq!(x(&doc, 0).to_bits(), 40.0f64.to_bits());
    assert_eq!(x(&doc, 29).to_bits(), 40.0f64.to_bits());
}
