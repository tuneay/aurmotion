// Apple's perceptual spring (docs/mimari.md §3.2), the same curve as atelier-solver's `spring`:
// k = (2π/T)², c = (1 − b)·4π/T, unit mass. The generator turns each spring token into a CSS
// `linear()` easing with it, and the panels follow the pointer with it while dragging.

/** A spring in Apple's model: perceptual duration `response` (seconds) and `bounce`. */
export interface SpringParams {
  readonly response: number;
  readonly bounce: number;
}

/** Position and velocity of a spring released toward 0 from `x0` with velocity `v0`. */
export interface SpringState {
  readonly x: number;
  readonly v: number;
}

/**
 * The state `t` seconds after release, for a spring displaced `x0` from its target with
 * velocity `v0` (units per second). Closed form, so the result depends only on the inputs.
 */
export function springState(s: SpringParams, x0: number, v0: number, t: number): SpringState {
  if (t <= 0) return { x: x0, v: v0 };
  const omega = (2 * Math.PI) / s.response;
  const zeta = 1 - s.bounce;
  if (zeta >= 1) {
    // Critically damped: x = (x0 + (v0 + ω·x0)·t)·e^(−ωt).
    const b = v0 + omega * x0;
    const e = Math.exp(-omega * t);
    return { x: (x0 + b * t) * e, v: (b - omega * (x0 + b * t)) * e };
  }
  const wd = omega * Math.sqrt(1 - zeta * zeta);
  const a = x0;
  const b = (v0 + zeta * omega * x0) / wd;
  const e = Math.exp(-zeta * omega * t);
  const cos = Math.cos(wd * t);
  const sin = Math.sin(wd * t);
  const x = e * (a * cos + b * sin);
  const v = e * (-zeta * omega * (a * cos + b * sin) + wd * (b * cos - a * sin));
  return { x, v };
}

/** Progress from 0 toward 1, `t` seconds after a spring at rest is released. */
export function springProgress(s: SpringParams, t: number): number {
  return 1 - springState(s, 1, 0, t).x;
}

/** Within this distance of the target a spring counts as settled (0.1 % of the travel). */
export const SETTLE_EPSILON = 0.001;

/**
 * Whole milliseconds until a spring at rest, released toward 1, stays within
 * {@link SETTLE_EPSILON} of it. Used as the CSS transition duration of a spring token.
 */
export function springSettleMs(s: SpringParams): number {
  // Walk back from far past any UI spring; the last millisecond still outside the band ends it.
  const limit = Math.ceil(s.response * 20 * 1000);
  for (let ms = limit; ms > 0; ms -= 1) {
    if (Math.abs(1 - springProgress(s, ms / 1000)) >= SETTLE_EPSILON) return ms + 1;
  }
  return 1;
}

/**
 * The spring as a CSS `linear()` easing over {@link springSettleMs}: one stop every
 * `stepMs` milliseconds (at least 16 stops), values rounded to four decimals, ending at 1.
 */
export function springLinear(s: SpringParams, stepMs = 8): string {
  const total = springSettleMs(s);
  const n = Math.max(16, Math.ceil(total / stepMs));
  const stops: string[] = [];
  for (let i = 0; i <= n; i += 1) {
    const p = i === n ? 1 : springProgress(s, (total * i) / n / 1000);
    stops.push(String(Math.round(p * 10000) / 10000));
  }
  return `linear(${stops.join(", ")})`;
}
