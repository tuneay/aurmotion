// A fake judge for the harness's tests and dry runs (ADR 0103 §4): it sees exactly what a judge
// sees (a `JudgeView`, or a ballot item's first and second) and answers from a world the test
// defines, a clip's true quality by its hash, with a position bias toward the first clip shown.
// Its draws are seeded by the judge and the ask, and its sigmoid is rational (only correctly
// rounded operations, no `Math.exp`), so a recorded run is reproduced bit for bit on every
// platform. It stands in for a model or a person; it is never evidence about a film.

import type { ClipView, JudgeView, Preference, Verdict } from "@atelier/types/agent";
import { sha256 } from "./canonical.ts";
import type { Ballot } from "./protocol.ts";
import { mulberry32, seedOf } from "./random.ts";

/** The world: a clip's true quality, as log-odds. */
export type Quality = (clip: ClipView) => number;

/** How a fake judge behaves. */
export interface FakeJudge {
  /** Its model id, or `human-<id>` for a panelist. */
  readonly model: string;
  /** How sharply it follows quality: 1 follows the world's log-odds, 0 is a coin. */
  readonly sharpness: number;
  /** Log-odds added to the first clip shown: a position bias. */
  readonly position: number;
}

function firstWins(
  judge: FakeJudge,
  quality: Quality,
  first: ClipView,
  second: ClipView,
  key: string,
) {
  const random = mulberry32(seedOf(`${judge.model}:${key}`, sha256));
  const z = judge.sharpness * (quality(first) - quality(second)) + judge.position;
  return random() < 0.5 + z / (2 * (1 + Math.abs(z)));
}

/** A model judge's verdict on one view. */
export function fakeVerdict(judge: FakeJudge, quality: Quality, view: JudgeView): Verdict {
  const first = firstWins(judge, quality, view.first, view.second, `${view.pair}:${view.order}`);
  const preferred: Preference = first === (view.order === "ab") ? "a" : "b";
  return {
    by: "judge@1",
    model: judge.model,
    pair: view.pair,
    order: view.order,
    preferred,
    dimensions: [],
  };
}

/** A ballot filled the way a panelist would: first or second, never a peek at the key. */
export function fillBallot(judge: FakeJudge, quality: Quality, ballot: Ballot): Ballot {
  return {
    ...ballot,
    items: ballot.items.map((item) => ({
      ...item,
      preferred: firstWins(judge, quality, item.first, item.second, item.ask) ? "first" : "second",
      because: "",
    })),
  };
}
