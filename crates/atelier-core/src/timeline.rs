//! The solved timeline: every anchor's time in exact milliseconds, as the solver placed it
//! (ADR 0027). The animatic's timing comes from here, and the edit experiment reads an edit's
//! effect from it (ADR 0076): a relation is a difference of two anchors, whatever constraint
//! wrote it.

use std::collections::BTreeMap;

use atelier_doc::{Document, SerError, Value, to_value};
use atelier_solver::solve;

use crate::accept::object;

/// Solves `doc` and reports:
///
/// - `{"timeline": {"anchors": {"<anchor>": Rational…}, "snaps": [{"constraint", "natural",
///   "placed"}…]}}`: anchors in byte order (`title.start`, `title.enter.end`, …), snap times in
///   milliseconds;
/// - `{"unsolvable": {"issues": [Issue…], "conflict"?: Conflict}}`.
///
/// # Errors
///
/// A detail the document's text rules refuse; never for the solver's own text.
pub fn timeline(doc: &Document) -> Result<Value, SerError> {
    let solution = match solve(doc) {
        Ok(solution) => solution,
        Err(unsolvable) => {
            let mut map = BTreeMap::from([("issues".to_owned(), to_value(&unsolvable.issues)?)]);
            if let Some(conflict) = unsolvable.conflict {
                map.insert("conflict".to_owned(), to_value(&*conflict)?);
            }
            return Ok(object("unsolvable", Value::Object(map)));
        }
    };
    let mut anchors = BTreeMap::new();
    for (anchor, _) in solution.anchors() {
        if let Some(ms) = solution.ms(anchor) {
            anchors.insert(anchor.to_owned(), to_value(&ms)?);
        }
    }
    let mut snaps = Vec::new();
    for snap in solution.snaps() {
        let mut entry = BTreeMap::from([(
            "constraint".to_owned(),
            Value::String(snap.constraint.as_str().to_owned()),
        )]);
        for (key, ticks) in [("natural", snap.natural), ("placed", snap.placed)] {
            // A time past 2⁵³ ms cannot be written; the solver's range check keeps it out.
            if let Some(ms) = atelier_solver::ms(ticks, solution.ticks_per_ms()) {
                entry.insert(key.to_owned(), to_value(&ms)?);
            }
        }
        snaps.push(Value::Object(entry));
    }
    Ok(object(
        "timeline",
        Value::Object(BTreeMap::from([
            ("anchors".to_owned(), Value::Object(anchors)),
            ("snaps".to_owned(), Value::Array(snaps)),
        ])),
    ))
}
