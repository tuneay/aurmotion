//! Writes the JSON Schema of the document and command types to the given path; the
//! TypeScript in `packages/types` is generated from it (ADR 0016).

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let Some(out) = std::env::args_os().nth(1) else {
        return Err("usage: atelier-doc-schema <output.json>".into());
    };
    let schema = atelier_doc::json_schema()?;
    std::fs::write(out, atelier_doc::encode_pretty(&schema))?;
    Ok(())
}
