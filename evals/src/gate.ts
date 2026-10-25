// The calibration gate v1 (ADR 0053 §5, ADR 0103 §5): a judge is admitted when it agrees with the
// human panel as well as the panel's own members agree with each other, and its agreement is not
// chance. Both halves are measured against the same reference: for each panelist i, the majority
// of the other panelists. The threshold is therefore not a number chosen in advance but the
// weakest panelist's agreement on the same pairs; the significance is a seeded permutation test,
// one-sided at α = 0.05 (ADR 0053 §7's α).
//
// Agreement is Kendall's τ-b over the pairs, each preference scored a = 1, tie = 0, b = −1, as
// `directives/calibration`'s `calibrationGate` reads it.

import { kendallTau, type PairOutcome } from "@atelier/directives/calibration";
import type { Id, Preference } from "@atelier/types/agent";
import { mulberry32, shuffle } from "./random.ts";

const SCORE: Readonly<Record<Preference, number>> = { a: 1, tie: 0, b: -1 };

/** α of the permutation test, one-sided (ADR 0053 §7). */
export const ALPHA = 0.05;

/** The panel's votes: pair → panelist → preference. */
export type Panel = ReadonlyMap<Id, ReadonlyMap<string, Preference>>;

/** The majority of `votes`, or a tie when there is no strict majority. */
export function majority(votes: readonly Preference[]): Preference {
  const a = votes.filter((v) => v === "a").length;
  const b = votes.filter((v) => v === "b").length;
  return a > b ? "a" : b > a ? "b" : "tie";
}

/** The gate's reading. */
export interface GateReading {
  readonly pairs: number;
  readonly panelists: readonly string[];
  /** Each panelist's τ against the majority of the others. */
  readonly panelist_tau: Readonly<Record<string, number>>;
  /** The floor: the weakest panelist's τ. */
  readonly floor: number;
  /** The judge's τ against each leave-one-out majority, averaged. */
  readonly judge_tau: number;
  /** One-sided permutation p of the judge's τ against the full panel's majority. */
  readonly p: number;
  /** The share of pairs whose answer flipped with the order (reported, not gated: a flip is a
   * tie, and ties already lower τ). */
  readonly flip_rate: number;
  /** null when the panel has fewer than three members: the floor needs a majority of two. */
  readonly passes: boolean | null;
}

/** Reads the gate for `judge`'s outcomes over the pairs the panel ranked. */
export function gate(
  panel: Panel,
  judge: ReadonlyMap<Id, PairOutcome>,
  options: { readonly seed: number; readonly permutations: number },
): GateReading {
  const pairs = [...panel.keys()].filter((p) => judge.has(p)).sort();
  const panelists = [...new Set(pairs.flatMap((p) => [...(panel.get(p)?.keys() ?? [])]))].sort();
  const vote = (p: Id, who: string): Preference => panel.get(p)?.get(who) ?? "tie";
  const others = (p: Id, who: string): Preference =>
    majority(panelists.filter((x) => x !== who).map((x) => vote(p, x)));
  const judged = (p: Id): Preference => judge.get(p)?.preferred ?? "tie";
  const tau = (x: readonly Preference[], y: readonly Preference[]) =>
    kendallTau(
      x.map((v) => SCORE[v]),
      y.map((v) => SCORE[v]),
    );
  const panelist_tau: Record<string, number> = {};
  let judgeSum = 0;
  for (const who of panelists) {
    const reference = pairs.map((p) => others(p, who));
    panelist_tau[who] = tau(
      pairs.map((p) => vote(p, who)),
      reference,
    );
    judgeSum += tau(pairs.map(judged), reference);
  }
  const floor = panelists.length === 0 ? 0 : Math.min(...Object.values(panelist_tau));
  const judge_tau = panelists.length === 0 ? 0 : judgeSum / panelists.length;
  // The permutation test: how often a judge whose answers are shuffled over the pairs agrees
  // with the full panel's majority as well as this judge does.
  const full = pairs.map((p) => majority(panelists.map((x) => vote(p, x))));
  const observed = tau(pairs.map(judged), full);
  const random = mulberry32(options.seed);
  let atLeast = 0;
  for (let k = 0; k < options.permutations; k += 1) {
    if (tau(shuffle(pairs.map(judged), random), full) >= observed) {
      atLeast += 1;
    }
  }
  const p = (atLeast + 1) / (options.permutations + 1);
  const outcomes = pairs.map((x) => judge.get(x));
  const flips = outcomes.filter((o) => o?.flipped === true).length;
  return {
    pairs: pairs.length,
    panelists,
    panelist_tau,
    floor,
    judge_tau,
    p,
    flip_rate: pairs.length === 0 ? 0 : flips / pairs.length,
    passes: panelists.length < 3 ? null : judge_tau >= floor && p < ALPHA,
  };
}
