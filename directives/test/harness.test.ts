// The directive CI on the five briefs with the fixture author (the committed example scripts)
// and a fixture applier that answers from the committed batches and 04's committed rejection:
// every brief is met; a wrong script is reported with its rejection on its lines; the ratchet
// reads two reports; a type error comes back as a diagnostic.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import {
  type Applier,
  BRIEFS,
  type Brief,
  EXAMPLE_ENVELOPE,
  evaluate,
  loadSet,
  type Outcome,
  type Report,
  ratchet,
  typecheck,
} from "@atelier/directives/ci";
import type { Proposal } from "@atelier/types";

const examples = new URL("../../packages/sdk/examples/", import.meta.url);
const scriptOf = (example: string) => fileURLToPath(new URL(`${example}.ts`, examples));
const exampleAuthor = async (brief: Brief) => scriptOf(brief.example);

/** Answers as the engine would for the committed batches (ADR 0059's Rust half proves them). */
async function fixtureApplier(): Promise<Applier> {
  const known = new Map<string, Outcome>();
  const rejection = JSON.parse(
    await readFile(new URL("out/04-celiski.rejection.json", examples), "utf8"),
  ) as Outcome;
  for (const brief of BRIEFS) {
    const batch = await readFile(new URL(`out/${brief.example}.batch.json`, examples), "utf8");
    const outcome: Outcome =
      "accepted" in brief.expect
        ? { accepted: { canonical: "", hash: brief.expect.accepted.hash } }
        : rejection;
    known.set(batch, outcome);
  }
  return async (p: Proposal) => {
    assert.equal(p.op_id, EXAMPLE_ENVELOPE.op_id);
    const op = { type: p.type, payload: p.payload };
    const outcome = known.get(`${JSON.stringify(op, null, 2)}\n`);
    if (outcome === undefined) {
      throw new Error("the fixture applier only knows the committed batches");
    }
    return outcome;
  };
}

const set = await loadSet(new URL("../fixtures/set-ok/", import.meta.url));

test("the example scripts meet every brief", async () => {
  const report = await evaluate(set, BRIEFS, exampleAuthor, await fixtureApplier(), {
    typecheck: false,
  });
  assert.equal(report.set, set.hash);
  assert.equal(report.met, 5);
  assert.deepEqual(
    report.results.map((r) => [r.example, r.met, r.compiled, r.diagnostics.length]),
    BRIEFS.map((b) => [b.example, true, true, 0]),
  );
  const conflict = report.results[3];
  assert.ok(conflict !== undefined && conflict.explained !== undefined);
  assert.match(conflict.explained, /rejected: infeasible/);
  assert.match(conflict.explained, /04-celiski\.ts:\d+:\d+/);
  assert.equal(conflict.detail, "rejected infeasible, 200 ms short, as expected");
});

test("a wrong script is reported against the brief's expectation", async () => {
  const swapped = async (brief: Brief) =>
    scriptOf(brief.example === "02-kart-basliktan-sonra" ? "04-celiski" : brief.example);
  const report = await evaluate(set, BRIEFS, swapped, await fixtureApplier(), {
    typecheck: false,
  });
  assert.equal(report.met, 4);
  const second = report.results[1];
  assert.ok(second !== undefined);
  assert.equal(second.met, false);
  assert.equal(second.detail, "rejected (infeasible); expected the golden document");
  assert.ok(second.explained?.includes("timing:s2"));
});

test("a script that does not compile is a result, not a crash", async () => {
  const missing = async () => fileURLToPath(new URL("../fixtures/missing.ts", import.meta.url));
  const report = await evaluate(set, BRIEFS.slice(0, 1), missing, await fixtureApplier(), {
    typecheck: false,
  });
  const only = report.results[0];
  assert.ok(only !== undefined);
  assert.equal(only.compiled, false);
  assert.match(only.detail, /^compile: /);
});

test("the ratchet reads improvement, tie and regression", () => {
  const report = (met: readonly boolean[], match: "golden" | "accepted" = "golden"): Report => ({
    set: "x",
    match,
    results: met.map((m, i) => ({
      example: `0${i + 1}`,
      script: "",
      diagnostics: [],
      compiled: true,
      met: m,
      detail: "",
    })),
    met: met.filter(Boolean).length,
    total: met.length,
  });
  const champion = report([true, true, false]);
  assert.deepEqual(ratchet(champion, report([true, true, true])), {
    verdict: "improved",
    regressions: [],
    improvements: ["03"],
  });
  assert.deepEqual(ratchet(champion, report([true, true, false])), {
    verdict: "tied",
    regressions: [],
    improvements: [],
  });
  assert.deepEqual(ratchet(champion, report([true, false, true])), {
    verdict: "regressed",
    regressions: ["02"],
    improvements: ["03"],
  });
  assert.throws(() => ratchet(champion, report([true, true, true], "accepted")), /do not compare/);
});

test("a model author's acceptance counts in the accepted measure, not in the golden one", async () => {
  // The fixture applier answers 01 with its golden hash; an acceptance with another hash is
  // what a model author writing from the brief gets.
  const applier = await fixtureApplier();
  const otherHash: Applier = async (p) => {
    const outcome = await applier(p);
    return "accepted" in outcome ? { accepted: { canonical: "", hash: "f".repeat(64) } } : outcome;
  };
  const golden = await evaluate(set, BRIEFS, exampleAuthor, otherHash, { typecheck: false });
  const accepted = await evaluate(set, BRIEFS, exampleAuthor, otherHash, {
    typecheck: false,
    match: "accepted",
  });
  assert.equal(golden.met, 1, "only 04's rejection meets its expectation");
  assert.equal(accepted.met, 5);
  assert.equal(accepted.match, "accepted");
  assert.equal(accepted.results[0]?.detail, "accepted ffffffff");
});

test("a type error comes back as a line and a message", () => {
  const diagnostics = typecheck(
    fileURLToPath(new URL("../fixtures/wrong-type.ts", import.meta.url)),
  );
  assert.equal(diagnostics.length, 1);
  const only = diagnostics[0];
  assert.ok(only !== undefined);
  assert.equal(only.line, 32);
  assert.match(only.message, /because/);
  assert.deepEqual(typecheck(scriptOf("01-tek-baslik")), []);
});
