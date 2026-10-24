// Typed units (`spec/01` §5–§6): every number in a script says what it measures. The types are
// the generated ones; these functions only build them.

import type { PropValue, Time, Timing } from "@atelier/types";

/** Milliseconds (`spec/01` §6.2). */
export type Ms = Extract<Time, { ms: number }>;
/** `beats/div` beats (`spec/01` §6.2). */
export type Beats = Extract<Time, { beats: number }>;
/** Design pixels (`spec/02` §4). */
export type Px = Extract<PropValue, { px: number }>;
/** Thousandths (`spec/02` §4). */
export type Milli = Extract<PropValue, { milli: number }>;
/** Thousandths of a degree (`spec/02` §4). */
export type Mdeg = Extract<PropValue, { mdeg: number }>;

/** `n` milliseconds. */
export function ms(n: number): Ms {
  return { ms: n };
}

/** `n/div` beats in lowest terms; `beats(5)` is five whole beats, `beats(13, 2)` six and a half. */
export function beats(n: number, div = 1): Beats {
  const g = gcd(Math.abs(n), Math.abs(div));
  return g === 0 ? { beats: n, div } : { beats: n / g, div: div / g };
}

function gcd(a: number, b: number): number {
  let x = a;
  let y = b;
  while (y !== 0) {
    [x, y] = [y, x % y];
  }
  return x;
}

/** `n` design pixels. */
export function px(n: number): Px {
  return { px: n };
}

/** `n` thousandths: a ratio or a scale. */
export function permille(n: number): Milli {
  return { milli: n };
}

/** `n` thousandths of a degree. */
export function mdeg(n: number): Mdeg {
  return { mdeg: n };
}

/** `hug`: the duration comes from the content and the constraints (`spec/02` §2). */
export const hug: Timing = Object.freeze({ mode: "hug" });
/** `fill`: the end is the parent's end (`spec/02` §2). */
export const fill: Timing = Object.freeze({ mode: "fill" });
/** `fixed`: end = start + `duration` (`spec/02` §2). */
export function fixed(duration: Time): Timing {
  return { mode: "fixed", duration };
}
