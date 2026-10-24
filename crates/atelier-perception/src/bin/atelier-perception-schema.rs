//! Writes the JSON Schema of the agent output types to the given path; the TypeScript in
//! `packages/types/src/agent.ts` is generated from it (ADR 0016, 0065).

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let Some(out) = std::env::args_os().nth(1) else {
        return Err("usage: atelier-perception-schema <output.json>".into());
    };
    let schema = atelier_perception::json_schema()?;
    std::fs::write(out, atelier_doc::encode_pretty(&schema))?;
    Ok(())
}
