//! One JSON entry point for every host: a function name and the JSON text of its input in,
//! the JSON text of its outcome out. The WebAssembly exports wrap this (ADR 0074); native
//! tests call it directly, so both hosts run the same bytes through the same code.

use atelier_doc::{
    Code, Issue, Issues, Proposal, SerError, Value, encode, from_value, parse, parse_document,
    parse_proposal, to_value,
};

use crate::accept::object;

/// The functions [`call`] knows, by name, with what each reads:
///
/// - `birth`: a proposal (`spec/04` §1) → [`crate::accept::birth`];
/// - `log`: an array of proposals, at least one → [`crate::accept::log`];
/// - `lint`: a document → [`crate::lint::lint`];
/// - `timeline`: a document → [`crate::timeline::timeline`];
/// - `agent`: an agent output → [`crate::agent::check`];
/// - `diff`: `{"plan", "measured"}` → [`crate::agent::diff`];
/// - `claim`: `{"claim", "measured"}` → [`crate::agent::claim`].
pub const FUNCTIONS: &[&str] = &["birth", "log", "lint", "timeline", "agent", "diff", "claim"];

/// Runs `name` on the JSON text `input`; returns the outcome's JSON text. An input the function
/// cannot read is `{"invalid": [Issue…]}` with the document's codes and paths; an unknown name
/// is `{"unknown": "<name>"}`. No input makes it panic.
#[must_use]
pub fn call(name: &str, input: &[u8]) -> Vec<u8> {
    let outcome = match name {
        "birth" => match parse_proposal(input) {
            Ok(proposal) => crate::accept::birth(&proposal),
            Err(issues) => invalid(issues),
        },
        "log" => match proposals(input) {
            Ok(proposals) => crate::accept::log(proposals),
            Err(issues) => invalid(issues),
        },
        "lint" => match parse_document(input) {
            Ok(doc) => Ok(crate::lint::lint(&doc)),
            Err(issues) => invalid(issues),
        },
        "timeline" => match parse_document(input) {
            Ok(doc) => crate::timeline::timeline(&doc),
            Err(issues) => invalid(issues),
        },
        "agent" | "diff" | "claim" | "hash" => match parse(input) {
            Ok(value) if name == "agent" => crate::agent::check(&value),
            Ok(value) if name == "diff" => crate::agent::diff(&value),
            Ok(value) if name == "claim" => crate::agent::claim(&value),
            Ok(value) => Ok(object(
                "hash",
                Value::String(blake3::hash(&encode(&value)).to_hex().to_string()),
            )),
            Err(issue) => invalid(Issues::one(issue)),
        },
        other => Ok(object("unknown", Value::String(other.to_owned()))),
    };
    let outcome = outcome.unwrap_or_else(|e| object("error", Value::String(e.to_string())));
    encode(&outcome)
}

/// A non-empty array of proposals.
fn proposals(input: &[u8]) -> Result<Vec<Proposal>, Issues> {
    let value = parse(input).map_err(Issues::one)?;
    let Value::Array(items) = value else {
        return Err(Issues::one(Issue::new(
            Code::WrongType,
            "",
            "a log is an array of proposals",
        )));
    };
    if items.is_empty() {
        return Err(Issues::one(Issue::new(
            Code::WrongType,
            "",
            "a log has at least one proposal",
        )));
    }
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            from_value(item).map_err(|mut issue: Issue| {
                // The path starts at the proposal's place in the log.
                issue.path = if issue.path.is_empty() {
                    i.to_string()
                } else {
                    format!("{i}/{}", issue.path)
                };
                Issues::one(issue)
            })
        })
        .collect()
}

fn invalid(issues: Issues) -> Result<Value, SerError> {
    Ok(object("invalid", to_value(&issues.into_vec())?))
}
