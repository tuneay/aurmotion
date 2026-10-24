// The two forms of each example measured the same way (docs/a4.0-sdk-deney-raporu.md §2): the
// hand-written raw operation batch (`raw/`, readable and compacted) and the SDK script. Bytes are
// exact; tokens follow a fixed rule applied to both, so the ratio, not the count, is the finding.

import { readFile } from "node:fs/promises";
import { EXAMPLES } from "../examples/index.ts";

/**
 * A rough BPE-like count, the same rule for both forms: a run of letters costs one token per
 * four characters, a run of digits one per three, a run of whitespace one, every other
 * character one. The rule favours JSON if anything: real tokenizers split `"`, `{` and `:` as
 * often as this rule does, and split Turkish words more.
 */
export function estimateTokens(text: string): number {
  let count = 0;
  for (const piece of text.matchAll(/\p{L}+|\p{N}+|\s+|./gsu)) {
    const s = piece[0];
    if (/^\p{L}/u.test(s)) {
      count += Math.ceil(s.length / 4);
    } else if (/^\p{N}/u.test(s)) {
      count += Math.ceil(s.length / 3);
    } else {
      count += 1;
    }
  }
  return count;
}

/** One example's measurements. */
export interface Row {
  readonly name: string;
  readonly rawBytes: number;
  readonly rawCompactBytes: number;
  readonly rawTokens: number;
  readonly rawCompactTokens: number;
  readonly sdkBytes: number;
  readonly sdkTokens: number;
}

const here = new URL("./", import.meta.url);

/** Every example's row, in order. */
export async function measure(): Promise<Row[]> {
  const rows: Row[] = [];
  for (const name of EXAMPLES) {
    const raw = await readFile(new URL(`raw/${name}.batch.json`, here), "utf8");
    const compact = JSON.stringify(JSON.parse(raw));
    const sdk = await readFile(new URL(`../examples/${name}.ts`, here), "utf8");
    rows.push({
      name,
      rawBytes: Buffer.byteLength(raw),
      rawCompactBytes: Buffer.byteLength(compact),
      rawTokens: estimateTokens(raw),
      rawCompactTokens: estimateTokens(compact),
      sdkBytes: Buffer.byteLength(sdk),
      sdkTokens: estimateTokens(sdk),
    });
  }
  return rows;
}

/** The sum of a column. */
export function total(rows: readonly Row[], column: keyof Omit<Row, "name">): number {
  return rows.reduce((acc, r) => acc + r[column], 0);
}
