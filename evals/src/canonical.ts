// Canonical files (ADR 0103): every file evals writes is a function of its inputs, byte for
// byte, on every platform. Keys are sorted, the indentation is two spaces, the file ends in one
// newline, and a number that is not an integer is rounded to six decimals before it is written,
// so a last-bit difference in a platform's `Math.exp` never reaches a file. Digests of evals'
// own files are SHA-256 (Node's built-in); the engine's hashes stay BLAKE3 (`blake3.ts`).

import { createHash } from "node:crypto";

/** Six decimals: what a reported number carries. */
export const DECIMALS = 6;

const SCALE = 10 ** DECIMALS;

/** `x` rounded to six decimals; −0 is 0. Throws on NaN and the infinities. */
export function q6(x: number): number {
  if (!Number.isFinite(x)) {
    throw new Error(`${x} is not a finite number`);
  }
  if (Number.isInteger(x)) {
    return x === 0 ? 0 : x;
  }
  const r = Math.round(x * SCALE) / SCALE;
  return r === 0 ? 0 : r;
}

/** The value with sorted keys and rounded numbers; `undefined` fields are dropped. */
export function normalise(value: unknown): unknown {
  if (typeof value === "number") {
    return q6(value);
  }
  if (Array.isArray(value)) {
    return value.map(normalise);
  }
  if (value !== null && typeof value === "object") {
    const out: Record<string, unknown> = {};
    for (const key of Object.keys(value).sort()) {
      const v = (value as Record<string, unknown>)[key];
      if (v !== undefined) {
        out[key] = normalise(v);
      }
    }
    return out;
  }
  return value;
}

/** The canonical text of `value`. */
export function canonical(value: unknown): string {
  return `${JSON.stringify(normalise(value), null, 2)}\n`;
}

/** Sorted keys, no whitespace, numbers as they are: the engine's canonical document bytes for a
 * document of integers and strings (spec/05 §1); its state hash is `stateHash` of this text. */
export function compact(value: unknown): string {
  const sorted = (v: unknown): unknown => {
    if (Array.isArray(v)) {
      return v.map(sorted);
    }
    if (v !== null && typeof v === "object") {
      return Object.fromEntries(
        Object.keys(v)
          .sort()
          .map((k) => [k, sorted((v as Record<string, unknown>)[k])]),
      );
    }
    return v;
  };
  return JSON.stringify(sorted(value));
}

/** The SHA-256 of `bytes`, lowercase hex. */
export function sha256(bytes: string | Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex");
}
