//! The accept pipeline as the engine wires it (`spec/04` §4): the published primitive
//! contracts (ADR 0028) and the time solver (ADR 0027) fill the two hooks `atelier-doc` leaves
//! open. The desktop, the sync server and `atelier-doc-apply` share this one wiring; the SDK's
//! roundtrip test (`packages/sdk`) goes through it (ADR 0059).

use std::collections::BTreeMap;

use atelier_doc::{Hooks, Proposal, SerError, Value, accept, to_value};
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
    let object = |key: &str, value: Value| Value::Object(BTreeMap::from([(key.to_owned(), value)]));
    match accept(None, proposal, hooks()) {
        Ok(state) => {
            // Canonical bytes are JSON, so UTF-8 by construction; lossy decoding changes nothing.
            let canonical = String::from_utf8_lossy(state.canonical()).into_owned();
            let accepted = BTreeMap::from([
                ("canonical".to_owned(), Value::String(canonical)),
                ("hash".to_owned(), Value::String(state.hash().to_hex())),
            ]);
            Ok(object("accepted", Value::Object(accepted)))
        }
        Err(rejection) => Ok(object("rejected", to_value(&rejection)?)),
    }
}
