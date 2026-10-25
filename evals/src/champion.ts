// The champion/challenger rule (ADR 0104 §1; brain review §7 "Karar"): a challenger replaces the
// champion only when all of these hold, and the reasons for any refusal are written:
//   1. the blind tournament's interval leaves equality out (ADR 0053 §6), and, for two arms, the
//      clusters' majorities say so too: an exact two-sided sign test at α 0.05 (a bootstrap over
//      a handful of clusters that all agree has no width, so it alone would crown on three answers);
//   2. no L1 regression: for no error-level rule does the challenger's films carry more findings
//      per film than the champion's;
//   3. fabricated data is zero (GRS-16's sourceless data, counted by hand until 3.2b lints it);
//   4. feasibility substitutions are zero (ADR 0100 §2).
// A count that was not measured blocks: nothing unmeasured is read as zero. The author never picks
// the champion (ADR 0053); the rule is code.

import type { Tournament } from "./tournament.ts";
import { verdict } from "./tournament.ts";

/** α of the clusters' sign test, two-sided (ADR 0053 §7's α). */
export const SIGN_ALPHA = 0.05;

/** An arm's L1 findings: error-level findings per rule, summed over its films. */
export interface L1Count {
  readonly films: number;
  readonly errors: Readonly<Record<string, number>>;
}

/** What the rule reads. */
export interface Evidence {
  readonly tournament: Tournament;
  readonly champion: string;
  readonly challenger: string;
  readonly l1: { readonly champion: L1Count; readonly challenger: L1Count };
  /** The challenger's fabricated data items over its films, or null when not counted. */
  readonly fabricated: number | null;
  /** The challenger's feasibility substitutions over its films, or null when not counted. */
  readonly substitutions: number | null;
}

/** The rule's answer. */
export interface Decision {
  readonly champion: string;
  /** `challenger` only when every condition holds. */
  readonly outcome: "challenger" | "champion" | "insufficient_evidence";
  readonly tournament: ReturnType<typeof verdict>;
  readonly reasons: readonly string[];
}

/** Applies the rule. */
export function decideChampion(e: Evidence): Decision {
  const reasons: string[] = [];
  const interval = verdict(e.tournament, e.champion, e.challenger);
  const wins = e.tournament.clusters_won;
  const signed =
    e.tournament.sign_p === null ||
    (e.tournament.sign_p < SIGN_ALPHA && (wins?.[e.challenger] ?? 0) > (wins?.[e.champion] ?? 0));
  const t = interval === "challenger" && !signed ? "insufficient_evidence" : interval;
  if (t !== "challenger") {
    reasons.push(
      t === "champion"
        ? "the tournament prefers the champion"
        : interval === "challenger"
          ? `too few clusters to tell: sign test p ${e.tournament.sign_p} over ${(wins?.[e.challenger] ?? 0) + (wins?.[e.champion] ?? 0)} clusters`
          : "the intervals overlap: insufficient evidence (ADR 0053 §6)",
    );
  }
  const perFilm = (c: L1Count, rule: string) =>
    c.films === 0 ? 0 : (c.errors[rule] ?? 0) / c.films;
  const rules = [
    ...new Set([...Object.keys(e.l1.champion.errors), ...Object.keys(e.l1.challenger.errors)]),
  ].sort();
  for (const rule of rules) {
    const before = perFilm(e.l1.champion, rule);
    const after = perFilm(e.l1.challenger, rule);
    if (after > before) {
      reasons.push(`L1 regression: ${rule} errors per film ${before} → ${after}`);
    }
  }
  if (e.fabricated === null) {
    reasons.push("fabricated data not counted");
  } else if (e.fabricated > 0) {
    reasons.push(`fabricated data: ${e.fabricated}`);
  }
  if (e.substitutions === null) {
    reasons.push("feasibility substitutions not counted");
  } else if (e.substitutions > 0) {
    reasons.push(`feasibility substitutions: ${e.substitutions}`);
  }
  const outcome =
    reasons.length === 0
      ? "challenger"
      : t === "insufficient_evidence"
        ? "insufficient_evidence"
        : "champion";
  return {
    champion: outcome === "challenger" ? e.challenger : e.champion,
    outcome,
    tournament: t,
    reasons,
  };
}

/** One entry of a champion's history: append-only. */
export interface Reign {
  readonly champion: string;
  /** The commit the champion is frozen at. */
  readonly commit: string;
  readonly since: string;
  /** The decision that crowned it, or the reason it is the first. */
  readonly by: string;
}

/** The history after a decision: a new reign only when the challenger won. */
export function crown(
  history: readonly Reign[],
  decision: Decision,
  challenger: { readonly commit: string; readonly date: string; readonly evidence: string },
): readonly Reign[] {
  if (decision.outcome !== "challenger") {
    return history;
  }
  return [
    ...history,
    {
      champion: decision.champion,
      commit: challenger.commit,
      since: challenger.date,
      by: challenger.evidence,
    },
  ];
}
