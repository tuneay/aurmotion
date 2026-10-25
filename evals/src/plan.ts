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
  readonly question: string;
  readonly founder_question: string;
  readonly briefs: readonly PlanBrief[];
  /** Independent runs per brief and arm: the API takes no seed; a seed is a run's index. */
  readonly seeds: readonly number[];
  readonly arms: Readonly<Record<string, { readonly what: string; readonly commit: string }>>;
  /** The arms compared in the primary question; the champion first. */
  readonly primary: readonly [string, string];
  /** The author's model family: at least one model judge must be of another (ADR 0053 §3). */
  readonly author_family: string;
  readonly judges: readonly PlanJudge[];
  readonly session_seed: number;
  readonly bootstrap: { readonly resamples: number; readonly seed: number };
  readonly target_preference: number;
  readonly cost: {
    readonly film_usd: Readonly<Record<string, readonly [number, number]>>;
    readonly film_source: Readonly<Record<string, string>>;
    readonly ask: AskTokens;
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
  readonly films: number;
  /** Pairs of the primary arms: one per brief and seed. */
  readonly comparisons: number;
  readonly judges: { readonly model: number; readonly human: number };
  readonly cross_family: boolean;
  /** Judgments (a pair by a judge, both orders combined) and asks (each order). */
  readonly judgments: number;
  readonly asks: number;
  readonly power: {
    /** ADR 0053 §7: independent comparisons for the target preference. */
    readonly required: number;
    /** The smallest preference (in hundredths) detectable at α 0.05, power 0.8, with N
     * independent comparisons, for N between the clusters (judges agree perfectly within a pair)
     * and the judgments (judges independent). */
    readonly detectable: readonly { readonly n: number; readonly preference: number }[];
    readonly preliminary: boolean;
  };
  readonly cost_usd: {
    readonly films: readonly [number, number];
    readonly judges: Readonly<Record<string, number>>;
    /** Films and judges: the A/B itself. */
    readonly ab: readonly [number, number];
    /** The judges' calibration before the A/B (ADR 0053's first experiment). */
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
  const films = plan.briefs.length * plan.seeds.length * plan.primary.length;
  const comparisons = plan.briefs.length * plan.seeds.length;
  const models = plan.judges.filter((j) => j.kind === "model");
  const humans = plan.judges.filter((j) => j.kind === "human");
  const judgments = comparisons * plan.judges.length;
  const required = samplesForPreference(plan.target_preference);
  const judges: Record<string, number> = {};
  for (const j of models) {
    judges[j.id] = askUsd(j, plan.cost.ask) * comparisons * 2;
  }
  const opus = models[0];
  const calibration =
    opus === undefined ? 0 : askUsd(opus, plan.cost.ask) * plan.cost.calibration_asks;
  const filmCost = (bound: 0 | 1) =>
    plan.primary.reduce(
      (s, arm) =>
        s + (plan.cost.film_usd[arm]?.[bound] ?? 0) * plan.briefs.length * plan.seeds.length,
      0,
    );
  const judging = Object.values(judges).reduce((s, x) => s + x, 0);
  const films_s = plan.primary.reduce(
    (s, arm) => s + (plan.time.film_model_s[arm] ?? 0) * plan.briefs.length * plan.seeds.length,
    0,
  );
  return {
    briefs: plan.briefs.length,
    ready_briefs: ready.length,
    blocked: plan.briefs
      .filter((b) => !b.ready)
      .map((b) => ({ brief: b.id, needs: b.needs ?? "" })),
    films,
    comparisons,
    judges: { model: models.length, human: humans.length },
    cross_family: models.some(
      (j) => j.model !== undefined && family(j.model) !== plan.author_family,
    ),
    judgments,
    asks: judgments * 2,
    power: {
      required,
      detectable: [comparisons, judgments].map((n) => ({ n, preference: detectable(n) })),
      preliminary: judgments < required || comparisons < required,
    },
    cost_usd: {
      films: [filmCost(0), filmCost(1)],
      judges,
      ab: [filmCost(0) + judging, filmCost(1) + judging],
      calibration,
      total: [filmCost(0) + judging + calibration, filmCost(1) + judging + calibration],
    },
    time: {
      films_hours: films_s / plan.time.parallel_runs / 3600,
      human_minutes_each: (comparisons * 2 * plan.time.human_s_per_ask) / 60,
    },
    ...(ready.length === plan.briefs.length
      ? {}
      : { ready_only: readPlan({ ...plan, briefs: ready }) }),
  };
}
