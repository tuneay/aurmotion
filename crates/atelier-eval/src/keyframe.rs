//! Hand-pinned keyframes (`spec/02` §6): a keyframed property is the keyframes' for the
//! node's whole span. The film's camera reads its keyframes the same way (`spec/02` §1.1).

use atelier_doc::{Document, Id, KeyframeValue, Layer, TokenId};
use atelier_solver::{Curve, ms};

use crate::clock::Clock;
use crate::{EvalCode, EvalError};

/// One keyframe of a property, solved.
pub(crate) struct Key<'a> {
    /// Its exact instant.
    pub(crate) ticks: i128,
    /// Its frame on the clock's grid.
    pub(crate) frame: i64,
    /// Its value.
    pub(crate) value: f64,
    /// Its id.
    pub(crate) id: &'a Id,
    /// The keyframe it travels from, and on which curve.
    pub(crate) from: Option<(&'a Id, Option<&'a TokenId>)>,
    /// Its path, for errors.
    pub(crate) path: String,
}

/// The value of `property` at the clock's instant if it has keyframes; `None` if it has none.
pub(crate) fn value(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    property: &str,
) -> Result<Option<f64>, EvalError> {
    let solution = clock.solution;
    let mut keys = Vec::new();
    for (k, key) in &layer.keyframes {
        if key.property.as_str() != property {
            continue;
        }
        let path = format!("nodes/{id}/keyframes/{k}");
        let ticks = solution
            .keyframe(id.as_str(), k.as_str())
            .ok_or_else(|| EvalError::inconsistent(&path, "the keyframe is not solved"))?;
        let frame = clock
            .keyframe_frame(id.as_str(), k.as_str())
            .ok_or_else(|| EvalError::inconsistent(&path, "the keyframe is not solved"))?;
        let value = number(&key.value).ok_or_else(|| {
            EvalError::new(
                EvalCode::UnsupportedChannel,
                &path,
                "a color keyframe has no evaluation meaning yet",
            )
        })?;
        keys.push(Key {
            ticks,
            frame,
            value,
            id: k,
            from: key.from.as_ref().map(|f| (f, key.curve.as_ref())),
            path,
        });
    }
    // Exact instants differ (`keyframe_collision`); the id only makes the order total.
    keys.sort_by(|a, b| (a.ticks, a.id).cmp(&(b.ticks, b.id)));
    at(doc, clock, &keys, clock.now())
}

/// The value of ordered keyframes at `now` on the clock's grid: before the first, the first's;
/// on a segment reached `from` its predecessor, the curve between their frames; otherwise the
/// last one at or before `now`. `None` without keyframes.
pub(crate) fn at(
    doc: &Document,
    clock: &Clock<'_>,
    keys: &[Key<'_>],
    now: i64,
) -> Result<Option<f64>, EvalError> {
    let Some(first) = keys.first() else {
        return Ok(None);
    };
    // The last key at or before the frame: at a shared frame, the later key wins.
    let Some(i) = keys.iter().rposition(|k| k.frame <= now) else {
        return Ok(Some(first.value));
    };
    let k0 = &keys[i];
    let Some(k1) = keys.get(i + 1) else {
        return Ok(Some(k0.value));
    };
    let Some((_, curve)) = k1.from.filter(|(from, _)| *from == k0.id) else {
        return Ok(Some(k0.value));
    };
    let duration = ms(k1.ticks - k0.ticks, clock.solution.ticks_per_ms())
        .ok_or_else(|| EvalError::inconsistent(&k1.path, "the duration leaves the range"))?;
    let curve = curve
        .and_then(|c| doc.tokens.get(c))
        .and_then(|token| Curve::of(token, duration))
        .ok_or_else(|| EvalError::inconsistent(&k1.path, "the curve is not a motion token"))?;
    Ok(Some(
        k0.value + (k1.value - k0.value) * curve.at(k0.frame, k1.frame, now, clock.fps()),
    ))
}

#[expect(
    clippy::cast_precision_loss,
    reason = "keyframe values are I-JSON integers, far below 2^53"
)]
pub(crate) fn number(value: &KeyframeValue) -> Option<f64> {
    match *value {
        KeyframeValue::Px(n) | KeyframeValue::Milli(n) | KeyframeValue::Mdeg(n) => Some(n as f64),
        KeyframeValue::Token(_) => None,
    }
}
