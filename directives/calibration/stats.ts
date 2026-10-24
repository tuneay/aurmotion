// The numbers behind the ratchet (ADR 0053 §6–§7): Bradley–Terry strength from a pool of pairwise
// results with a seeded bootstrap interval; the decision rule (overlapping intervals are
// insufficient evidence); Kendall τ-b between two rankings; and the pre-written power: how many
// independent comparisons a preference claim needs (binomial test, normal approximation).

/** A pairwise result: `winner` beat `loser`. Ties are not comparisons and are left out. */
export interface Comparison {
  readonly winner: string;
  readonly loser: string;
}

/** An item's Bradley–Terry strength as a log-odds, centred so the items' mean is 0. */
export interface Strength {
  readonly item: string;
  readonly log_odds: number;
  /** The bootstrap's 2.5th percentile. */
  readonly low: number;
  /** The 97.5th percentile. */
  readonly high: number;
}

/** Fits strengths with Hunter's MM algorithm. `prior` pseudo-comparisons (half a win each way)
 * between every two items keep an unbeaten item finite. The interval comes from `bootstrap`
 * resamples of the comparisons, drawn with `seed`, so a run is reproducible. */
export function bradleyTerry(
  items: readonly string[],
  comparisons: readonly Comparison[],
  options: { readonly prior?: number; readonly bootstrap?: number; readonly seed?: number } = {},
): readonly Strength[] {
  const prior = options.prior ?? 1;
  const resamples = options.bootstrap ?? 200;
  const index = new Map(items.map((item, i) => [item, i]));
  for (const c of comparisons) {
    if (!index.has(c.winner) || !index.has(c.loser)) {
      throw new Error(`${c.winner} vs ${c.loser}: not among the items`);
    }
  }
  const point = fit(
    items.length,
    comparisons.map((c) => [at(index, c.winner), at(index, c.loser)]),
    prior,
  );
  const samples: number[][] = items.map(() => []);
  const random = mulberry32(options.seed ?? 1);
  for (let b = 0; b < resamples; b += 1) {
    const drawn: [number, number][] = [];
    for (let k = 0; k < comparisons.length; k += 1) {
      const c = comparisons[Math.floor(random() * comparisons.length)];
      if (c !== undefined) {
        drawn.push([at(index, c.winner), at(index, c.loser)]);
      }
    }
    const strengths = fit(items.length, drawn, prior);
    for (const [i, s] of strengths.entries()) {
      samples[i]?.push(s);
    }
  }
  return items.map((item, i) => {
    const sorted = [...(samples[i] ?? [])].sort((x, y) => x - y);
    return {
      item,
      log_odds: point[i] ?? 0,
      low: percentile(sorted, 0.025),
      high: percentile(sorted, 0.975),
    };
  });
}

function at(index: ReadonlyMap<string, number>, item: string): number {
  const i = index.get(item);
  if (i === undefined) {
    throw new Error(`${item}: not among the items`);
  }
  return i;
}

/** The MM fit: `p_i = w_i / Σ_j n_ij / (p_i + p_j)`, normalised to geometric mean 1, as log. */
function fit(n: number, pairs: readonly (readonly [number, number])[], prior: number): number[] {
  const wins = new Float64Array(n);
  const count = new Float64Array(n * n);
  const cell = (i: number, j: number): number => count[i * n + j] ?? 0;
  for (let i = 0; i < n; i += 1) {
    for (let j = 0; j < n; j += 1) {
      if (i !== j) {
        count[i * n + j] = prior;
        wins[i] = (wins[i] ?? 0) + prior / 2;
      }
    }
  }
  for (const [w, l] of pairs) {
    wins[w] = (wins[w] ?? 0) + 1;
    count[w * n + l] = cell(w, l) + 1;
    count[l * n + w] = cell(l, w) + 1;
  }
  let p = new Array<number>(n).fill(1);
  for (let iteration = 0; iteration < 1000; iteration += 1) {
    const next = p.map((pi, i) => {
      let denominator = 0;
      for (let j = 0; j < n; j += 1) {
        if (i !== j) {
          denominator += cell(i, j) / (pi + (p[j] ?? 1));
        }
      }
      return denominator === 0 ? pi : (wins[i] ?? 0) / denominator;
    });
    const mean = Math.exp(next.reduce((s, v) => s + Math.log(v), 0) / n);
    const normalised = next.map((v) => v / mean);
    const change = Math.max(...normalised.map((v, i) => Math.abs(v - (p[i] ?? 1))));
    p = normalised;
    if (change < 1e-10) {
      break;
    }
  }
  return p.map((v) => Math.log(v));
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

/** A seeded 32-bit generator; the same seed gives the same draws on every platform. */
function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The champion/challenger decision (ADR 0053 §6): the challenger wins only when its whole
 * interval lies above the champion's; overlapping intervals are insufficient evidence and the
 * ratchet does not turn. */
export function decide(
  champion: Strength,
  challenger: Strength,
): "challenger" | "champion" | "insufficient_evidence" {
  if (challenger.low > champion.high) {
    return "challenger";
  }
  if (champion.low > challenger.high) {
    return "champion";
  }
  return "insufficient_evidence";
}

/** Kendall's τ-b between two rankings of the same items (ties allowed), in [−1, 1]. */
export function kendallTau(a: readonly number[], b: readonly number[]): number {
  if (a.length !== b.length) {
    throw new Error(`${a.length} and ${b.length} values are not the same items`);
  }
  let concordant = 0;
  let discordant = 0;
  let tiesA = 0;
  let tiesB = 0;
  for (let i = 0; i < a.length; i += 1) {
    for (let j = i + 1; j < a.length; j += 1) {
      const da = Math.sign((a[i] ?? 0) - (a[j] ?? 0));
      const db = Math.sign((b[i] ?? 0) - (b[j] ?? 0));
      if (da === 0 && db === 0) {
        tiesA += 1;
        tiesB += 1;
      } else if (da === 0) {
        tiesA += 1;
      } else if (db === 0) {
        tiesB += 1;
      } else if (da === db) {
        concordant += 1;
      } else {
        discordant += 1;
      }
    }
  }
  const n0 = (a.length * (a.length - 1)) / 2;
  const denominator = Math.sqrt((n0 - tiesA) * (n0 - tiesB));
  return denominator === 0 ? 0 : (concordant - discordant) / denominator;
}

/** The standard normal quantile (Acklam's algorithm; relative error below 1.2e-9). */
export function normalQuantile(p: number): number {
  if (!(p > 0 && p < 1)) {
    throw new Error(`${p} is not a probability strictly between 0 and 1`);
  }
  const low = 0.02425;
  if (p < low) {
    return tail(Math.sqrt(-2 * Math.log(p)));
  }
  if (p > 1 - low) {
    return -tail(Math.sqrt(-2 * Math.log(1 - p)));
  }
  const q = p - 0.5;
  const r = q * q;
  const numerator = (((((A0 * r + A1) * r + A2) * r + A3) * r + A4) * r + A5) * q;
  const denominator = ((((B0 * r + B1) * r + B2) * r + B3) * r + B4) * r + 1;
  return numerator / denominator;
}

/** Acklam's rational approximation in a tail; `q = √(−2 ln p)`. */
function tail(q: number): number {
  const numerator = ((((C0 * q + C1) * q + C2) * q + C3) * q + C4) * q + C5;
  const denominator = (((D0 * q + D1) * q + D2) * q + D3) * q + 1;
  return numerator / denominator;
}

const A0 = -3.969683028665376e1;
const A1 = 2.209460984245205e2;
const A2 = -2.759285104469687e2;
const A3 = 1.38357751867269e2;
const A4 = -3.066479806614716e1;
const A5 = 2.506628277459239;
const B0 = -5.447609879822406e1;
const B1 = 1.615858368580409e2;
const B2 = -1.556989798598866e2;
const B3 = 6.680131188771972e1;
const B4 = -1.328068155288572e1;
const C0 = -7.784894002430293e-3;
const C1 = -3.223964580411365e-1;
const C2 = -2.400758277161838;
const C3 = -2.549732539343734;
const C4 = 4.374664141464968;
const C5 = 2.938163982698783;
const D0 = 7.784695709041462e-3;
const D1 = 3.224671290700398e-1;
const D2 = 2.445134137142996;
const D3 = 3.754408661907416;

/** How many independent comparisons show a preference of `p` against 0.5: a two-sided binomial
 * test at `alpha` with `power`, normal approximation (ADR 0053 §7). */
export function samplesForPreference(p: number, alpha = 0.05, power = 0.8): number {
  if (!(p > 0.5 && p < 1)) {
    throw new Error(`${p} is not a preference above 0.5`);
  }
  const zAlpha = normalQuantile(1 - alpha / 2);
  const zBeta = normalQuantile(power);
  const n = (zAlpha * Math.sqrt(0.25) + zBeta * Math.sqrt(p * (1 - p))) / (p - 0.5);
  return Math.ceil(n * n);
}

/** ADR 0053 §7's table: preference → comparisons needed (α = 0.05 two-sided, power 0.8). */
export const POWER_TABLE: readonly (readonly [number, number])[] = [
  [0.6, 194],
  [0.65, 85],
  [0.7, 47],
];
