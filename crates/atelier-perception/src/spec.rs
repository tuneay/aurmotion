//! The motion spec as measured, and as text (`docs/cozumler.md` Y1.3, ADR 0081).
//!
//! [`measure`] fills the one schema the director plans with (`agent::MotionSpec`, ADR 0066)
//! from the analyzer: one event per measured motion of each element of the shot, in the
//! document's property names (`x`, `y`, `scale`, `opacity`) and units, its window, its values,
//! its curve class and its peak; one `visible` event per element, from its first seen frame to
//! the frame after its last; the offsets between consecutive elements' starts; and the
//! critiques of the shot. [`crate::agent::diff`] compares a plan with it.
//!
//! [`text`] writes any spec, plan, measurement or critique, as the lines Claude reads:
//! "0.40–0.95 s: card scale 920→1000‰, spring T 500 ms b 0‰, peak speed at 0.45 s."

use std::fmt::Write as _;

use atelier_doc::{Id, Rational, Source};

use crate::agent::{
    Bound, Critique, CurveClass, Edge, EventEdge, Level, MeasureUnit, MotionEvent, MotionSpec,
    Relation, SpecKind, Unit, cmp, id, sub,
};
use crate::analyze::Analysis;
use crate::telemetry::{Property, Telemetry};

/// Who measures, in the actor grammar (`spec/04` §1).
pub const BY: &str = "atelier-perception@0";

/// The property of the event that says when an element is seen.
pub const VISIBLE: &str = "visible";

/// The measured spec of `shot`: a scene's id, or `film` for every element. `None` if no such
/// shot is in the telemetry.
///
/// # Panics
///
/// Never: [`BY`] obeys the actor grammar, and a test reads it back.
#[must_use]
pub fn measure(
    t: &Telemetry,
    a: &Analysis,
    critiques: &[Critique],
    shot: &str,
) -> Option<MotionSpec> {
    let whole = shot == "film";
    let span = if whole {
        (t.ms(t.frames.0), t.ms(t.frames.1))
    } else {
        t.shots.iter().find(|s| s.id.as_str() == shot)?.span_ms
    };
    let members: Vec<&Id> = t
        .elements
        .iter()
        .filter(|e| whole || e.shot.as_ref().is_some_and(|s| s.as_str() == shot))
        .map(|e| &e.id)
        .collect();
    let mut events = Vec::new();
    for m in &a.motions {
        // The camera's motion is the film's, not an element's (ADR 0096).
        if !members.contains(&&m.element) || m.property == Property::Content || m.camera {
            continue;
        }
        let (unit, k) = match m.property {
            Property::X | Property::Y => (Unit::Px, 1.0),
            _ => (Unit::Permille, 1000.0),
        };
        events.push(MotionEvent {
            element: m.element.clone(),
            property: id(m.property.name()),
            start_ms: m.ms.0,
            end_ms: m.ms.1,
            from: round(m.from * k),
            to: round(m.to * k),
            unit,
            curve: m.class,
            peak_ms: Some(t.ms(m.peak)),
            cause: None,
        });
    }
    for (element, first, after) in &a.seen {
        if !members.contains(&element) {
            continue;
        }
        events.push(MotionEvent {
            element: element.clone(),
            property: id(VISIBLE),
            start_ms: t.ms(*first),
            end_ms: t.ms(*after),
            from: 0,
            to: 1000,
            unit: Unit::Permille,
            curve: CurveClass::Unclassified,
            peak_ms: None,
            cause: None,
        });
    }
    events.sort_by(|x, y| {
        cmp(&x.start_ms, &y.start_ms)
            .then_with(|| x.element.cmp(&y.element))
            .then_with(|| x.property.cmp(&y.property))
    });
    // Elements that start on the same instant are one group; each group's offset from the one
    // before, first element to first element.
    let groups = start_groups(&events);
    let relations = groups
        .windows(2)
        .map(|w| Relation {
            a: EventEdge {
                element: w[1].1[0].clone(),
                property: None,
                edge: Edge::Start,
            },
            b: EventEdge {
                element: w[0].1[0].clone(),
                property: None,
                edge: Edge::Start,
            },
            bound: Bound::Exactly,
            offset_ms: sub(w[1].0, w[0].0),
        })
        .collect();
    let critiques = critiques
        .iter()
        .filter(|c| {
            if c.elements.is_empty() {
                cmp(&c.start_ms, &span.1).is_lt() && cmp(&span.0, &c.end_ms).is_lt()
            } else {
                c.elements.iter().any(|e| members.contains(&e))
            }
        })
        .cloned()
        .collect();
    Some(MotionSpec {
        kind: SpecKind::Measurement,
        shot: id(shot),
        by: Source::new(BY).unwrap_or_else(|e| panic!("{BY}: {e}")),
        events,
        relations,
        critiques,
    })
}

/// Each element's first start over its events, the elements grouped by that instant, in time
/// order; within a group, in event order.
fn start_groups(events: &[MotionEvent]) -> Vec<(Rational, Vec<Id>)> {
    let mut firsts: Vec<(Rational, &Id)> = Vec::new();
    for e in events {
        match firsts.iter_mut().find(|(_, id)| **id == e.element) {
            Some(first) if cmp(&e.start_ms, &first.0).is_lt() => first.0 = e.start_ms,
            Some(_) => {}
            None => firsts.push((e.start_ms, &e.element)),
        }
    }
    firsts.sort_by(|x, y| cmp(&x.0, &y.0));
    let mut groups: Vec<(Rational, Vec<Id>)> = Vec::new();
    for (at, element) in firsts {
        match groups.last_mut() {
            Some((t, members)) if cmp(t, &at).is_eq() => members.push(element.clone()),
            _ => groups.push((at, vec![element.clone()])),
        }
    }
    groups
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "measured values far below 2^53"
)]
fn round(v: f64) -> i64 {
    v.round() as i64
}

/// The spec as Claude reads it: a line per event, a line per relation, a line per critique.
#[must_use]
pub fn text(spec: &MotionSpec) -> String {
    let mut out = String::new();
    let kind = match spec.kind {
        SpecKind::Plan => "plan",
        SpecKind::Measurement => "measurement",
        SpecKind::Critique => "critique",
    };
    let _ = writeln!(
        out,
        "{} {kind}, by {}",
        spec.shot.as_str(),
        spec.by.as_str()
    );
    for e in &spec.events {
        let _ = write!(
            out,
            "{}: {}",
            window(e.start_ms, e.end_ms),
            e.element.as_str()
        );
        if e.property.as_str() == VISIBLE {
            out.push_str(" visible");
        } else {
            let unit = match e.unit {
                Unit::Px => " px",
                Unit::Permille => "‰",
                Unit::Mdeg => " m°",
            };
            let _ = write!(
                out,
                " {} {}→{}{unit}, {}",
                e.property.as_str(),
                e.from,
                e.to,
                curve(e.curve)
            );
            if let Some(peak) = e.peak_ms {
                let _ = write!(out, ", peak speed at {} s", seconds(peak));
            }
        }
        if let Some(cause) = &e.cause {
            let _ = write!(out, "; because {}", cause.as_str());
        }
        out.push_str(".\n");
    }
    for (at, members) in start_groups(&spec.events) {
        if let [rest @ .., last] = members.as_slice()
            && !rest.is_empty()
        {
            let names: Vec<&str> = rest.iter().map(Id::as_str).collect();
            let _ = writeln!(
                out,
                "{} and {} start together at {} s.",
                names.join(", "),
                last.as_str(),
                seconds(at)
            );
        }
    }
    for r in &spec.relations {
        let _ = writeln!(out, "{}.", relation(r));
    }
    for c in &spec.critiques {
        let level = match c.level {
            Level::Info => "·",
            Level::Warning => "⚠ warning",
            Level::Error => "⚠ error",
        };
        let _ = write!(
            out,
            "{level} {} {}: {} [measured {} {}",
            window(c.start_ms, c.end_ms),
            c.rule,
            c.suggestion.text.as_str(),
            c.measured.what.as_str(),
            value(c.measured.value, c.measured.unit)
        );
        if let Some(e) = &c.expected {
            let _ = write!(out, "; expected {}", value(e.value, e.unit));
        }
        out.push_str("]\n");
    }
    out
}

/// `0.40–0.95 s`.
fn window(a: Rational, b: Rational) -> String {
    format!("{}–{} s", seconds(a), seconds(b))
}

/// Milliseconds as seconds with two decimals.
fn seconds(ms: Rational) -> String {
    #[expect(clippy::cast_precision_loss, reason = "film times are far below 2^53")]
    let s = ms.num as f64 / ms.den as f64 / 1000.0;
    format!("{s:.2}")
}

fn curve(c: CurveClass) -> String {
    let d = |v: i64| {
        #[expect(clippy::cast_precision_loss, reason = "thousandths of a small range")]
        let v = v as f64 / 1000.0;
        format!("{v:.3}")
    };
    match c {
        CurveClass::Spring {
            duration_ms,
            bounce_milli,
        } => format!("spring T {duration_ms} ms b {bounce_milli}‰"),
        CurveClass::Bezier {
            x1_milli,
            y1_milli,
            x2_milli,
            y2_milli,
        } => format!(
            "bezier ({}, {}, {}, {})",
            d(x1_milli),
            d(y1_milli),
            d(x2_milli),
            d(y2_milli)
        ),
        CurveClass::ExpIn { tau_ms } => format!("exp-in τ {tau_ms} ms"),
        CurveClass::Linear => "linear".to_owned(),
        CurveClass::Unclassified => "unclassified curve".to_owned(),
    }
}

fn edge(e: &EventEdge) -> String {
    let verb = match e.edge {
        Edge::Start => "starts",
        Edge::End => "ends",
        Edge::Peak => "peaks",
    };
    match &e.property {
        Some(p) => format!("{}'s {} {verb}", e.element.as_str(), p.as_str()),
        None => format!("{} {verb}", e.element.as_str()),
    }
}

fn relation(r: &Relation) -> String {
    let zero = Rational { num: 0, den: 1 };
    let bound = match r.bound {
        Bound::Exactly => "",
        Bound::AtLeast => "at least ",
        Bound::AtMost => "at most ",
    };
    let (when, ms) = if cmp(&r.offset_ms, &zero).is_lt() {
        ("before", sub(zero, r.offset_ms))
    } else {
        ("after", r.offset_ms)
    };
    let b = edge(&r.b);
    // "the card starts 120 ms after the title starts": the second verb is the edge's own.
    format!(
        "{} {bound}{} ms {when} {}",
        edge(&r.a),
        crate::agent::ms(ms),
        b
    )
}

fn value(v: Rational, unit: MeasureUnit) -> String {
    let n = crate::agent::ms(v);
    match unit {
        MeasureUnit::Ms => format!("{n} ms"),
        MeasureUnit::Px => format!("{n} px"),
        MeasureUnit::Permille => format!("{n}‰"),
        MeasureUnit::Mdeg => format!("{n} m°"),
        MeasureUnit::Count => n,
    }
}
