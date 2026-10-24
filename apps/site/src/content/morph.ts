/** One letter of a word that morphs into another. */
export interface Letter {
  /** Shared letters keep the same key in both words, so they glide instead of being replaced. */
  key: string;
  ch: string;
  /** Position along the word, 0 at the first letter and 1 at the last. */
  at: number;
}

/**
 * Splits two words into letters and pairs their longest common subsequence: those letters are
 * carried from one word to the other, the rest leave and arrive (FELSEFE ilke 5).
 */
export function morphLetters(from: string, to: string): { from: Letter[]; to: Letter[] } {
  const a = [...from];
  const b = [...to];
  const width = b.length + 1;
  // lcs[i * width + j]: length of the common subsequence of a[i..] and b[j..].
  const lcs = new Array<number>((a.length + 1) * width).fill(0);
  const at = (i: number, j: number) => lcs[i * width + j] ?? 0;
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      lcs[i * width + j] =
        a[i] === b[j] ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
    }
  }
  const fromKeys = a.map((_, i) => `${from}-${i}`);
  const toKeys = b.map((_, j) => `${to}-${j}`);
  let i = 0;
  let j = 0;
  let shared = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      const key = `shared-${shared++}`;
      fromKeys[i] = key;
      toKeys[j] = key;
      i++;
      j++;
    } else if (at(i + 1, j) >= at(i, j + 1)) {
      i++;
    } else {
      j++;
    }
  }
  const letters = (chars: string[], keys: string[]): Letter[] =>
    chars.map((ch, n) => ({
      key: keys[n] ?? `${n}`,
      ch,
      at: chars.length > 1 ? n / (chars.length - 1) : 0,
    }));
  return { from: letters(a, fromKeys), to: letters(b, toKeys) };
}
