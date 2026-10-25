//! The JSON Schema of the document and command types (ADR 0016). `packages/types` is
//! generated from it: `cargo run -p atelier-doc --bin atelier-doc-schema`.

use std::borrow::Cow;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

use crate::error::Rejection;
use crate::json::Value;
use crate::model::Document;
use crate::op::{Proposal, Record};
use crate::ser::{SerError, to_value};
use crate::table::Table;

impl JsonSchema for Value {
    fn schema_name() -> Cow<'static, str> {
        "JsonValue".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let item = generator.subschema_for::<Value>();
        json_schema!({
            "description": "Any value of the document model: no null, integers only.",
            "anyOf": [
                { "type": "boolean" },
                { "type": "integer", "format": "int64" },
                { "type": "string" },
                { "type": "array", "items": item },
                { "type": "object", "additionalProperties": item }
            ]
        })
    }
}

/// Rewrites of what schemars emits, none changing what the schema accepts; every schema bundle
/// the workspace generates (`atelier-doc`, `atelier-perception`) goes through them:
/// - The document has no null: an `Option` field is absent or present, so the `null` branch
///   schemars adds to it is dropped, as is `null` from an `Option` integer's `type` list.
/// - A flattened record (`Proposal`, `Record`: envelope fields beside `type` and `payload`)
///   comes out as `properties` beside `oneOf`. The envelope is copied into every branch and
///   each branch is closed, because json-schema-to-typescript keeps only the `oneOf`.
/// - A `$ref` with sibling keywords (a field's description) becomes `allOf: [$ref]`, because
///   json-schema-to-typescript inlines such a `$ref` and the TypeScript loses the type's name.
pub fn tidy(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(types)) = map.get_mut("type") {
                types.retain(|t| t.as_str() != Some("null"));
                if types.len() == 1
                    && let Some(only) = types.pop()
                {
                    map.insert("type".into(), only);
                }
            }
            if let Some(Value::Array(any_of)) = map.get_mut("anyOf") {
                any_of.retain(|s| s.get("type").and_then(Value::as_str) != Some("null"));
                if any_of.len() == 1
                    && let Some(Value::Object(only)) = any_of.pop()
                {
                    map.remove("anyOf");
                    map.extend(only);
                }
            }
            if let (Some(Value::Object(_)), Some(Value::Array(_))) =
                (map.get("properties"), map.get("oneOf"))
            {
                distribute(map);
            }
            if map.len() > 1
                && let Some(reference) = map.remove("$ref")
            {
                let only = Value::Object([("$ref".to_owned(), reference)].into());
                map.insert("allOf".into(), Value::Array(vec![only]));
            }
            map.values_mut().for_each(tidy);
        }
        Value::Array(items) => items.iter_mut().for_each(tidy),
        _ => {}
    }
}

fn distribute(map: &mut std::collections::BTreeMap<String, Value>) {
    let Some(Value::Object(shared)) = map.remove("properties") else {
        return;
    };
    let shared_required = match map.remove("required") {
        Some(Value::Array(r)) => r,
        _ => Vec::new(),
    };
    map.remove("unevaluatedProperties");
    let Some(Value::Array(branches)) = map.get_mut("oneOf") else {
        return;
    };
    for branch in branches.iter_mut().filter_map(Value::as_object_mut) {
        let mut properties = shared.clone();
        if let Some(Value::Object(own)) = branch.remove("properties") {
            properties.extend(own);
        }
        let mut required = shared_required.clone();
        if let Some(Value::Array(own)) = branch.remove("required") {
            required.extend(own);
        }
        branch.insert("properties".into(), Value::Object(properties));
        branch.insert("required".into(), Value::Array(required));
        branch.insert("additionalProperties".into(), Value::Bool(false));
    }
}

/// The schema bundle: `Document` at the root; `Proposal`, `Record`, `Rejection` and the table
/// asset's `Table` (and every type they use) under `$defs`.
///
/// # Errors
///
/// Never for these types; the `Result` comes from turning the schema into a [`Value`].
pub fn json_schema() -> Result<Value, SerError> {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<Proposal>();
    generator.subschema_for::<Record>();
    generator.subschema_for::<Rejection>();
    generator.subschema_for::<Table>();
    let schema = generator.into_root_schema_for::<Document>();
    let mut value = to_value(&schema)?;
    tidy(&mut value);
    Ok(value)
}
