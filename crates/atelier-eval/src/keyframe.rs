//! Hand-pinned keyframes (`spec/02` §6): a keyframed property is the keyframes' for the
//! node's whole span.

use atelier_doc::{Document, Id, KeyframeValue, Layer};
use atelier_solver::{Curve, ms};

use crate::clock::Clock;
use crate::{EvalCode, EvalError};

/// The value of `property` at the clock's instant if it has keyframes; `None` if it has none.
pub(crate) fn value(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    property: &str,
) -> Result<Option<f64>, EvalError> {
    let (solution, frame) = (clock.solution, clock.now());
    let mut keys = Vec::new();
    for (k, key) in &layer.keyframes {
        if key.property.as_str() != property {
            continue;
        }
        let path = format!("nodes/{id}/keyframes/{k}");
        let ticks = solution
            .keyframe(id.as_str(), k.as_str())
            .ok_or_else(|| EvalError::inconsistent(&path, "the keyframe is not solved"))?;
        let at = clock
            .keyframe_frame(id.as_str(), k.as_str())
            .ok_or_else(|| EvalError::inconsistent(&path, "the keyframe is not solved"))?;
        let v = number(&key.value).ok_or_else(|| {
            EvalError::new(
                EvalCode::UnsupportedChannel,
                &path,
                "a color keyframe has no evaluation meaning yet",
            )
        })?;
        keys.push((ticks, k, at, v, key));
    }
    // Exact instants differ (`keyframe_collision`); the id only makes the order total.
    keys.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let Some(first) = keys.first() else {
        return Ok(None);
    };
    // The last key at or before the frame: at a shared frame, the later key wins.
    let Some(i) = keys.iter().rposition(|k| k.2 <= frame) else {
        return Ok(Some(first.3));
    };
    let (t0, k0, f0, v0, _) = keys[i];
    let Some(&(t1, k1, f1, v1, next)) = keys.get(i + 1) else {
        return Ok(Some(v0));
    };
    if next.from.as_ref() != Some(k0) {
        return Ok(Some(v0));
    }
    let path = format!("nodes/{id}/keyframes/{k1}");
    let duration = ms(t1 - t0, solution.ticks_per_ms())
        .ok_or_else(|| EvalError::inconsistent(&path, "the duration leaves the range"))?;
    let curve = next
        .curve
        .as_ref()
        .and_then(|c| doc.tokens.get(c))
        .and_then(|token| Curve::of(token, duration))
        .ok_or_else(|| EvalError::inconsistent(&path, "the curve is not a motion token"))?;
    Ok(Some(v0 + (v1 - v0) * curve.at(f0, f1, frame, clock.fps())))
}

#[expect(
    clippy::cast_precision_loss,
    reason = "keyframe values are I-JSON integers, far below 2^53"
)]
fn number(value: &KeyframeValue) -> Option<f64> {
    match *value {
        KeyframeValue::Px(n) | KeyframeValue::Milli(n) | KeyframeValue::Mdeg(n) => Some(n as f64),
        KeyframeValue::Token(_) => None,
    }
}
