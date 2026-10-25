// The dry runs (ADR 0103 §4–§5): the A/B plan's analysis and the calibration gate run end to end
// on recorded verdicts from fake judges in a simulated world, so the harness is tested whole
// before any paid call. The world, the films and the verdicts are simulated and labelled so in
// every report; nothing here says anything about brain v1 or v2.

import type { ClipView, MotionSpec, Preference } from "@atelier/types/agent";
import { sha256 } from "./canonical.ts";
import type { FakeJudge, Quality } from "./fake.ts";
import type { AbPlan } from "./plan.ts";
import type { Comparison, Judge } from "./protocol.ts";
import { mulberry32, seedOf } from "./random.ts";

/** The label every dry-run report carries. */
export const SIMULATED =
  "simulated: fake judges in a simulated world test the harness; not evidence about any film";

/** The simulated world's arm effect, log-odds: B is better than A by this much. */
export const ARM_EFFECT: Readonly<Record<string, number>> = { A: 0, B: 0.4 };

const EMPTY: MotionSpec = {
  kind: "measurement",
  shot: "film",
  by: "atelier-perception@0",
  events: [],
  relations: [],
  critiques: [],
};

/** A simulated film's view: hashes of its name, an empty measurement. */
function simulatedClip(name: string): ClipView {
  return {
    clip: sha256(`simulated clip ${name}`),
    contact_sheet: sha256(`simulated sheet ${name}`),
    telemetry: EMPTY,
  };
}

/** The dry run's comparisons (one per ready brief and seed, A against B) and its world. */
export function dryRunWorld(plan: AbPlan): {
  readonly comparisons: readonly Comparison[];
  readonly quality: Quality;
} {
  const truth = new Map<string, number>();
  const comparisons: Comparison[] = [];
  for (const brief of plan.briefs.filter((b) => b.ready)) {
    for (const seed of plan.seeds) {
      const entrants = plan.primary.map((arm) => {
        const name = `${brief.id}/${arm}/${seed}`;
        const view = simulatedClip(name);
        // A film's own quality: its arm's effect and a seeded draw in [−0.5, 0.5).
        const noise = mulberry32(seedOf(name, sha256))() - 0.5;
        truth.set(view.clip, (ARM_EFFECT[arm] ?? 0) + noise);
        return { arm, view };
      });
      const [a, b] = entrants;
      if (a === undefined || b === undefined) {
        throw new Error("a comparison has two arms");
      }
      comparisons.push({
        id: `${brief.id}/seed${seed}`,
        brief: brief.text ?? brief.source,
        cluster: `${brief.id}/seed${seed}`,
        entrants: [a, b],
      });
    }
  }
  return { comparisons, quality: (clip) => truth.get(clip.clip) ?? 0 };
}

/** The plan's judges as the protocol knows them. */
export function planJudges(plan: AbPlan): readonly Judge[] {
  return plan.judges.map((j) => ({
    id: j.id,
    kind: j.kind,
    ...(j.model === undefined ? {} : { model: j.model }),
  }));
}

/** The fake stand-in for each judge of the plan: models with a position bias of their own,
 * panelists sharper and unbiased. */
export function fakeJudges(plan: AbPlan): ReadonlyMap<string, FakeJudge> {
  const bias = [0.3, 0.1, 0.5];
  let m = 0;
  return new Map(
    plan.judges.map((j) => {
      if (j.kind === "model") {
        const position = bias[m % bias.length] ?? 0;
        m += 1;
        return [j.id, { model: j.model ?? j.id, sharpness: 1, position }];
      }
      return [j.id, { model: `human-${j.id}`, sharpness: 1.5, position: 0 }];
    }),
  );
}

/** A simulated calibration set: pairs with a true difference, a panel and two judges. */
export interface GateWorld {
  readonly pairs: readonly { readonly id: string; readonly delta: number }[];
  readonly panel: readonly FakeJudge[];
  readonly judges: readonly FakeJudge[];
}

/** 50 pairs (ADR 0053's first experiment), true differences drawn in [−1.5, 1.5); a panel of
 * three; an aligned judge and one that mostly follows the position. */
export function gateWorld(seed: number): GateWorld {
  const random = mulberry32(seed);
  const pairs = Array.from({ length: 50 }, (_, i) => ({
    id: `cal-${String(i + 1).padStart(2, "0")}`,
    delta: 3 * random() - 1.5,
  }));
  const panel = ["panel-1", "panel-2", "panel-3"].map((id) => ({
    model: `human-${id}`,
    sharpness: 1.5,
    position: 0,
  }));
  const judges = [
    { model: "fake-aligned", sharpness: 1.5, position: 0 },
    { model: "fake-position", sharpness: 0.3, position: 2 },
  ];
  return { pairs, panel, judges };
}

/** A panelist's single answer on a calibration pair, seen in one order. */
export function panelVote(judge: FakeJudge, pair: { id: string; delta: number }): Preference {
  const random = mulberry32(seedOf(`${judge.model}:${pair.id}`, sha256));
  const z = judge.sharpness * pair.delta;
  return random() < 0.5 + z / (2 * (1 + Math.abs(z))) ? "a" : "b";
}
