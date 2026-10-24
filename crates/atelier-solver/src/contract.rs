//! The draft primitive contracts of `spec/ornekler/README.md`, as far as the solver needs
//! them: reading windows (R10) and the primitive's own time constraints (R11).
//!
//! This table stands in for the primitive contract until A1.4 publishes it (`spec/02` §10);
//! then the solver reads windows and rules from the contract instead, and this module goes.
//! The roadmap carries that as part of step 1.4. A primitive the table does not know has no
//! windows and no rules here; `unknown_primitive` is the contract check's (A1.4).
//!
//! | Primitive | R10 window (`text_role` = `read`) | R11 |
//! |---|---|---|
//! | `text@1` | `enter.end` (or the node's start) → `exit.start` (or the node's end) | — |
//! | `word_swap@1` | fixed, `every` per word: checked by the contract (`reading_window`) | `end ≥ start + n·every`; `swap_out.end = start + every`; `swap_in.start = start + every` |
//! | `grain_gradient@1`, `iris@1`, `mark@1`, `solid@1` | — | — |

use atelier_doc::{Id, Issue, Layer, PropValue, TextRole};

use crate::graph::{Model, Rule, at_least, equal};

/// The hard reading time per Unicode scalar value: 50 ms (`spec/03` §4, TYP-01).
pub(crate) const READING_MS_PER_CHAR: i128 = 50;

/// Adds the layer's R10 and R11 edges.
pub(crate) fn rules(model: &mut Model<'_>, id: &Id, layer: &Layer) -> Result<(), Issue> {
    match layer.primitive.as_str() {
        "text@1" => {
            if layer.text_role == TextRole::Read
                && let Some(PropValue::Text(text)) = layer.props.get("text")
            {
                let n = count(text.as_str().chars().count());
                let from = if layer.motions.contains_key("enter") {
                    format!("{id}.enter.end")
                } else {
                    format!("{id}.start")
                };
                let to = if layer.motions.contains_key("exit") {
                    format!("{id}.exit.start")
                } else {
                    format!("{id}.end")
                };
                let w = READING_MS_PER_CHAR * n * model.tpm;
                at_least(&mut model.raw, &from, &to, w, Rule::Reading(id.clone()));
            }
        }
        "word_swap@1" => {
            let (Some(PropValue::Time(every)), Some(PropValue::List(words))) =
                (layer.props.get("every"), layer.props.get("words"))
            else {
                return Ok(());
            };
            let every = model.ticks(every, &format!("nodes/{id}/props/every"))?;
            let n = count(words.len());
            let (start, end) = (format!("{id}.start"), format!("{id}.end"));
            let rule = |rule| Rule::Primitive {
                node: id.clone(),
                rule,
            };
            at_least(&mut model.raw, &start, &end, n * every, rule("words"));
            if layer.motions.contains_key("swap_out") {
                let to = format!("{id}.swap_out.end");
                equal(&mut model.raw, &start, &to, every, &rule("swap_out"));
            }
            if layer.motions.contains_key("swap_in") {
                let to = format!("{id}.swap_in.start");
                equal(&mut model.raw, &start, &to, every, &rule("swap_in"));
            }
        }
        _ => {}
    }
    Ok(())
}

/// A length as ticks arithmetic needs it; `usize` always fits.
pub(crate) fn count(n: usize) -> i128 {
    i128::from(u64::try_from(n).unwrap_or(u64::MAX))
}
