// The generated agent output schema (ADR 0065) accepts atelier-perception's fixtures and rejects
// what the types forbid. The schema is the brain's formal check of a structured output;
// atelier-perception stays the real reader (ADR 0016).
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv2020 from "ajv/dist/2020.js";

const root = new URL("../", import.meta.url);
const fixtures = new URL("../../crates/atelier-perception/tests/agent/", root);
const schema = JSON.parse(await readFile(new URL("schema/agent.schema.json", root), "utf8"));
const ajv = new Ajv2020({ strict: true, allErrors: true, formats: { int64: true } });
const validateOutput = ajv.compile(schema);
const validateCritique = ajv.getSchema("#/$defs/Critique");
const validateRoutes = ajv.getSchema("#/$defs/Routes");

async function fixture(name) {
  return JSON.parse(await readFile(new URL(name, fixtures), "utf8"));
}

test("the plan and the measurement are agent outputs; the diff is critiques", async () => {
  for (const name of ["plan.json", "measurement.json"]) {
    const output = await fixture(name);
    assert.ok(validateOutput(output), `${name}: ${ajv.errorsText(validateOutput.errors)}`);
  }
  const diff = await fixture("diff.json");
  assert.equal(diff.length, 2);
  for (const critique of diff) {
    assert.ok(validateCritique(critique), ajv.errorsText(validateCritique.errors));
  }
});

test("the schema rejects what the agent types forbid", async () => {
  const { motion_spec: spec } = await fixture("plan.json");
  const critique = (await fixture("diff.json"))[0];
  const cases = [
    ["unknown field", { motion_spec: { ...spec, extra: 1 } }],
    ["missing author", { motion_spec: { ...spec, by: undefined } }],
    [
      "null where a field is absent",
      { motion_spec: { ...spec, events: [{ ...spec.events[0], cause: null }] } },
    ],
    ["unknown kind", { motion_spec: { ...spec, kind: "guess" } }],
    ["two outputs in one", { motion_spec: spec, claim: {} }],
    ["bad actor id", { motion_spec: { ...spec, by: "Director 3" } }],
  ];
  for (const [what, bad] of cases) {
    assert.equal(validateOutput(JSON.parse(JSON.stringify(bad))), false, what);
  }
  assert.equal(
    validateCritique({ ...critique, rule: "hrk-01" }),
    false,
    "a rule code is upper case",
  );
  assert.ok(validateCritique({ ...critique, rule: "HRK-01" }), "a research code");
  assert.equal(validateCritique({ ...critique, level: "fatal" }), false, "unknown level");
});

test("routes carry the brief's hash and each route's typicality", () => {
  const route = (id, typicality) => ({
    id,
    premise: "p",
    metaphor: "m",
    narrative_contract: "n",
    typicality,
    why: "w",
  });
  const routes = { brief: "0".repeat(64), routes: [route("a", "low"), route("b", "mid")] };
  assert.ok(validateRoutes(routes), ajv.errorsText(validateRoutes.errors));
  assert.equal(validateRoutes({ ...routes, brief: "abc" }), false, "a hash is 64 hex digits");
  assert.equal(
    validateRoutes({ ...routes, routes: [route("a", "unlikely")] }),
    false,
    "typicality is low, mid or high",
  );
});

test("the brain's outputs are agent outputs: shot list, look, submission, swap answer", async () => {
  for (const name of ["shot-list.json", "look.json", "submission.json", "swap-answer.json"]) {
    const output = await fixture(name);
    assert.ok(validateOutput(output), `${name}: ${ajv.errorsText(validateOutput.errors)}`);
  }
  const { shot_list: list } = await fixture("shot-list.json");
  const shot = list.shots[1];
  assert.equal(
    validateOutput({ shot_list: { ...list, shots: [{ ...shot, duration: 8 }] } }),
    false,
    "a duration is a time, not a bare number",
  );
  const { look } = await fixture("look.json");
  assert.equal(
    validateOutput({ look: { ...look, curves: ["Spring Smooth"] } }),
    false,
    "a curve is named by a token id",
  );
  const { swap_answer: answer } = await fixture("swap-answer.json");
  assert.equal(
    validateOutput({ swap_answer: { ...answer, still_true: "no" } }),
    false,
    "the swap answer is a boolean",
  );
});
