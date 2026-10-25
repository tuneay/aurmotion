//! The measured motion spec, its text, and the diff between a plan and it.

use atelier_doc::{Description, Id, Rational, Source};
use atelier_perception::agent::{
    Bound, CurveClass, Edge, EventEdge, MotionEvent, MotionSpec, Relation, SpecKind, Unit, diff,
};
use atelier_perception::spec::{measure, text};

use crate::common::{film, mark, measured, motion, solid, text as text_layer, travel};

fn scene(id: &str, children: &str) -> String {
    format!(
        r#""{id}": {{
      "kind": "scene", "parent": "film", "order": "a", "intent": "Kart gelir",
      "product_truth": "Test", "timing": {{ "mode": "hug" }}, "arrange": "parallel"
    }},{children}"#
    )
}

fn shot() -> atelier_doc::Document {
    let card = mark(
        "card",
        "s1",
        2000,
        (400, 540, 200),
        &travel("card", "x", (0, 400), (600, 1000), "ease.glide"),
    );
    let fade = solid(
        "veil",
        "s1",
        "v",
        2000,
        "color.mist",
        &motion("enter", "enter", "spring.smooth", None, ""),
    );
    film(&scene("s1", &[card, fade].join(",")))
}

fn ms(num: i64) -> Rational {
    Rational { num, den: 1 }
}

fn event(
    element: &str,
    property: &str,
    (start, end): (i64, i64),
    (from, to): (i64, i64),
    unit: Unit,
    curve: CurveClass,
) -> MotionEvent {
    MotionEvent {
        element: Id::new(element).unwrap(),
        property: Id::new(property).unwrap(),
        start_ms: ms(start),
        end_ms: ms(end),
        from,
        to,
        unit,
        curve,
        peak_ms: None,
        cause: Some(Description::new("Kart başlığın cümlesini taşır").unwrap()),
    }
}

const GLIDE: CurveClass = CurveClass::Bezier {
    x1_milli: 0,
    y1_milli: 250,
    x2_milli: 0,
    y2_milli: 950,
};

fn plan(card_start: i64) -> MotionSpec {
    MotionSpec {
        kind: SpecKind::Plan,
        shot: Id::new("s1").unwrap(),
        by: Source::new("director@1").unwrap(),
        events: vec![event(
            "card",
            "x",
            (card_start, card_start + 600),
            (400, 1000),
            Unit::Px,
            GLIDE,
        )],
        relations: vec![Relation {
            a: EventEdge {
                element: Id::new("card").unwrap(),
                property: Some(Id::new("x").unwrap()),
                edge: Edge::End,
            },
            b: EventEdge {
                element: Id::new("veil").unwrap(),
                property: Some(Id::new("opacity").unwrap()),
                edge: Edge::Start,
            },
            bound: Bound::AtMost,
            offset_ms: ms(700),
        }],
        critiques: Vec::new(),
    }
}

#[test]
fn the_measurement_fills_the_plans_schema() {
    let (t, a, c) = measured(&shot());
    let spec = measure(&t, &a, &c, "s1").unwrap();
    assert_eq!(spec.kind, SpecKind::Measurement);
    assert_eq!(spec.by.as_str(), "atelier-perception@0");
    let card = spec
        .events
        .iter()
        .find(|e| e.element.as_str() == "card" && e.property.as_str() == "x")
        .unwrap();
    assert_eq!((card.start_ms, card.end_ms), (ms(0), ms(600)));
    assert_eq!(
        (card.from, card.to, card.unit, card.curve),
        (400, 1000, Unit::Px, GLIDE)
    );
    assert!(card.cause.is_none());
    let veil = spec
        .events
        .iter()
        .find(|e| e.element.as_str() == "veil" && e.property.as_str() == "opacity")
        .unwrap();
    assert_eq!((veil.start_ms, veil.end_ms), (ms(0), ms(500)));
    assert_eq!(
        (veil.from, veil.curve),
        (
            0,
            CurveClass::Spring {
                duration_ms: 500,
                bounce_milli: 0
            }
        )
    );
    assert!(
        spec.events
            .iter()
            .any(|e| e.element.as_str() == "card" && e.property.as_str() == "visible")
    );
    // Both start on frame 0: one group, no relation between groups.
    assert_eq!(spec.relations, vec![]);
    // No such shot.
    assert!(measure(&t, &a, &c, "s9").is_none());
    // The text Claude reads.
    let words = text(&spec);
    assert!(
        words.starts_with("s1 measurement, by atelier-perception@0\n"),
        "{words}"
    );
    assert!(
        // An ease-out peaks on its first frames: the central difference at frame 1.
        words.contains("0.00–0.60 s: card x 400→1000 px, bezier (0.000, 0.250, 0.000, 0.950), peak speed at 0.03 s."),
        "{words}"
    );
    assert!(words.contains("0.00–0.50 s: veil opacity 0→"), "{words}");
    assert!(words.contains("spring T 500 ms b 0‰"), "{words}");
    assert!(
        words.contains("card and veil start together at 0.00 s."),
        "{words}"
    );
    // The glide leaves at 253 px in its first frame: the strobe rule says so in the same text.
    assert!(
        words.contains("⚠ warning 0.00–0.40 s HRK-16: card moves up to 253.0 px a frame"),
        "{words}"
    );
}

#[test]
fn the_diff_of_a_met_plan_is_empty_and_of_a_missed_one_a_critique() {
    let (t, a, c) = measured(&shot());
    let measured = measure(&t, &a, &c, "s1").unwrap();
    // The card ends at 600 ms, the veil starts at 0: 600 ≤ 700.
    assert_eq!(diff(&plan(0), &measured), vec![]);
    // The plan wanted the card 120 ms later.
    let missed = diff(&plan(120), &measured);
    assert_eq!(missed.len(), 1);
    assert_eq!(missed[0].rule, "spec_diff");
    assert!(
        missed[0]
            .suggestion
            .text
            .as_str()
            .contains("card.x runs 0–600 ms; the plan wants 120–720 ms")
    );
    // The plan's text reads the same way as the measurement's.
    let words = text(&plan(120));
    assert!(
        words.contains("0.12–0.72 s: card x 400→1000 px, bezier"),
        "{words}"
    );
    assert!(
        words.contains("; because Kart başlığın cümlesini taşır."),
        "{words}"
    );
    assert!(
        words.contains("card's x ends at most 700 ms after veil's opacity starts."),
        "{words}"
    );
}

#[test]
fn a_planned_motion_on_an_element_the_engine_cannot_evaluate_is_called_unmeasured() {
    let reveal = motion(
        "enter",
        "enter",
        "spring.smooth",
        None,
        r#""style": { "enum": "reveal" }"#,
    );
    let title = text_layer("title", 2000, "Zaman", (960, 540), "color.ink", &reveal)
        .replace(r#""parent": "film""#, r#""parent": "s1""#);
    let doc = film(&scene("s1", &title));
    let (t, a, c) = measured(&doc);
    let measured = measure(&t, &a, &c, "s1").unwrap();
    let mut wanted = plan(0);
    wanted.events = vec![event(
        "title",
        "opacity",
        (0, 500),
        (0, 1000),
        Unit::Permille,
        CurveClass::Spring {
            duration_ms: 500,
            bounce_milli: 0,
        },
    )];
    wanted.relations.clear();
    let found = diff(&wanted, &measured);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].measured.what.as_str(), "unmeasured");
    assert!(
        found[0]
            .suggestion
            .text
            .as_str()
            .contains("cannot be measured yet"),
        "{:?}",
        found[0]
    );
    assert!(
        found[0]
            .suggestion
            .text
            .as_str()
            .contains("unsupported_channel")
    );
}

#[test]
fn staggered_starts_are_related_and_read_in_order() {
    // Two marks in a sequence scene: the second starts when the first ends, 400 ms later.
    let first = mark("a", "s1", 400, (400, 540, 120), "");
    let second = mark("b", "s1", 400, (800, 540, 120), "");
    let scene = r#""s1": {
      "kind": "scene", "parent": "film", "order": "a", "intent": "Sırayla",
      "product_truth": "Test", "timing": { "mode": "hug" }, "arrange": "sequence"
    }"#;
    let doc = film(&[scene.to_owned(), first, second].join(","));
    let (t, a, c) = measured(&doc);
    let spec = measure(&t, &a, &c, "s1").unwrap();
    assert_eq!(spec.relations.len(), 1);
    assert_eq!(
        (
            spec.relations[0].a.element.as_str(),
            spec.relations[0].b.element.as_str()
        ),
        ("b", "a")
    );
    assert_eq!(spec.relations[0].offset_ms, ms(400));
    assert!(
        text(&spec).contains("b starts 400 ms after a starts."),
        "{}",
        text(&spec)
    );
}
