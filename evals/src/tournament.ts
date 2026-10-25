// The tournament's numbers (ADR 0053 §6, ADR 0104 §1): Bradley–Terry strength of the arms from
// the judges' results, with an interval that resamples clusters. Several judges answer the same
// pair, and a pair's films share a brief and a seed, so the answers on one cluster are not
// independent; resampling single answers would narrow the interval as if they were. The point fit
// and the decision rule are `directives/calibration`'s; the cluster bootstrap is this file's.

import { bradleyTerry, decide, type Strength } from "@atelier/directives/calibration";
import type { ArmResult } from "./protocol.ts";
import { mulberry32 } from "./random.ts";

/** A fitted tournament. */
export interface Tournament {
  readonly items: readonly string[];
  /** Results that were not ties. */
  readonly comparisons: number;
  readonly ties: number;
  readonly clusters: number;
  readonly resamples: number;
  readonly seed: number;
  readonly strengths: readonly Strength[];
  /** For two items: each cluster's majority, and the exact two-sided sign test of the second
   * item over the first on the clusters that have one. A bootstrap over a handful of clusters
   * that all agree has no width; the sign test says how much a handful can show. */
  readonly clusters_won: Readonly<Record<string, number>> | null;
  readonly sign_p: number | null;
}

/** The exact two-sided binomial test of `k` successes in `n` at one half. */
export function signTest(k: number, n: number): number {
  if (n === 0) {
    return 1;
  }
  const pmf: number[] = [0.5 ** n];
  for (let i = 0; i < n; i += 1) {
    pmf.push(((pmf[i] ?? 0) * (n - i)) / (i + 1));
  }
  const below = pmf.slice(0, k + 1).reduce((s, x) => s + x, 0);
  const above = pmf.slice(k).reduce((s, x) => s + x, 0);
  return Math.min(1, 2 * Math.min(below, above));
}

function percentile(sorted: readonly number[], q: number): number {
  if (sorted.length === 0) {
    return Number.NaN;
  }
  const position = q * (sorted.length - 1);
  const lower = Math.floor(position);
  const upper = Math.ceil(position);
  const a = sorted[lower] ?? 0;
  const b = sorted[upper] ?? a;
  return a + (b - a) * (position - lower);
}

/** Fits the arms' strengths; the 95 % interval resamples whole clusters with `seed`. */
export function tournament(
  items: readonly string[],
  results: readonly ArmResult[],
  ties: number,
  options: { readonly seed: number; readonly resamples: number; readonly prior?: number },
): Tournament {
  const prior = options.prior ?? 1;
  const point = (rs: readonly ArmResult[]) =>
    bradleyTerry(items, rs, { prior, bootstrap: 0 }).map((s) => s.log_odds);
  const byCluster = new Map<string, ArmResult[]>();
  for (const r of results) {
    byCluster.set(r.cluster, [...(byCluster.get(r.cluster) ?? []), r]);
  }
  const clusters = [...byCluster.keys()].sort();
  const random = mulberry32(options.seed);
  const samples: number[][] = items.map(() => []);
  for (let b = 0; b < options.resamples; b += 1) {
    const drawn: ArmResult[] = [];
    for (let k = 0; k < clusters.length; k += 1) {
      const c = clusters[Math.floor(random() * clusters.length)];
      drawn.push(...(byCluster.get(c ?? "") ?? []));
    }
    point(drawn).forEach((s, i) => {
      samples[i]?.push(s);
    });
  }
  const fit = point(results);
  const [first, second] = items;
  let clusters_won: Record<string, number> | null = null;
  let sign_p: number | null = null;
  if (items.length === 2 && first !== undefined && second !== undefined) {
    clusters_won = { [first]: 0, [second]: 0 };
    for (const c of clusters) {
      const rs = byCluster.get(c) ?? [];
      const wins = rs.filter((r) => r.winner === second).length;
      const losses = rs.length - wins;
      const majority = wins > losses ? second : losses > wins ? first : undefined;
      if (majority !== undefined) {
        clusters_won[majority] = (clusters_won[majority] ?? 0) + 1;
      }
    }
    const k = clusters_won[second] ?? 0;
    sign_p = signTest(k, k + (clusters_won[first] ?? 0));
  }
  return {
    clusters_won,
    sign_p,
    items,
    comparisons: results.length,
    ties,
    clusters: clusters.length,
    resamples: options.resamples,
    seed: options.seed,
    strengths: items.map((item, i) => {
      const sorted = [...(samples[i] ?? [])].sort((x, y) => x - y);
      return {
        item,
        log_odds: fit[i] ?? 0,
        low: percentile(sorted, 0.025),
        high: percentile(sorted, 0.975),
      };
    }),
  };
}

/** The strength of one arm. */
export function strengthOf(t: Tournament, item: string): Strength {
  const s = t.strengths.find((x) => x.item === item);
  if (s === undefined) {
    throw new Error(`${item}: not an arm of the tournament`);
  }
  return s;
}

/** ADR 0053 §6 on two arms of a tournament. */
export function verdict(
  t: Tournament,
  champion: string,
  challenger: string,
): ReturnType<typeof decide> {
  return decide(strengthOf(t, champion), strengthOf(t, challenger));
}
