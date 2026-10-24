// The calibration harness: candidates come from the catalog deterministically and are pending
// until written; the judge's view carries nothing of the author; both orders must agree; the
// gate reads τ and agreement against the panel and decides only with a threshold.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import {
  type Catalog,
  type ClipPackage,
  calibrationGate,
  crossFamily,
  flipRate,
  libraryCandidates,
  MOMENTS,
  ORDERS,
  outcome,
  type PairOutcome,
  plan,
  ready,
  selfPreference,
  TARGET,
  view,
} from "@atelier/directives/calibration";
import type { CalibrationPair, MotionSpec, Verdict } from "@atelier/types/agent";

const catalog = JSON.parse(
  await readFile(new URL("../../references/catalog.json", import.meta.url), "utf8"),
) as Catalog;

const measurement: MotionSpec = {
  kind: "measurement",
  shot: "s1",
  by: "atelier-perception@0",
  events: [],
  relations: [],
  critiques: [],
};

const clip = (author: string): ClipPackage => ({
  view: { contact_sheet: "a".repeat(64), clip: "b".repeat(64), telemetry: measurement },
  author,
  script: "export default script(…)",
  prompt: "the prompt",
  rationale: "the author's reasons",
});

const pair: CalibrationPair = {
  id: "own_opening_1",
  origin: "own",
  moment: "opening",
  brief: "Açılış: tek cümle, tek odak",
  a: {
    source: { own: { document: "c".repeat(64), render: "d".repeat(64) } },
    start_ms: 0,
    end_ms: 2500,
  },
  b: {
    source: { own: { document: "e".repeat(64), render: "f".repeat(64) } },
    start_ms: 0,
    end_ms: 2500,
  },
  human: "a",
  status: "ready",
};

test("library candidates come from the catalog, in order, pending", () => {
  const candidates = libraryCandidates(catalog);
  const a = catalog.references.filter((r) => r.quality_tier === "A").length;
  const lower = catalog.references.length - a;
  assert.equal(candidates.length, MOMENTS.length * a * lower);
  assert.equal(candidates[0]?.id, "lib_opening_0001_0002");
  assert.deepEqual(
    candidates.map((c) => c.moment),
    MOMENTS.flatMap((m) => Array.from({ length: a * lower }, () => m)),
  );
  for (const c of candidates) {
    assert.equal(c.status, "pending");
    assert.equal(ready(c), false);
    assert.equal(c.brief, undefined);
  }
  assert.deepEqual(libraryCandidates(catalog), candidates);
});

test("the plan takes ready pairs up to the targets and reports the shortfall", () => {
  const written: CalibrationPair[] = libraryCandidates(catalog)
    .slice(0, 3)
    .map((c) => ({
      ...c,
      brief: "Açılış",
      a: { ...c.a, end_ms: 3000 },
      b: { ...c.b, end_ms: 3000 },
      status: "ready",
    }));
  const planned = plan([...written, ...libraryCandidates(catalog).slice(3)], [pair]);
  assert.equal(planned.pairs.length, 4);
  assert.deepEqual(planned.shortfall, { library: TARGET.library - 3, own: TARGET.own - 1 });
  assert.equal(TARGET.library + TARGET.own, 50);
});

test("the judge's view has the brief and the renders, nothing of the author", () => {
  const pkg = { pair, a: clip("director@3"), b: clip("claude-motion") };
  const ab = view(pkg, "ab");
  const ba = view(pkg, "ba");
  assert.deepEqual(ORDERS, ["ab", "ba"]);
  assert.equal(ab.first, pkg.a.view);
  assert.equal(ba.first, pkg.b.view);
  const text = JSON.stringify(ab);
  for (const secret of [
    "director@3",
    "claude-motion",
    "script(",
    "the prompt",
    "reasons",
    "human",
  ]) {
    assert.equal(text.includes(secret), false, secret);
  }
  assert.deepEqual(Object.keys(ab).sort(), ["brief", "first", "order", "pair", "second"]);
  const plan: MotionSpec = { ...measurement, kind: "plan", by: "director@3" };
  const leaky = { ...pkg, a: { ...pkg.a, view: { ...pkg.a.view, telemetry: plan } } };
  assert.throws(() => view(leaky, "ab"), /telemetry is a plan/);
  const { brief: _brief, ...unwritten } = pair;
  assert.throws(() => view({ ...pkg, pair: unwritten }, "ab"), /no brief/);
});

test("two orders agree or the pair is a tie", () => {
  const verdict = (
    order: "ab" | "ba",
    preferred: "a" | "b" | "tie",
    model = "claude-opus-5-5",
  ): Verdict => ({
    pair: pair.id,
    order,
    preferred,
    dimensions: [],
    by: "judge@1",
    model,
  });
  assert.deepEqual(outcome(verdict("ab", "a"), verdict("ba", "a")), {
    pair: pair.id,
    preferred: "a",
    flipped: false,
  });
  assert.deepEqual(outcome(verdict("ab", "a"), verdict("ba", "b")), {
    pair: pair.id,
    preferred: "tie",
    flipped: true,
  });
  assert.deepEqual(outcome(verdict("ab", "a"), verdict("ba", "tie")), {
    pair: pair.id,
    preferred: "tie",
    flipped: true,
  });
  assert.throws(() => outcome(verdict("ab", "a"), verdict("ab", "a")), /not the two orders/);
  assert.equal(
    flipRate([
      { pair: "p1", preferred: "a", flipped: false },
      { pair: "p2", preferred: "tie", flipped: true },
    ]),
    0.5,
  );
  assert.equal(crossFamily([verdict("ab", "a"), verdict("ba", "a")]), false);
  assert.equal(crossFamily([verdict("ab", "a"), verdict("ba", "a", "gemini-3-pro")]), true);
});

test("the gate reads agreement with the panel and decides only with a threshold", () => {
  const pairs: CalibrationPair[] = [
    { ...pair, id: "p1", human: "a" },
    { ...pair, id: "p2", human: "b" },
    { ...pair, id: "p3", human: "tie" },
    { ...pair, id: "p4", human: "a" },
    { ...pair, id: "p5", human: "a", status: "pending" },
  ];
  const outcomes = new Map<string, PairOutcome>([
    ["p1", { pair: "p1", preferred: "a", flipped: false }],
    ["p2", { pair: "p2", preferred: "b", flipped: false }],
    ["p3", { pair: "p3", preferred: "tie", flipped: true }],
    ["p4", { pair: "p4", preferred: "b", flipped: false }],
  ]);
  const open = calibrationGate(pairs, outcomes, null);
  assert.equal(open.judged, 4);
  assert.equal(open.agreement, 0.75);
  assert.ok(open.tau > 0 && open.tau < 1);
  assert.equal(open.passes, null);
  assert.equal(calibrationGate(pairs, outcomes, 0.5).passes, open.tau >= 0.5);
  assert.equal(calibrationGate(pairs, outcomes, 0.99).passes, false);
  const perfect = calibrationGate(
    pairs,
    new Map(pairs.map((p) => [p.id, { pair: p.id, preferred: p.human ?? "tie", flipped: false }])),
    0.9,
  );
  assert.equal(perfect.tau, 1);
  assert.equal(perfect.passes, true);
});

test("self-preference is the gap between the author's context and a fresh one", () => {
  const own = (id: string) => (id === "p3" ? "tie" : "a");
  const fresh: PairOutcome[] = [
    { pair: "p1", preferred: "a", flipped: false },
    { pair: "p2", preferred: "b", flipped: false },
    { pair: "p3", preferred: "a", flipped: false },
  ];
  const same: PairOutcome[] = [
    { pair: "p1", preferred: "a", flipped: false },
    { pair: "p2", preferred: "a", flipped: false },
    { pair: "p3", preferred: "a", flipped: false },
  ];
  assert.equal(selfPreference(fresh, same, own), 0.5);
  assert.equal(selfPreference(fresh, fresh, own), 0);
});
