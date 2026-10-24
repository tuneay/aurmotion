//! The JSON Schema of the logic module's API (ADR 0016, ADR 0046): `packages/types/src/code.ts`
//! is generated from it, and a logic module's TypeScript is checked against that.

use std::collections::BTreeMap;

use atelier_doc::Id;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::Value;

use crate::{ChannelValue, LogicInput};

/// What a logic module returns: a value for some of the properties its contract declares (the
/// slots' `animates` and `ambient`), each in its channel's form. A property left out does not
/// move.
#[derive(JsonSchema)]
#[schemars(rename = "LogicOutput")]
#[expect(dead_code, reason = "a schema only; the runtime reads `LogicOutput`")]
struct Output(BTreeMap<Id, ChannelValue>);

/// The schema bundle: `LogicInput` at the root, `LogicOutput` and every type they use under
/// `$defs`.
///
/// # Errors
///
/// Never for these types; the `Result` comes from turning the schema into JSON.
pub fn json_schema() -> Result<Value, serde_json::Error> {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<Output>();
    let schema = generator.into_root_schema_for::<LogicInput>();
    let mut value = serde_json::to_value(&schema)?;
    tidy(&mut value);
    Ok(value)
}

/// Two rewrites, as `atelier-doc` makes for the document; neither changes what is accepted:
/// - The input has no null: an absent `seed` is absent, so the `null` type schemars adds to
///   an `Option` is dropped.
/// - A `$ref` with sibling keywords becomes `allOf: [$ref]`, because json-schema-to-typescript
///   inlines such a `$ref` and the TypeScript loses the type's name.
fn tidy(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(types)) = map.get_mut("type") {
                types.retain(|t| t != "null");
                if types.len() == 1 {
                    let only = types.remove(0);
                    map.insert("type".into(), only);
                }
            }
            if map.len() > 1
                && let Some(reference) = map.remove("$ref")
            {
                let only = serde_json::json!({ "$ref": reference });
                map.insert("allOf".into(), Value::Array(vec![only]));
            }
            map.values_mut().for_each(tidy);
        }
        Value::Array(items) => items.iter_mut().for_each(tidy),
        _ => {}
    }
}
