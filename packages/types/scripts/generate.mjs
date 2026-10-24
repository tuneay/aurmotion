// Generates src/index.ts from schema/atelier.schema.json, which atelier-doc writes; src/code.ts
// from schema/code.schema.json, which atelier-code writes: the logic module's API (ADR 0016, 0046);
// and src/agent.ts from schema/agent.schema.json, which atelier-perception writes: the agent
// output schemas (ADR 0065); and src/desktop.ts from schema/desktop.schema.json, which
// atelier-desktop writes: the shell's projection, commands and layout (ADR 0067). Run through
// `scripts/check.sh types`, which also formats the files and checks they are fresh.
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

const codeSchema = JSON.parse(await readFile(new URL("schema/code.schema.json", root), "utf8"));
const code = await compile(codeSchema, "LogicInput", {
  bannerComment:
    "// Generated from the Rust types in crates/atelier-code (ADR 0016, ADR 0046). Do not edit;\n// run scripts/check.sh types.",
  additionalProperties: false,
  unreachableDefinitions: true,
  strictIndexSignatures: true,
  format: false,
});
await writeFile(new URL("src/code.ts", root), code);

const agentSchema = JSON.parse(await readFile(new URL("schema/agent.schema.json", root), "utf8"));
const agent = await compile(agentSchema, "AgentOutput", {
  bannerComment:
    "// Generated from the Rust types in crates/atelier-perception (ADR 0016, ADR 0065). Do not edit;\n// run scripts/check.sh types.",
  additionalProperties: false,
  unreachableDefinitions: true,
  strictIndexSignatures: true,
  format: false,
});
await writeFile(new URL("src/agent.ts", root), agent);

const desktopSchema = JSON.parse(
  await readFile(new URL("schema/desktop.schema.json", root), "utf8"),
);
const desktop = await compile(desktopSchema, "DesktopBridge", {
  bannerComment:
    "// Generated from the Rust types in apps/desktop/src-tauri (ADR 0016, ADR 0067). Do not edit;\n// run scripts/check.sh types.",
  additionalProperties: false,
  unreachableDefinitions: true,
  strictIndexSignatures: true,
  format: false,
});
await writeFile(new URL("src/desktop.ts", root), desktop);
