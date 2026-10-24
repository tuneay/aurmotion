// The calibration gate (ADR 0053 §5): a critic or judge version is admitted only when its
// pair outcomes agree with the human panel's on the golden set beyond a threshold, measured as
// Kendall τ-b over the pairs both ranked. The threshold is set at the first experiment; until
// then the gate reports τ and decides nothing. Also the self-preference measure (ADR 0053 §2):
// how much more often a judge in the author's context prefers the author's own clip than a
// judge in a fresh context does.

import type { CalibrationPair, Id, Preference } from "@atelier/types/agent";
import type { PairOutcome } from "./judge.ts";
import { kendallTau } from "./stats.ts";

/** The gate's reading. */
export interface Gate {
  /** Kendall τ-b between the human and the judge preferences over the judged pairs. */
  readonly tau: number;
  /** The share of judged pairs where the judge and the panel say the same. */
  readonly agreement: number;
  /** How many pairs both the panel and the judge answered. */
  readonly judged: number;
  /** The admission threshold on τ, or null while the first experiment has not set it. */
  readonly threshold: number | null;
  /** Whether the version passes; null while there is no threshold. */
  readonly passes: boolean | null;
}

const SCORE: Readonly<Record<Preference, number>> = { a: 1, tie: 0, b: -1 };

/** Reads the gate over `pairs` with the judge's `outcomes` by pair id. */
export function calibrationGate(
  pairs: readonly CalibrationPair[],
  outcomes: ReadonlyMap<Id, PairOutcome>,
  threshold: number | null,
): Gate {
  const human: number[] = [];
  const judge: number[] = [];
  let same = 0;
  for (const pair of pairs) {
    const outcome = outcomes.get(pair.id);
    if (pair.human === undefined || outcome === undefined) {
      continue;
    }
    human.push(SCORE[pair.human]);
    judge.push(SCORE[outcome.preferred]);
    if (pair.human === outcome.preferred) {
      same += 1;
    }
  }
  const judged = human.length;
  const tau = judged === 0 ? 0 : kendallTau(human, judge);
  return {
    tau,
    agreement: judged === 0 ? 0 : same / judged,
    judged,
    threshold,
    passes: threshold === null ? null : tau >= threshold,
  };
}

/** `P(prefers own | same context) − P(prefers own | fresh context)` over the pairs both judged;
 * `own` says which clip of a pair the author wrote. Positive means self-preference. */
export function selfPreference(
  fresh: readonly PairOutcome[],
  same: readonly PairOutcome[],
  own: (pair: Id) => Preference,
): number {
  const rate = (outcomes: readonly PairOutcome[]): number => {
    const judged = outcomes.filter((o) => own(o.pair) !== "tie");
    if (judged.length === 0) {
      return 0;
    }
    return judged.filter((o) => o.preferred === own(o.pair)).length / judged.length;
  };
  return rate(same) - rate(fresh);
}
