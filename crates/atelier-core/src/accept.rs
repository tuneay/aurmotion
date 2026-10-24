//! The accept pipeline as the engine wires it (`spec/04` §4): the published primitive
//! contracts (ADR 0028) and the time solver (ADR 0027) fill the two hooks `atelier-doc` leaves
//! open. Every host shares this wiring: the brain's WebAssembly build, the desktop, the sync
//! server and `atelier-doc-apply` (ADR 0059, 0074).

use std::collections::BTreeMap;

use atelier_doc::{Branch, Hooks, Outcome, Proposal, SerError, Value, accept, to_value};
use atelier_motion::Contracts;
use atelier_solver::Solver;

/// The pipeline's hooks: every published contract and the solver.
#[must_use]
pub fn hooks() -> Hooks<'static> {
    Hooks {
        primitives: &Contracts,
        solver: &Solver,
    }
}

/// Runs `proposal` against the empty state: a document's birth (`spec/04` §2). The outcome is
/// a value for tools and people, never part of a hash:
///
/// - `{"accepted": {"canonical": "…", "hash": "…"}}`: the canonical bytes as a string and the
///   state hash in hex (`spec/05` §1);
/// - `{"rejected": Rejection}`: the rejection with its issues and, for a cycle, the conflict
///   report (`spec/03` §7.4).
///
/// # Errors
///
/// A rejection detail the document's text rules refuse; never for the pipeline's own text.
pub fn birth(proposal: &Proposal) -> Result<Value, SerError> {
    match accept(None, proposal, hooks()) {
        Ok(state) => Ok(object(
            "accepted",
            Value::Object(BTreeMap::from([
                (
                    "canonical".to_owned(),
                    Value::String(text(state.canonical())),
                ),
                ("hash".to_owned(), Value::String(state.hash().to_hex())),
            ])),
        )),
        Err(rejection) => Ok(object("rejected", to_value(&rejection)?)),
    }
}

/// Runs `proposals` in order on one branch from the empty state, as the server logs them
/// (`spec/04` §6). The brain's edit loop sends the accepted log with the new record last:
///
/// - `{"accepted": {"canonical", "hash", "seq"}}`: every proposal passed; the last state;
/// - `{"rejected": Rejection, "index": i}`: the first proposal the pipeline refused, by its
///   place in `proposals`; the ones after it were not run and the state is the one before it;
/// - `{"empty": true}` for an empty log.
///
/// A proposal whose `op_id` the branch already saw returns its first outcome (`spec/04` §5),
/// so a log with a repeated `op_id` is the caller's mistake, not a second record.
///
/// # Errors
///
/// As [`birth`].
pub fn log(proposals: Vec<Proposal>) -> Result<Value, SerError> {
    let mut branch = Branch::new();
    for (index, proposal) in proposals.into_iter().enumerate() {
        if let Outcome::Rejected(rejection) = branch.submit(proposal, hooks()) {
            let mut map = BTreeMap::from([("rejected".to_owned(), to_value(&rejection)?)]);
            map.insert("index".to_owned(), Value::Int(int(index)));
            return Ok(Value::Object(map));
        }
    }
    let Some(state) = branch.state() else {
        // An empty log: nothing was proposed, so there is no state to report.
        return Ok(object("empty", Value::Bool(true)));
    };
    Ok(object(
        "accepted",
        Value::Object(BTreeMap::from([
            (
                "canonical".to_owned(),
                Value::String(text(state.canonical())),
            ),
            ("hash".to_owned(), Value::String(state.hash().to_hex())),
            ("seq".to_owned(), Value::Int(branch.seq())),
        ])),
    ))
}

/// `{key: value}`.
pub(crate) fn object(key: &str, value: Value) -> Value {
    Value::Object(BTreeMap::from([(key.to_owned(), value)]))
}

/// Canonical bytes are JSON, so UTF-8 by construction; lossy decoding changes nothing.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// An index as a document integer; a log never comes near 2⁵³ records.
pub(crate) fn int(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}
