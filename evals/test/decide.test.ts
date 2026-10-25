// The decisions: the tournament's interval resamples clusters and is reproducible; the
// calibration gate admits a judge that agrees with the panel as its members do and refuses one
// that follows the position; the champion changes only when every condition of the rule holds.
import assert from "node:assert/strict";
import { test } from "node:test";
import type { PairOutcome } from "@atelier/directives/calibration";
import type { Id, Preference } from "@atelier/types/agent";
import {
  type ArmResult,
  crown,
  decideChampion,
  gate,
  majority,
  signTest,
  type Tournament,
  tournament,
  verdict,
} from "./helpers.ts";

const results = (wins: number, losses: number, clusters: number): ArmResult[] => {
  const out: ArmResult[] = [];
  for (let c = 0; c < clusters; c += 1) {
    for (let k = 0; k < wins; k += 1) {
      out.push({ winner: "B", loser: "A", cluster: `c${c}`, judge: `j${k}` });
    }
    for (let k = 0; k < losses; k += 1) {
      out.push({ winner: "A", loser: "B", cluster: `c${c}`, judge: `k${k}` });
    }
  }
  return out;
};

test("the tournament is reproducible under its seed and centred", () => {
  const rs = results(4, 2, 20);
  const a = tournament(["A", "B"], rs, 0, { seed: 3, resamples: 300 });
  const b = tournament(["A", "B"], rs, 0, { seed: 3, resamples: 300 });
  assert.deepEqual(a, b);
  const [sa, sb] = a.strengths;
  assert.ok(sa !== undefined && sb !== undefined);
  assert.ok(Math.abs(sa.log_odds + sb.log_odds) < 1e-9);
  assert.ok(sb.log_odds > 0);
});

test("a cluster's answers move together: its interval is wider than if they were independent", () => {
  // 32 clusters of 6 identical answers each, 20 for B and 12 for A.
  const clustered: ArmResult[] = [];
  for (let c = 0; c < 32; c += 1) {
    for (let j = 0; j < 6; j += 1) {
      clustered.push(
        c < 20
          ? { winner: "B", loser: "A", cluster: `c${c}`, judge: `j${j}` }
          : { winner: "A", loser: "B", cluster: `c${c}`, judge: `j${j}` },
      );
    }
  }
  const independent = clustered.map((r, i) => ({ ...r, cluster: `i${i}` }));
  const width = (t: Tournament) => (t.strengths[1]?.high ?? 0) - (t.strengths[1]?.low ?? 0);
  const tc = tournament(["A", "B"], clustered, 0, { seed: 5, resamples: 400 });
  const ti = tournament(["A", "B"], independent, 0, { seed: 5, resamples: 400 });
  assert.ok(width(tc) > 2 * width(ti), `${width(tc)} against ${width(ti)}`);
  assert.equal(verdict(ti, "A", "B"), "challenger");
  assert.equal(verdict(tc, "A", "B"), "insufficient_evidence");
});

test("the gate admits an aligned judge and refuses a position-led one", () => {
  // 30 pairs; the truth alternates a, b, a…; three panelists each miss a different few.
  const truth = (i: number): Preference => (i % 2 === 0 ? "a" : "b");
  const other = (p: Preference): Preference => (p === "a" ? "b" : "a");
  const panel = new Map<Id, Map<string, Preference>>();
  for (let i = 0; i < 30; i += 1) {
    panel.set(
      `p${i}`,
      new Map([
        ["h1", i % 7 === 0 ? other(truth(i)) : truth(i)],
        ["h2", i % 5 === 1 ? other(truth(i)) : truth(i)],
        ["h3", i % 6 === 2 ? other(truth(i)) : truth(i)],
      ]),
    );
  }
  const as = (pick: (i: number) => { preferred: Preference; flipped: boolean }) =>
    new Map<Id, PairOutcome>(
      Array.from({ length: 30 }, (_, i) => [`p${i}`, { pair: `p${i}`, ...pick(i) }] as const),
    );
  const aligned = gate(
    panel,
    as((i) => ({ preferred: i % 9 === 4 ? other(truth(i)) : truth(i), flipped: false })),
    {
      seed: 1,
      permutations: 500,
    },
  );
  assert.equal(aligned.passes, true);
  assert.ok(aligned.judge_tau >= aligned.floor && aligned.p < 0.05);
  const position = gate(
    panel,
    as(() => ({ preferred: "tie", flipped: true })),
    {
      seed: 1,
      permutations: 500,
    },
  );
  assert.equal(position.passes, false);
  assert.equal(position.flip_rate, 1);
  const two = new Map([...panel].map(([k, v]) => [k, new Map([...v].slice(0, 2))]));
  assert.equal(
    gate(
      two,
      as((i) => ({ preferred: truth(i), flipped: false })),
      { seed: 1, permutations: 10 },
    ).passes,
    null,
  );
  assert.equal(majority(["a", "b"]), "tie");
  assert.equal(majority(["a", "a", "b"]), "a");
});

const won = (): Tournament =>
  tournament(["A", "B"], results(5, 1, 30), 0, { seed: 9, resamples: 300 });

test("the champion changes only when the tournament, L1, data and feasibility all agree", () => {
  const base = {
    tournament: won(),
    champion: "A",
    challenger: "B",
    l1: {
      champion: { films: 32, errors: { "TYP-01": 2 } },
      challenger: { films: 32, errors: { "TYP-01": 1 } },
    },
    fabricated: 0,
    substitutions: 0,
  };
  const crowned = decideChampion(base);
  assert.equal(crowned.outcome, "challenger");
  assert.equal(crowned.champion, "B");
  const regress = decideChampion({
    ...base,
    l1: { champion: base.l1.champion, challenger: { films: 32, errors: { "GRS-12": 1 } } },
  });
  assert.equal(regress.outcome, "champion");
  assert.match(regress.reasons.join(";"), /GRS-12/);
  assert.equal(decideChampion({ ...base, fabricated: 1 }).outcome, "champion");
  assert.equal(decideChampion({ ...base, substitutions: null }).outcome, "champion");
  const even = tournament(["A", "B"], results(3, 3, 30), 0, { seed: 9, resamples: 300 });
  assert.equal(decideChampion({ ...base, tournament: even }).outcome, "insufficient_evidence");
  // Three clusters all won: the bootstrap has no width, the sign test (p 0.25) refuses to crown.
  const three = tournament(["A", "B"], results(1, 0, 3), 0, { seed: 9, resamples: 300 });
  assert.equal(three.strengths[1]?.low, three.strengths[1]?.high);
  assert.equal(three.sign_p, 0.25);
  const few = decideChampion({ ...base, tournament: three });
  assert.equal(few.outcome, "insufficient_evidence");
  assert.match(few.reasons.join(";"), /too few clusters/);
  assert.equal(signTest(6, 6), 0.03125);
  assert.equal(signTest(16, 32), 1);
  const history = [{ champion: "A", commit: "019e723", since: "2026-10-25", by: "the first" }];
  assert.equal(crown(history, regress, { commit: "x", date: "d", evidence: "e" }), history);
  assert.equal(crown(history, crowned, { commit: "x", date: "d", evidence: "e" }).length, 2);
});
