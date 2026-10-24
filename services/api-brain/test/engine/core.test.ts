// The engine core in the brain is the engine's own accept pipeline (ADR 0074): the five committed
// example batches give the golden documents bit for bit and 04's committed rejection exactly, as
// `atelier-doc-apply` does natively (ADR 0059). Needs `build:engine`.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { Op, Proposal } from "@atelier/types";
import { Core } from "../../src/engine/core.ts";

const root = new URL("../../../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
const core = Core.load();

const ENVELOPE = {
  op_id: "0192e4c8-0000-7000-8000-000000000001",
  document_id: "0192e4c8-0000-7000-8000-00000000d0c0",
  branch_id: "0192e4c8-0000-7000-8000-0000000b0001",
  parent_seq: 0,
  actor: { kind: "user", id: "user_1" },
  hlc: { ms: 1761264000000, counter: 0 },
  schema_ver: 1,
} as const;

function proposal(name: string): Proposal {
  const op = JSON.parse(read(`packages/sdk/examples/out/${name}.batch.json`)) as Op;
  return { ...ENVELOPE, ...op } as Proposal;
}

test("the committed batches build the golden documents bit for bit", () => {
  for (const name of [
    "01-tek-baslik",
    "02-kart-basliktan-sonra",
    "03-m2-0001-54-67",
    "05-elle-sabitleme",
  ]) {
    const outcome = core.birth(proposal(name));
    assert.ok("accepted" in outcome, name);
    assert.equal(
      outcome.accepted.canonical,
      read(`crates/atelier-doc/tests/golden/${name}.canonical.json`),
      name,
    );
  }
});

test("04's outcome is the committed rejection, as the native binary wrote it", () => {
  const outcome = core.birth(proposal("04-celiski"));
  const committed = JSON.parse(read("packages/sdk/examples/out/04-celiski.rejection.json"));
  assert.deepEqual(outcome, committed);
});

test("a birth takes milliseconds in the brain", () => {
  const p = proposal("03-m2-0001-54-67");
  core.birth(p);
  const started = performance.now();
  for (let i = 0; i < 10; i += 1) {
    core.birth(p);
  }
  const each = (performance.now() - started) / 10;
  assert.ok(each < 100, `${each.toFixed(1)} ms per birth of 03`);
});

test("agent outputs are read with their Rust type and gate", () => {
  const fixture = (name: string) =>
    JSON.parse(read(`crates/atelier-perception/tests/agent/${name}`)) as Parameters<
      Core["check"]
    >[0];
  for (const name of [
    "plan.json",
    "shot-list.json",
    "look.json",
    "submission.json",
    "swap-answer.json",
  ]) {
    assert.ok("ok" in core.check(fixture(name)), name);
  }
  const bad = core.check({ swap_answer: { still_true: true, because: "" } });
  assert.ok(
    "invalid" in bad,
    "an empty reason breaks the Description grammar the schema cannot say",
  );
});

test("a string hashes as a value, not as JSON text", () => {
  const a = core.hash("Dokunulmayan piksel değişmez");
  assert.match(a, /^[0-9a-f]{64}$/);
  assert.notEqual(a, core.hash("Dokunulmayan piksel değişir"));
  assert.equal(core.hash({ b: 1, a: "ş" }), core.hash({ a: "ş", b: 1 }));
});
