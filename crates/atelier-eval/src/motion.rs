//! Motion progress (`spec/02` §5, `spec/01` §6.4): each motion's frames, curve and properties,
//! a slot's later occurrences (`repeat`, ADR 0028 §3), the spring's tail.

use std::collections::{BTreeMap, BTreeSet};

use atelier_doc::{Document, Id, Layer, PropValue, Role};
use atelier_motion::{Channel, Contract, Param};
use atelier_solver::{Curve, ms};

use crate::clock::Clock;
use crate::{EvalError, MotionState};

/// One motion with its frames and curve.
pub(crate) struct Timed<'a> {
    pub(crate) slot: &'a Id,
    pub(crate) role: Role,
    pub(crate) start: i64,
    pub(crate) end: i64,
    pub(crate) curve: Curve,
    /// What it animates: the slot's declarations and its enum symbols'.
    pub(crate) animates: BTreeMap<&'a Id, Channel>,
    /// The symbol of each enum parameter of the motion.
    pub(crate) symbols: BTreeMap<&'a Id, &'a Id>,
    /// Its exact start and end, in ticks: a repeated slot's later occurrences shift them.
    pub(crate) ticks: (i128, i128),
}

/// One motion of a layer at a frame, as a code-backed primitive's logic reads it.
pub(crate) struct Progress<'a> {
    pub(crate) slot: &'a Id,
    pub(crate) state: MotionState,
    pub(crate) start: i64,
    pub(crate) end: i64,
}

impl Timed<'_> {
    /// The motion's progress at the clock's instant, its spring's tail held at `hold`.
    pub(crate) fn at(&self, clock: &Clock<'_>, hold: i64) -> f64 {
        self.curve
            .at(self.start, self.end, clock.now().min(hold), clock.fps())
    }

    /// Its occurrence `k` (0 the anchored one), `every` ticks apart, on the clock's grid.
    pub(crate) fn occurrence(
        &self,
        clock: &Clock<'_>,
        k: i64,
        every: i128,
        path: &str,
    ) -> Result<(i64, i64), EvalError> {
        let shift = every.checked_mul(i128::from(k));
        let frame = |t: i128| {
            shift
                .and_then(|s| t.checked_add(s))
                .and_then(|t| clock.frame_of_ticks(t))
                .ok_or_else(|| EvalError::inconsistent(path, "an occurrence leaves the range"))
        };
        Ok((frame(self.ticks.0)?, frame(self.ticks.1)?))
    }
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
                progress: m.at(clock, hold(m, &timed)),
            },
            start: m.start,
            end: m.end,
        })
        .collect())
}

/// The states of a layer's motions at the instant, by slot.
pub(crate) fn states(timed: &[Timed<'_>], clock: &Clock<'_>) -> BTreeMap<Id, MotionState> {
    timed
        .iter()
        .map(|m| {
            (
                m.slot.clone(),
                MotionState {
                    role: m.role,
                    progress: m.at(clock, hold(m, timed)),
                },
            )
        })
        .collect()
}

/// Each motion with its frames, curve and animated properties.
pub(crate) fn timed<'a>(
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
        let mut symbols = BTreeMap::new();
        for (param, value) in &motion.props {
            if let (Some(Param::Enum(variants)), PropValue::Enum(symbol)) =
                (slot_contract.props.get(param), value)
                && let Some(variant) = variants.get(symbol)
            {
                animates.extend(variant.animates.iter().map(|(p, &c)| (p, c)));
                symbols.insert(param, symbol);
            }
        }
        timed.push(Timed {
            slot,
            role: motion.role,
            start: frame_of(&anchor("start"))?,
            end: frame_of(&anchor("end"))?,
            curve,
            animates,
            symbols,
            ticks: (t0, t1),
        });
    }

    Ok(timed)
}

/// The frame from which a spring's tail holds: the start of the next motion on one of its
/// properties (`spec/02` §5). Other curves end on their own; for them, and for a spring with
/// no later motion on its properties, `i64::MAX`.
pub(crate) fn hold(m: &Timed<'_>, all: &[Timed<'_>]) -> i64 {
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
