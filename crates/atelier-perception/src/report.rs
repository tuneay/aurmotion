//! The brain's fourth return as one JSON call (ADR 0082): a document, the assets' files and
//! the shots in; each shot's measured motion spec and its text out. The `atelier-telemetry`
//! process wraps this; the brain runs that process, natively, the build the render runs.
//!
//! ```text
//! {"document": <document>, "assets": {"<blake3>": "<file>"…}, "shots": ["s1"…]}
//! → {"measured": [{"shot", "spec", "text"}…], "frames": [first, last]}
//! ```
//!
//! A request it cannot read is `{"invalid": [Issue…]}` (the document's codes and paths); an
//! unsolvable document `{"unsolvable": [Issue…]}`; a file whose bytes are not its hash, or a
//! shot that is not a scene, `{"error": "<words>"}`. No input makes it panic.

use std::collections::BTreeMap;

use atelier_doc::{Code, Issue, Issues, Value, encode, parse_document, to_value};

use crate::analyze::analyze;
use crate::rules::check;
use crate::sample::{Assets, telemetry};
use crate::spec::{measure, text};

/// Answers one request; `read` gives a file's bytes by its path.
#[must_use]
pub fn answer(request: &Value, read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Value {
    match run(request, read) {
        Ok(v) | Err(v) => v,
    }
}

fn run(request: &Value, read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<Value, Value> {
    let Value::Object(fields) = request else {
        return Err(invalid(Issue::new(
            Code::WrongType,
            "",
            "a request is an object",
        )));
    };
    let field = |key: &str| {
        fields
            .get(key)
            .ok_or_else(|| invalid(Issue::new(Code::MissingField, key, "required")))
    };
    let doc = parse_document(&encode(field("document")?)).map_err(issues("invalid"))?;
    let Value::Object(files) = field("assets")? else {
        return Err(invalid(Issue::new(
            Code::WrongType,
            "assets",
            "an object of hash → file",
        )));
    };
    let mut assets = Assets::new();
    for (hash, path) in files {
        let Value::String(path) = path else {
            return Err(invalid(Issue::new(
                Code::WrongType,
                format!("assets/{hash}"),
                "a file path",
            )));
        };
        let bytes = read(path).map_err(error)?;
        let got = assets.insert(bytes);
        if &got != hash {
            return Err(error(format!("{path}: its BLAKE3 is {got}, not {hash}")));
        }
    }
    let Value::Array(shots) = field("shots")? else {
        return Err(invalid(Issue::new(
            Code::WrongType,
            "shots",
            "an array of scene ids",
        )));
    };
    // The accept pipeline already solved an accepted document; one that is not is named.
    let solution = atelier_solver::solve(&doc).map_err(|u| {
        let found = to_value(&u.issues).unwrap_or_else(|e| Value::String(e.to_string()));
        object("unsolvable", found)
    })?;
    let t = telemetry(&doc, &solution, &assets).map_err(|e| error(e.to_string()))?;
    let a = analyze(&t);
    let critiques = check(&t, &a);
    let mut measured = Vec::new();
    for shot in shots {
        let Value::String(shot) = shot else {
            return Err(invalid(Issue::new(
                Code::WrongType,
                "shots",
                "scene ids are strings",
            )));
        };
        let spec = measure(&t, &a, &critiques, shot)
            .ok_or_else(|| error(format!("`{shot}` is not a scene of the document")))?;
        let words = text(&spec);
        let spec = to_value(&crate::agent::AgentOutput::MotionSpec(spec))
            .map_err(|e| error(e.to_string()))?;
        measured.push(Value::Object(BTreeMap::from([
            ("shot".to_owned(), Value::String(shot.clone())),
            ("spec".to_owned(), spec),
            ("text".to_owned(), Value::String(words)),
        ])));
    }
    Ok(Value::Object(BTreeMap::from([
        ("measured".to_owned(), Value::Array(measured)),
        (
            "frames".to_owned(),
            Value::Array(vec![Value::Int(t.frames.0), Value::Int(t.frames.1)]),
        ),
    ])))
}

fn object(key: &str, value: Value) -> Value {
    Value::Object(BTreeMap::from([(key.to_owned(), value)]))
}

fn invalid(issue: Issue) -> Value {
    issues("invalid")(Issues::one(issue))
}

fn issues(key: &'static str) -> impl Fn(Issues) -> Value {
    move |found| {
        object(
            key,
            to_value(&found.into_vec()).unwrap_or_else(|e| Value::String(e.to_string())),
        )
    }
}

fn error(words: impl Into<String>) -> Value {
    object("error", Value::String(words.into()))
}
