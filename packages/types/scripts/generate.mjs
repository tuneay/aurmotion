// Generates src/index.ts from schema/atelier.schema.json, which atelier-doc writes (ADR 0016).
// Run through `scripts/check.sh types`, which also formats both files and checks they are fresh.
import { readFile, writeFile } from "node:fs/promises";
import { compile } from "json-schema-to-typescript";

const root = new URL("../", import.meta.url);
const schema = JSON.parse(await readFile(new URL("schema/atelier.schema.json", root), "utf8"));
const ts = await compile(schema, "Document", {
  bannerComment:
    "// Generated from the Rust types in crates/atelier-doc (ADR 0016). Do not edit;\n// run scripts/check.sh types.",
  additionalProperties: false,
  unreachableDefinitions: true,
  strictIndexSignatures: true,
  format: false,
});
await writeFile(new URL("src/index.ts", root), ts);
