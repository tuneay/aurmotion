// The judge protocol: a judge never learns which arm is which; every pair is asked in both orders,
// in two rounds; a ballot carries nothing of the author; answers map back through the key; two
// orders that disagree are a tie; the run is the same under the same seed.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import type { MotionSpec, Verdict } from "@atelier/types/agent";
import {
  type AbPlan,
  armResults,
  ballot,
  type Comparison,
  canonical,
  filmAt,
  type Judge,
  judgeView,
  outcomes,
  plan,
  REPO_ROOT,
  readBallot,
  sha256,
  sheetFrames,
} from "./helpers.ts";

const measurement: MotionSpec = {
  kind: "measurement",
  shot: "s1",
  by: "atelier-perception@0",
  events: [],
  relations: [],
  critiques: [],
};

const comparisons: Comparison[] = Array.from({ length: 6 }, (_, i) => ({
  id: `brief${i}/seed1`,
  brief: `Brief ${i}`,
  cluster: `brief${i}/seed1`,
  entrants: [
    {
      arm: "champion-v1",
      view: { clip: sha256(`v1-${i}`), contact_sheet: sha256(`s1-${i}`), telemetry: measurement },
      author: "director@1",
      script: "export default script(…)",
    },
    {
      arm: "challenger-v2",
      view: { clip: sha256(`v2-${i}`), contact_sheet: sha256(`s2-${i}`), telemetry: measurement },
      author: "director@2",
      script: "export default script(…)",
    },
  ],
}));
const judges: Judge[] = [
  { id: "opus", kind: "model", model: "claude-opus-5-5" },
  { id: "other", kind: "model", model: "other-tbd" },
  { id: "founder", kind: "human" },
];

test("pair ids are opaque and a/b is drawn per pair, so neither names an arm", () => {
  const session = plan(comparisons, judges, 7);
  const asA = session.pairs.filter((p) => p.a.arm === "champion-v1").length;
  assert.ok(asA > 0 && asA < session.pairs.length, "the champion is sometimes a, sometimes b");
  for (const p of session.pairs) {
    assert.match(p.pair, /^p-[0-9a-f]{12}$/);
    assert.ok(!p.pair.includes("brief") && !p.pair.includes("v1") && !p.pair.includes("v2"));
  }
});

test("every judge asks every pair once in each order, the two orders in different rounds", () => {
  const session = plan(comparisons, judges, 7);
  assert.equal(session.asks.length, comparisons.length * judges.length * 2);
  for (const j of judges) {
    const mine = session.asks.filter((a) => a.judge === j.id);
    for (const p of session.pairs) {
      const both = mine.filter((a) => a.pair === p.pair);
      assert.deepEqual(both.map((a) => a.order).sort(), ["ab", "ba"]);
      assert.deepEqual(both.map((a) => a.round).sort(), [1, 2]);
    }
    const rounds = mine.map((a) => a.round);
    assert.deepEqual(rounds, [...rounds].sort(), `${j.id}: round 1 is asked before round 2`);
  }
  assert.equal(new Set(session.asks.map((a) => a.ask)).size, session.asks.length);
});

test("the same seed gives the same session; another seed another", () => {
  assert.equal(canonical(plan(comparisons, judges, 7)), canonical(plan(comparisons, judges, 7)));
  assert.notEqual(canonical(plan(comparisons, judges, 7)), canonical(plan(comparisons, judges, 8)));
});

test("a ballot and a judge's view carry nothing of the author or the arm", () => {
  const session = plan(comparisons, judges, 7);
  const text = JSON.stringify(ballot(session, "founder"));
  for (const word of ["champion", "challenger", "director@", "script(", "v1", "v2", "brief0/"]) {
    assert.ok(!text.includes(word), `the ballot says ${word}`);
  }
  const ask = session.asks.find((a) => a.judge === "opus");
  assert.ok(ask !== undefined);
  const view = JSON.stringify(judgeView(session, ask));
  assert.ok(!view.includes("champion") && !view.includes("director@"));
});

test("a filled ballot maps first and second back to a and b through the order", () => {
  const session = plan(comparisons, judges, 7);
  const empty = ballot(session, "founder");
  const filled = {
    ...empty,
    items: empty.items.map((i) => ({ ...i, preferred: "first" as const })),
  };
  const verdicts = readBallot(session, filled, "panel@1");
  for (const v of verdicts) {
    assert.equal(v.preferred, v.order === "ab" ? "a" : "b", "first is a in ab and b in ba");
  }
  // Always preferring the first clip is a pure position effect: both orders disagree, every
  // pair is a tie and no arm wins anything.
  const byJudge = outcomes(verdicts);
  const list = byJudge.get("human-founder") ?? [];
  assert.ok(list.every((o) => o.flipped && o.preferred === "tie"));
  const { results, ties } = armResults(session, byJudge, comparisons);
  assert.equal(results.length, 0);
  assert.equal(ties, comparisons.length);
  const unanswered = {
    ...empty,
    items: empty.items.map((i, k) => (k === 0 ? i : { ...i, preferred: "tie" as const })),
  };
  assert.throws(() => readBallot(session, unanswered, "panel@1"), /unanswered/);
});

test("consistent answers become results for the arm that won, with its cluster", () => {
  const session = plan(comparisons, judges, 7);
  const verdicts: Verdict[] = session.asks
    .filter((a) => a.judge === "opus")
    .map((a) => {
      const p = session.pairs.find((x) => x.pair === a.pair);
      const v2IsA = p?.a.arm === "challenger-v2";
      return {
        by: "judge@1",
        model: "claude-opus-5-5",
        pair: a.pair,
        order: a.order,
        preferred: v2IsA ? "a" : "b",
        dimensions: [],
      };
    });
  const { results, ties } = armResults(session, outcomes(verdicts), comparisons);
  assert.equal(ties, 0);
  assert.equal(results.length, comparisons.length);
  assert.ok(results.every((r) => r.winner === "challenger-v2" && r.cluster.endsWith("/seed1")));
  const twice = [...verdicts, ...verdicts.slice(0, 1)];
  assert.throws(() => outcomes(twice), /twice/);
});

test("a contact sheet holds both sides of every cut and every motion's start, middle and end", () => {
  const film = filmAt("golden/0007-launch-titles");
  const frames = sheetFrames(film);
  assert.deepEqual(frames.slice(0, 3), [0, 8, 16], "the first entrance: start, middle, end");
  // 0007's cuts at 57 and 191: the frame before each and the frame on it.
  for (const f of [56, 57, 190, 191, 305]) {
    assert.ok(frames.includes(f), `frame ${f}`);
  }
  assert.ok(frames.every((f, i) => i === 0 || f > (frames[i - 1] ?? -1)));
});

test("the plan's dry run reads its recorded verdicts the way a real run will", () => {
  const recorded = JSON.parse(
    readFileSync(join(REPO_ROOT, "evals/fixtures/judging/dry-run.json"), "utf8"),
  ) as { verdicts: Verdict[]; ballots: unknown[] };
  const plan = JSON.parse(
    readFileSync(join(REPO_ROOT, "evals/plans/ab-v1-v2.json"), "utf8"),
  ) as AbPlan;
  const models = plan.judges.filter((j) => j.kind === "model").length;
  const humans = plan.judges.filter((j) => j.kind === "human").length;
  const pairs = plan.briefs.filter((b) => b.ready).length * plan.seeds.length;
  assert.equal(recorded.verdicts.length, models * pairs * 2);
  assert.equal(recorded.ballots.length, humans);
});
