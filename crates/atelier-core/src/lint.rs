//! The document linters (`atelier_perception::lint`) as a JSON value: the third return of the
//! compile loop (ADR 0051 §5). A finding names a document path; the brain places it on the
//! script line that wrote that path (ADR 0058 §7).

use std::collections::BTreeMap;

use atelier_doc::{Document, Value};
use atelier_perception::agent::Evidence;
use atelier_perception::{Level, lint as rules};

/// `{"findings": [{"rule", "level", "evidence", "path", "detail"}…]}`, in the linters' order;
/// `level` is `warning` or `error`, `evidence` `standard`, `recommendation` or `house_rule`.
#[must_use]
pub fn lint(doc: &Document) -> Value {
    let findings = rules(doc)
        .into_iter()
        .map(|f| {
            let level = match f.level {
                Level::Warning => "warning",
                Level::Error => "error",
            };
            let evidence = match f.evidence {
                Evidence::Standard => "standard",
                Evidence::Recommendation => "recommendation",
                Evidence::HouseRule => "house_rule",
            };
            Value::Object(BTreeMap::from([
                ("rule".to_owned(), Value::String(f.rule.to_owned())),
                ("level".to_owned(), Value::String(level.to_owned())),
                ("evidence".to_owned(), Value::String(evidence.to_owned())),
                ("path".to_owned(), Value::String(f.path)),
                ("detail".to_owned(), Value::String(f.detail)),
            ]))
        })
        .collect();
    crate::accept::object("findings", Value::Array(findings))
}
