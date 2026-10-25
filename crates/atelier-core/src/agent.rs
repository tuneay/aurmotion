//! An agent's output read the way the engine reads a document: with its Rust type
//! (`atelier_perception::agent`), so no field is missing or unknown and every text keeps its
//! grammar, and then with its gate: routes (ADR 0054 §1), shot lists and looks (their roles'
//! rules a model is not trusted to keep). The JSON Schema a model is held to
//! in strict mode cannot say everything the type says (no lengths, no patterns, no recursion);
//! this check can, and the brain runs it on every structured output (ADR 0075).

use std::collections::BTreeMap;

use atelier_doc::{Issue, SerError, Value, from_value, to_value};
use atelier_perception::agent::{AgentOutput, Claim, MotionSpec, diff as spec_diff};
use serde::Deserialize;

use crate::accept::object;

/// Reads `value` as an [`AgentOutput`]:
///
/// - `{"ok": AgentOutput}`: the output re-encoded from its type, so canonical;
/// - `{"gate": "…"}`: it parsed, but its gate refused it (a route set without a `low` route, an
///   unbonded shot, a curve among a look's tokens);
/// - `{"invalid": [Issue]}`: it does not parse.
///
/// # Errors
///
/// A detail the document's text rules refuse.
pub fn check(value: &Value) -> Result<Value, SerError> {
    let output: AgentOutput = match from_value(value) {
        Ok(output) => output,
        Err(issue) => return invalid(issue),
    };
    let gate = match &output {
        AgentOutput::Routes(routes) => routes.check().err().map(|e| e.to_string()),
        AgentOutput::ShotList(list) => list.check().err().map(|e| e.to_string()),
        AgentOutput::Look(look) => look.check().err().map(|e| e.to_string()),
        _ => None,
    };
    if let Some(reason) = gate {
        return Ok(object("gate", Value::String(reason)));
    }
    Ok(object("ok", to_value(&output)?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiffInput {
    plan: MotionSpec,
    measured: MotionSpec,
}

/// The spec diff of `{"plan", "measured"}` (`docs/mimari.md` §3.5): `{"critiques": […]}`, or
/// `{"invalid": [Issue]}`.
///
/// # Errors
///
/// A detail the document's text rules refuse.
pub fn diff(value: &Value) -> Result<Value, SerError> {
    match from_value::<DiffInput>(value) {
        Ok(input) => Ok(object(
            "critiques",
            to_value(&spec_diff(&input.plan, &input.measured))?,
        )),
        Err(issue) => invalid(issue),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaimInput {
    claim: Claim,
    measured: MotionSpec,
}

/// A claim read against a measurement, `{"claim", "measured"}` (ADR 0051 §6): `{"result":
/// ClaimResult}`, or `{"invalid": [Issue]}`.
///
/// # Errors
///
/// A detail the document's text rules refuse.
pub fn claim(value: &Value) -> Result<Value, SerError> {
    match from_value::<ClaimInput>(value) {
        Ok(input) => Ok(object(
            "result",
            to_value(&input.claim.check(&input.measured))?,
        )),
        Err(issue) => invalid(issue),
    }
}

/// `{"invalid": [issue]}`.
pub(crate) fn invalid(issue: Issue) -> Result<Value, SerError> {
    Ok(Value::Object(BTreeMap::from([(
        "invalid".to_owned(),
        to_value(&vec![issue])?,
    )])))
}
