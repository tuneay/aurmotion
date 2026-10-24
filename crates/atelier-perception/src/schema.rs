//! The JSON Schema of the agent output types (ADR 0016, 0065). `packages/types/src/agent.ts`
//! is generated from it: `cargo run -p atelier-perception --bin atelier-perception-schema`.

use atelier_doc::{SerError, Value, tidy_schema, to_value};
use schemars::generate::SchemaSettings;

use crate::agent::AgentOutput;

/// The schema bundle: [`AgentOutput`] at the root, every output type and every type they use
/// under `$defs`.
///
/// # Errors
///
/// Never for these types; the `Result` comes from turning the schema into a [`Value`].
pub fn json_schema() -> Result<Value, SerError> {
    let generator = SchemaSettings::draft2020_12().into_generator();
    let schema = generator.into_root_schema_for::<AgentOutput>();
    let mut value = to_value(&schema)?;
    tidy_schema(&mut value);
    Ok(value)
}
