// The generated JSON Schema accepts the spec's examples and rejects what the spec forbids.
// The schema is the brain's formal check; atelier-doc stays the real validator (ADR 0016).
import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv2020 from "ajv/dist/2020.js";

const root = new URL("../", import.meta.url);
const examples = new URL("../../spec/ornekler/", root);
const schema = JSON.parse(await readFile(new URL("schema/atelier.schema.json", root), "utf8"));
const ajv = new Ajv2020({ strict: true, allErrors: true, formats: { int64: true } });
const validateDocument = ajv.compile(schema);
const validateProposal = ajv.getSchema("#/$defs/Proposal");

async function exampleDocuments() {
  const names = (await readdir(examples)).filter((n) => n.endsWith(".json")).sort();
  assert.equal(names.length, 5);
  return Promise.all(
    names.map(async (name) => [name, JSON.parse(await readFile(new URL(name, examples), "utf8"))]),
  );
}

test("every example document matches the schema", async () => {
  for (const [name, doc] of await exampleDocuments()) {
    assert.ok(validateDocument(doc), `${name}: ${ajv.errorsText(validateDocument.errors)}`);
  }
});

test("the schema rejects what the document model forbids", async () => {
  const [, doc] = (await exampleDocuments())[0];
  const title = doc.nodes.title;
  const cases = [
    ["unknown field", { ...doc, extra: 1 }],
    ["null", { ...doc, nodes: { ...doc.nodes, film: { ...doc.nodes.film, tempo: null } } }],
    ["fraction", { ...doc, schema: 1.5 }],
    ["unknown kind", { ...doc, nodes: { ...doc.nodes, title: { ...title, kind: "sprite" } } }],
    [
      "two-key value",
      { ...doc, nodes: { ...doc.nodes, title: { ...title, props: { x: { px: 1, milli: 2 } } } } },
    ],
    [
      "half a time",
      {
        ...doc,
        nodes: {
          ...doc.nodes,
          s1: { ...doc.nodes.s1, timing: { mode: "fixed", duration: { beats: 1 } } },
        },
      },
    ],
    ["bad id", { ...doc, nodes: { ...doc.nodes, Title: title } }],
  ];
  for (const [what, bad] of cases) {
    assert.equal(validateDocument(bad), false, what);
  }
});

test("a proposal keeps its envelope and operation at the top level", () => {
  const proposal = {
    op_id: "0192e4c8-0000-7000-8000-000000000001",
    document_id: "0192e4c8-0000-7000-8000-00000000d0c0",
    branch_id: "0192e4c8-0000-7000-8000-0000000b0001",
    parent_seq: 0,
    actor: { kind: "agent", id: "director@3" },
    hlc: { ms: 1761264000000, counter: 0 },
    schema_ver: 1,
    type: "set",
    payload: { path: "nodes/card/props/text", value: { text: "Anahtar kareler çözücüden gelir" } },
  };
  assert.ok(validateProposal(proposal), ajv.errorsText(validateProposal.errors));
  assert.equal(validateProposal({ ...proposal, extra: 1 }), false, "unknown envelope field");
  assert.equal(validateProposal({ ...proposal, type: "drop" }), false, "unknown operation");
  assert.equal(
    validateProposal({ ...proposal, payload: { path: "nodes//x", value: 1 } }),
    false,
    "bad path",
  );
});
