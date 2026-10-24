//! Writes the JSON Schema of the shell–panel bridge to the given path; the TypeScript in
//! `packages/types/src/desktop.ts` is generated from it (ADR 0016, ADR 0067).

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let Some(out) = std::env::args_os().nth(1) else {
        return Err("usage: atelier-desktop-schema <output.json>".into());
    };
    let schema = atelier_desktop::bridge::json_schema()?;
    let mut text = serde_json::to_string_pretty(&schema)?;
    text.push('\n');
    std::fs::write(out, text)?;
    Ok(())
}
