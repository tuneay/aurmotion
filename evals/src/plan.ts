// A pre-registered A/B plan (ADR 0053 §6–§7, ADR 0104 §5): the inputs are written and committed
// before any film is made; every derived number (how many films, comparisons and asks; the power;
// the cost; whether the plan can run) is computed here from them, so the plan file holds no number
// a reader has to trust. A change after the commit is a new version of the plan.

import { family, samplesForPreference } from "@atelier/directives/calibration";

/** One brief of the set. */
export interface PlanBrief {
  readonly id: string;
  readonly kind: string;
  /** Where the brief's text is, or the text itself. */
  readonly source: string;
  readonly text?: string;
  readonly language: string;
  /** False while something it needs is missing; `needs` says what. */
  readonly ready: boolean;
  readonly needs?: string;
  /** A golden pair or anchor the brief belongs to. */
  readonly golden?: string;
}

/** A judge of the plan. */
export interface PlanJudge {
  readonly id: string;
  readonly kind: "model" | "human";
  /** A model id, or for a model whose provider is not chosen yet, `<family>-tbd`. */
  readonly model?: string;
  readonly effort?: string;
  /** Whether its answers enter the decision; an uncalibrated voice is reported beside it. */
  readonly decides: boolean;
  /** USD per million tokens: input, output, cache read. */
  readonly price?: { readonly input: number; readonly output: number; readonly cache_read: number };
  readonly price_source?: string;
  readonly note?: string;
}

/** Token estimate of one ask (one order of one pair) for a model judge. */
export interface AskTokens {
  /** Images per clip: one sheet at the long-edge limit, one 1:2 section. */
  readonly sheet: number;
  readonly section: number;
  /** The brief and the two clips' spec texts. */
  readonly text: number;
  /** The judge's directives, read from the cache. */
  readonly cached: number;
  /** The verdict and the thinking. */
  readonly output: number;
  readonly source: string;
}

/** The plan as committed. */
export interface AbPlan {
  readonly id: string;
  readonly version: number;
  readonly registered: string;
  readonly status: "registered" | "running" | "done";
  /** Why this version replaced the one before, when it did. */
  readonly supersedes?: string;
  readonly question: string;
  readonly founder_question: string;
  readonly briefs: readonly PlanBrief[];
  /** Independent runs per brief and arm: the API takes no seed; a seed is a run's index. */
  readonly seeds: readonly number[];
  readonly arms: Readonly<Record<string, { readonly what: string; readonly commit: string }>>;
  /** The arms compared in the primary question; the champion first. */
  readonly primary: readonly [string, string];
  /** The arm also compared with each brief's golden anchor, if any. */
  readonly anchor_against?: string;
  /** Films already made that the plan reuses instead of paying for again, by
   * `<brief>/<arm>/<seed>`: what each is and where it is recorded. */
  readonly reuse: Readonly<Record<string, string>>;
  /** The author's model family (ADR 0053 §3): a deciding judge must be outside it. */
  readonly author_family: string;
  readonly judges: readonly PlanJudge[];
  readonly session_seed: number;
  readonly bootstrap: { readonly resamples: number; readonly seed: number };
  readonly target_preference: number;
  readonly cost: {
    readonly film_usd: Readonly<Record<string, readonly [number, number]>>;
    readonly film_source: Readonly<Record<string, string>>;
    readonly ask: AskTokens;
    /** Asks to calibrate a deciding model judge first (ADR 0103 §5); 0 when none decides. */
    readonly calibration_asks: number;
    readonly calibration_source: string;
  };
  readonly time: {
    readonly film_model_s: Readonly<Record<string, number>>;
    readonly film_source: string;
    readonly parallel_runs: number;
    readonly human_s_per_ask: number;
    readonly human_source: string;
  };
}

/** What the plan implies. */
export interface PlanReading {
  readonly briefs: number;
  readonly ready_briefs: number;
  readonly blocked: readonly { readonly brief: string; readonly needs: string }[];
  /** Films to make, and films reused from earlier runs. */
  readonly films: { readonly make: number; readonly reused: number };
  /** Pairs of the primary arms: one per brief and seed. */
  readonly comparisons: number;
  /** Pairs of `anchor_against` with a golden anchor. */
  readonly anchor_comparisons: number;
  readonly judges: { readonly model: number; readonly human: number; readonly deciding: number };
  /** A deciding judge outside the author's family: a person, or a model of another family. */
  readonly independent_judge: boolean;
  /** Asks per judge (each pair in both orders). */
  readonly asks_per_judge: number;
  readonly power: {
    /** ADR 0053 §7: independent comparisons for the target preference. */
    readonly required: number;
    /** The smallest preference detectable at α 0.05, power 0.8, with the deciding judgments
     * as independent comparisons; 1 when none is. */
    readonly detectable: number;
    /** Whether the plan can meet ADR 0053 §7; if not, its result is a preliminary finding. */
    readonly decisive: boolean;
  };
  readonly cost_usd: {
    readonly films: readonly [number, number];
    readonly judges: Readonly<Record<string, number>>;
    readonly calibration: number;
    readonly total: readonly [number, number];
  };
  readonly time: {
    readonly films_hours: number;
    readonly human_minutes_each: number;
  };
  /** The same plan with only the ready briefs, when some are blocked: what can run today. */
  readonly ready_only?: PlanReading;
}

function askUsd(j: PlanJudge, t: AskTokens): number {
  if (j.price === undefined) {
    return 0;
  }
  const input = 2 * (t.sheet + t.section) + t.text;
  return (input * j.price.input + t.cached * j.price.cache_read + t.output * j.price.output) / 1e6;
}

/** The smallest preference, in hundredths above 0.5, that `n` independent comparisons detect. */
export function detectable(n: number): number {
  for (let h = 51; h < 100; h += 1) {
    if (samplesForPreference(h / 100) <= n) {
      return h / 100;
    }
  }
  return 1;
}

/** Reads a plan. */
export function readPlan(plan: AbPlan): PlanReading {
  const ready = plan.briefs.filter((b) => b.ready);
  const runs = (arm: string) =>
    plan.briefs.flatMap((b) => plan.seeds.map((seed) => `${b.id}/${arm}/${seed}`));
  const toMake = (arm: string) => runs(arm).filter((k) => !(k in plan.reuse)).length;
  const reused = plan.primary.reduce((s, arm) => s + runs(arm).length - toMake(arm), 0);
  const comparisons = plan.briefs.length * plan.seeds.length;
  const anchor_comparisons =
    plan.anchor_against === undefined
      ? 0
      : plan.briefs.filter((b) => b.golden !== undefined).length * plan.seeds.length;
  const pairs = comparisons + anchor_comparisons;
  const models = plan.judges.filter((j) => j.kind === "model");
  const humans = plan.judges.filter((j) => j.kind === "human");
  const deciding = plan.judges.filter((j) => j.decides);
  const required = samplesForPreference(plan.target_preference);
  const judges: Record<string, number> = {};
  for (const j of models) {
    judges[j.id] = askUsd(j, plan.cost.ask) * pairs * 2;
  }
  const decidingModel = deciding.find((j) => j.kind === "model");
  const calibration =
    decidingModel === undefined
      ? 0
      : askUsd(decidingModel, plan.cost.ask) * plan.cost.calibration_asks;
  const filmCost = (bound: 0 | 1) =>
    plan.primary.reduce((s, arm) => s + (plan.cost.film_usd[arm]?.[bound] ?? 0) * toMake(arm), 0);
  const judging = Object.values(judges).reduce((s, x) => s + x, 0);
  const films_s = plan.primary.reduce(
    (s, arm) => s + (plan.time.film_model_s[arm] ?? 0) * toMake(arm),
    0,
  );
  const decided = comparisons * deciding.length;
  return {
    briefs: plan.briefs.length,
    ready_briefs: ready.length,
    blocked: plan.briefs
      .filter((b) => !b.ready)
      .map((b) => ({ brief: b.id, needs: b.needs ?? "" })),
    films: { make: plan.primary.reduce((s, arm) => s + toMake(arm), 0), reused },
    comparisons,
    anchor_comparisons,
    judges: { model: models.length, human: humans.length, deciding: deciding.length },
    independent_judge: deciding.some(
      (j) =>
        j.kind === "human" || (j.model !== undefined && family(j.model) !== plan.author_family),
    ),
    asks_per_judge: pairs * 2,
    power: {
      required,
      detectable: detectable(decided),
      decisive: decided >= required,
    },
    cost_usd: {
      films: [filmCost(0), filmCost(1)],
      judges,
      calibration,
      total: [filmCost(0) + judging + calibration, filmCost(1) + judging + calibration],
    },
    time: {
      films_hours: films_s / plan.time.parallel_runs / 3600,
      human_minutes_each: (pairs * 2 * plan.time.human_s_per_ask) / 60,
    },
    ...(ready.length === plan.briefs.length
      ? {}
      : { ready_only: readPlan({ ...plan, briefs: ready }) }),
  };
}
