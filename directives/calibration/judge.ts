// The judge's protocol (ADR 0053 §1–§3): what a judge sees is built from a type that has no
// field for the author, the script, the prompt or the rationale; every pair is asked in both
// orders; the two answers agree or the pair is a tie; at least one judge is of another model
// family.

import type {
  CalibrationPair,
  ClipView,
  Id,
  JudgeView,
  Order,
  Preference,
  Verdict,
} from "@atelier/types/agent";

/** A clip with everything the brain knows about it; only `view` reaches the judge. */
export interface ClipPackage {
  readonly view: ClipView;
  readonly author?: string;
  readonly script?: string;
  readonly prompt?: string;
  readonly rationale?: string;
}

/** A pair with its two packages. */
export interface PairPackage {
  readonly pair: CalibrationPair;
  readonly a: ClipPackage;
  readonly b: ClipPackage;
}

/** The two orders every pair is asked in. */
export const ORDERS: readonly Order[] = ["ab", "ba"];

/** What the judge sees of `pkg` in `order`: the pair's brief and the two clip views, first and
 * second. Throws when a clip's telemetry is not a measurement (a plan or a critique would carry
 * the author's words) or when the pair has no brief. */
export function view(pkg: PairPackage, order: Order): JudgeView {
  const brief = pkg.pair.brief;
  if (brief === undefined) {
    throw new Error(`${pkg.pair.id}: the pair has no brief; it is not ready`);
  }
  for (const [name, clip] of [
    ["a", pkg.a],
    ["b", pkg.b],
  ] as const) {
    if (clip.view.telemetry.kind !== "measurement") {
      throw new Error(`${pkg.pair.id}: clip ${name}'s telemetry is a ${clip.view.telemetry.kind}`);
    }
  }
  const [first, second] = order === "ab" ? [pkg.a, pkg.b] : [pkg.b, pkg.a];
  return { pair: pkg.pair.id, order, brief, first: first.view, second: second.view };
}

/** The outcome of one pair after both orders. */
export interface PairOutcome {
  readonly pair: Id;
  /** The two orders' common answer, or `tie` when they differ (ADR 0053 §1). */
  readonly preferred: Preference;
  /** Whether the position changed the answer. */
  readonly flipped: boolean;
}

/** Combines the verdicts of the two orders. */
export function outcome(ab: Verdict, ba: Verdict): PairOutcome {
  if (ab.pair !== ba.pair) {
    throw new Error(`verdicts on ${ab.pair} and ${ba.pair} are not a pair`);
  }
  if (ab.order !== "ab" || ba.order !== "ba") {
    throw new Error(`${ab.pair}: the two verdicts are not the two orders`);
  }
  const flipped = ab.preferred !== ba.preferred;
  return { pair: ab.pair, preferred: flipped ? "tie" : ab.preferred, flipped };
}

/** The share of pairs whose answer flipped with the order. */
export function flipRate(outcomes: readonly PairOutcome[]): number {
  return outcomes.length === 0 ? 0 : outcomes.filter((o) => o.flipped).length / outcomes.length;
}

/** A model's family: the first word of its id (`claude-opus-5-5` → `claude`). */
export function family(model: string): string {
  return model.split("-")[0] ?? model;
}

/** Whether the verdicts come from at least two model families (ADR 0053 §3). */
export function crossFamily(verdicts: readonly Verdict[]): boolean {
  return new Set(verdicts.map((v) => family(v.model))).size >= 2;
}
