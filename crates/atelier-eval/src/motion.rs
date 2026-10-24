//! Motion progress and the opacity channel (`spec/02` §5, `spec/01` §6.4).

use std::collections::{BTreeMap, BTreeSet};

use atelier_doc::{Document, Id, Layer, PropValue, Role};
use atelier_motion::{Channel, Contract, Param};
use atelier_solver::{Curve, ms};

use crate::clock::Clock;
use crate::{EvalCode, EvalError, MotionState};

/// One motion with its frames and curve.
struct Timed<'a> {
    slot: &'a Id,
    role: Role,
    start: i64,
    end: i64,
    curve: Curve,
    animates: BTreeMap<&'a Id, Channel>,
}

/// One motion of a layer at a frame, as a code-backed primitive's logic reads it.
pub(crate) struct Progress<'a> {
    pub(crate) slot: &'a Id,
    pub(crate) state: MotionState,
    pub(crate) start: i64,
    pub(crate) end: i64,
}

/// The motions of a layer at `frame`, without channel meanings: a code-backed primitive gives
/// its channels their values itself (ADR 0046).
pub(crate) fn progress<'a>(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &'a Layer,
    contract: &'a Contract,
) -> Result<Vec<Progress<'a>>, EvalError> {
    let timed = timed(doc, clock, id, layer, contract)?;
    Ok(timed
        .iter()
        .map(|m| Progress {
            slot: m.slot,
            state: MotionState {
                role: m.role,
                progress: m.curve.at(
                    m.start,
                    m.end,
                    clock.now().min(hold(m, &timed)),
                    clock.fps(),
                ),
            },
            start: m.start,
            end: m.end,
        })
        .collect())
}

/// The motions of a layer at `frame` and the opacity they give it.
pub(crate) fn evaluate(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &Layer,
    contract: &Contract,
) -> Result<(BTreeMap<Id, MotionState>, f64), EvalError> {
    let timed = timed(doc, clock, id, layer, contract)?;
    let mut states = BTreeMap::new();
    let mut opacity = 1.0;
    for m in &timed {
        let progress = m.curve.at(
            m.start,
            m.end,
            clock.now().min(hold(m, &timed)),
            clock.fps(),
        );
        for (property, &channel) in &m.animates {
            let path = format!("nodes/{id}/motions/{}", m.slot);
            match (channel, m.role) {
                (Channel::Opacity, Role::Enter) => opacity *= progress,
                (Channel::Opacity, Role::Exit) => opacity *= 1.0 - progress,
                _ => {
                    return Err(EvalError::new(
                        EvalCode::UnsupportedChannel,
                        path,
                        format!(
                            "{property} ({channel:?}, {:?}) has no evaluation meaning yet",
                            m.role
                        ),
                    ));
                }
            }
        }
        states.insert(
            m.slot.clone(),
            MotionState {
                role: m.role,
                progress,
            },
        );
    }
    Ok((states, opacity.clamp(0.0, 1.0)))
}

/// Each motion with its frames, curve and animated properties.
fn timed<'a>(
    doc: &Document,
    clock: &Clock<'_>,
    id: &Id,
    layer: &'a Layer,
    contract: &'a Contract,
) -> Result<Vec<Timed<'a>>, EvalError> {
    let mut timed = Vec::new();
    for (slot, motion) in &layer.motions {
        let path = format!("nodes/{id}/motions/{slot}");
        let anchor = |end: &str| format!("{id}.{slot}.{end}");
        let solution = clock.solution;
        let ticks = |a: &str| {
            solution
                .ticks(a)
                .ok_or_else(|| EvalError::inconsistent(&path, format!("no anchor {a}")))
        };
        let (t0, t1) = (ticks(&anchor("start"))?, ticks(&anchor("end"))?);
        let duration = ms(t1 - t0, solution.ticks_per_ms())
            .ok_or_else(|| EvalError::inconsistent(&path, "the duration leaves the range"))?;
        let curve = doc
            .tokens
            .get(&motion.curve)
            .and_then(|token| Curve::of(token, duration))
            .ok_or_else(|| EvalError::inconsistent(&path, "the curve is not a motion token"))?;
        let frame_of = |a: &str| {
            clock
                .frame(a)
                .ok_or_else(|| EvalError::inconsistent(&path, format!("no anchor {a}")))
        };
        let slot_contract = contract
            .slots
            .get(slot)
            .ok_or_else(|| EvalError::inconsistent(&path, "the slot is not in the contract"))?;
        let mut animates: BTreeMap<&Id, Channel> = slot_contract
            .animates
            .iter()
            .map(|(p, &c)| (p, c))
            .collect();
        for (param, value) in &motion.props {
            if let (Some(Param::Enum(variants)), PropValue::Enum(symbol)) =
                (slot_contract.props.get(param), value)
                && let Some(variant) = variants.get(symbol)
            {
                animates.extend(variant.animates.iter().map(|(p, &c)| (p, c)));
            }
        }
        timed.push(Timed {
            slot,
            role: motion.role,
            start: frame_of(&anchor("start"))?,
            end: frame_of(&anchor("end"))?,
            curve,
            animates,
        });
    }

    Ok(timed)
}

/// The frame from which a spring's tail holds: the start of the next motion on one of its
/// properties (`spec/02` §5). Other curves end on their own; for them, and for a spring with
/// no later motion on its properties, `i64::MAX`.
fn hold(m: &Timed<'_>, all: &[Timed<'_>]) -> i64 {
    if !matches!(m.curve, Curve::Spring { .. }) {
        return i64::MAX;
    }
    let mine: BTreeSet<&Id> = m.animates.keys().copied().collect();
    all.iter()
        .filter(|o| o.start > m.start && o.animates.keys().any(|p| mine.contains(p)))
        .map(|o| o.start)
        .min()
        .unwrap_or(i64::MAX)
}
