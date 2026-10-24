//! What the primitive contract (`atelier-motion`, ADR 0028) adds to the graph: the reading
//! window of a `span` reading (R10) and the contract's own time rules (R11).
//!
//! An `each` reading has fixed windows; the contract check holds them (`reading_window`), not
//! the solver. A primitive without a published contract adds nothing here; the contract check
//! rejects it (`unknown_primitive`).

use atelier_doc::{Id, Issue, Layer, PropValue, TextRole};
use atelier_motion::{Bound, Contract, Point, READING_MS_PER_CHAR, Reading, RuleOp, contract};

use crate::graph::{Model, Rule, at_least, equal};

/// Adds the layer's R10 and R11 edges.
pub(crate) fn rules(model: &mut Model<'_>, id: &Id, layer: &Layer) -> Result<(), Issue> {
    let Some(c) = contract(layer.primitive.as_str()) else {
        return Ok(());
    };
    if layer.text_role == TextRole::Read
        && let Reading::Span(span) = &c.reading
        && let Some(PropValue::Text(text)) = layer.props.get(&span.text)
        && let (Some(from), Some(to)) = (first(&span.from, id, layer), first(&span.to, id, layer))
    {
        let n = count(atelier_doc::text::scalar_count(text.as_str()));
        let w = i128::from(READING_MS_PER_CHAR) * n * model.tpm;
        at_least(&mut model.raw, &from, &to, w, Rule::Reading(id.clone()));
    }
    for (name, rule) in &c.rules {
        let (Some(from), Some(to)) = (anchor(&rule.from, id, layer), anchor(&rule.to, id, layer))
        else {
            continue;
        };
        let Some(bound) = bound(model, id, layer, &rule.bound)? else {
            continue;
        };
        let source = Rule::Primitive {
            node: id.clone(),
            rule: name.as_str(),
        };
        match rule.op {
            RuleOp::AtLeast => at_least(&mut model.raw, &from, &to, bound, source),
            RuleOp::Equal => equal(&mut model.raw, &from, &to, bound, &source),
        }
    }
    Ok(())
}

/// The contract of the layer `id`, if it is a layer with a published one.
pub(crate) fn of<'m>(model: &Model<'m>, id: &Id) -> Option<(&'m Layer, &'static Contract)> {
    match model.doc.nodes.get(id) {
        Some(atelier_doc::Node::Layer(layer)) => Some((layer, contract(layer.primitive.as_str())?)),
        _ => None,
    }
}

/// The anchor a contract point names on this layer, if the layer has it.
pub(crate) fn anchor(point: &Point, id: &Id, layer: &Layer) -> Option<String> {
    point.on(id.as_str(), |slot| layer.motions.contains_key(slot))
}

fn first(points: &[Point], id: &Id, layer: &Layer) -> Option<String> {
    points.iter().find_map(|p| anchor(p, id, layer))
}

/// The multiplier of a bound's time parameter: 1, or the length of `times_len`. `None` if the
/// parameter is missing or of the wrong type, which the contract check reports.
pub(crate) fn multiplier(layer: &Layer, bound: &Bound) -> Option<i128> {
    match &bound.times_len {
        None => Some(1),
        Some(list) => match layer.props.get(list) {
            Some(PropValue::List(items)) => Some(count(items.len())),
            _ => None,
        },
    }
}

/// A rule's bound in ticks.
fn bound(model: &Model<'_>, id: &Id, layer: &Layer, bound: &Bound) -> Result<Option<i128>, Issue> {
    let (Some(PropValue::Time(time)), Some(k)) =
        (layer.props.get(&bound.param), multiplier(layer, bound))
    else {
        return Ok(None);
    };
    let t = model.ticks(time, &format!("nodes/{id}/props/{}", bound.param))?;
    Ok(Some(k * t))
}

/// A length as ticks arithmetic needs it; `usize` always fits.
pub(crate) fn count(n: usize) -> i128 {
    i128::from(u64::try_from(n).unwrap_or(u64::MAX))
}
