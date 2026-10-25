// Seeded randomness (ADR 0103): every draw in evals comes from a 32-bit generator with an explicit
// seed, the same one `directives/calibration` uses, so a plan, a ballot and a bootstrap are the
// same on every platform and every run.

/** A seeded generator in [0, 1). */
export function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A copy of `items` in a seeded order (Fisher–Yates). */
export function shuffle<T>(items: readonly T[], random: () => number): T[] {
  const out = [...items];
  for (let i = out.length - 1; i > 0; i -= 1) {
    const j = Math.floor(random() * (i + 1));
    const x = out[i] as T;
    out[i] = out[j] as T;
    out[j] = x;
  }
  return out;
}

/** A seed from words: the first 32 bits of their SHA-256, so a plan's seed can be named. */
export function seedOf(words: string, sha256: (s: string) => string): number {
  return Number.parseInt(sha256(words).slice(0, 8), 16) >>> 0;
}
