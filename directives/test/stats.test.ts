// Bradley–Terry, the decision rule, Kendall τ-b and the pre-written power reproduce ADR 0053's
// numbers and are deterministic under a seed.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  bradleyTerry,
  decide,
  kendallTau,
  normalQuantile,
  POWER_TABLE,
  samplesForPreference,
} from "@atelier/directives/calibration";

test("the power table of ADR 0053 §7 follows from the formula", () => {
  for (const [p, n] of POWER_TABLE) {
    assert.equal(samplesForPreference(p), n, `${p}`);
  }
  assert.ok(Math.abs(normalQuantile(0.975) - 1.959964) < 1e-5);
  assert.ok(Math.abs(normalQuantile(0.8) - 0.841621) < 1e-5);
  assert.ok(Math.abs(normalQuantile(0.01) + 2.326348) < 1e-5);
  assert.throws(() => samplesForPreference(0.5), /above 0.5/);
});

test("Bradley–Terry orders the items by their wins and is reproducible", () => {
  const items = ["champion", "challenger", "old"];
  const comparisons = [
    ...Array.from({ length: 30 }, () => ({ winner: "challenger", loser: "champion" })),
    ...Array.from({ length: 10 }, () => ({ winner: "champion", loser: "challenger" })),
    ...Array.from({ length: 20 }, () => ({ winner: "champion", loser: "old" })),
    ...Array.from({ length: 5 }, () => ({ winner: "old", loser: "champion" })),
  ];
  const strengths = bradleyTerry(items, comparisons, { seed: 7 });
  const by = new Map(strengths.map((s) => [s.item, s]));
  const champion = by.get("champion");
  const challenger = by.get("challenger");
  const old = by.get("old");
  assert.ok(champion && challenger && old);
  assert.ok(challenger.log_odds > champion.log_odds && champion.log_odds > old.log_odds);
  assert.ok(challenger.low <= challenger.log_odds && challenger.log_odds <= challenger.high);
  assert.ok(Math.abs(strengths.reduce((s, x) => s + x.log_odds, 0)) < 1e-9, "centred");
  assert.deepEqual(bradleyTerry(items, comparisons, { seed: 7 }), strengths);
  assert.notDeepEqual(bradleyTerry(items, comparisons, { seed: 8 }), strengths);
  assert.equal(decide(champion, challenger), "challenger");
  assert.equal(decide(challenger, champion), "champion");
});

test("overlapping intervals are insufficient evidence", () => {
  const items = ["a", "b"];
  const few = [
    { winner: "a", loser: "b" },
    { winner: "a", loser: "b" },
    { winner: "b", loser: "a" },
  ];
  const [a, b] = bradleyTerry(items, few, { seed: 1 });
  assert.ok(a && b);
  assert.equal(decide(a, b), "insufficient_evidence");
  assert.throws(() => bradleyTerry(items, [{ winner: "a", loser: "c" }]), /not among the items/);
});

test("Kendall τ-b is 1 for the same order, −1 for the reverse, and handles ties", () => {
  assert.equal(kendallTau([1, 2, 3, 4], [10, 20, 30, 40]), 1);
  assert.equal(kendallTau([1, 2, 3, 4], [40, 30, 20, 10]), -1);
  assert.ok(Math.abs(kendallTau([1, 2, 3, 4], [1, 3, 2, 4]) - 2 / 3) < 1e-12);
  assert.ok(Math.abs(kendallTau([1, 1, 2], [1, 2, 2])) > 0);
  assert.equal(kendallTau([], []), 0);
  assert.throws(() => kendallTau([1], [1, 2]), /same items/);
});
