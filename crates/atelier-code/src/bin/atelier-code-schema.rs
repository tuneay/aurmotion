//! Writes the JSON Schema of the logic module's API to the given path; the TypeScript in
//! `packages/types/src/code.ts` is generated from it (ADR 0016).

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let Some(out) = std::env::args_os().nth(1) else {
        return Err("usage: atelier-code-schema <output.json>".into());
    };
    let schema = atelier_code::json_schema()?;
    let mut text = serde_json::to_string_pretty(&schema)?;
    text.push('\n');
    std::fs::write(out, text)?;
    Ok(())
}
