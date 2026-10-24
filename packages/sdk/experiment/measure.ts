// Measures the two forms of each example: the hand-written raw operation batch (`raw/`) and the
// SDK script (`../examples/`). Bytes are exact; tokens are an estimate from a fixed rule, so the
// ratio, not the count, is the finding (docs/a4.0-sdk-deney-raporu.md).
//
//   node experiment/measure.ts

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

interface Row {
  readonly name: string;
  readonly rawBytes: number;
  readonly rawCompactBytes: number;
  readonly rawTokens: number;
  readonly rawCompactTokens: number;
  readonly sdkBytes: number;
  readonly sdkTokens: number;
}

const here = new URL("./", import.meta.url);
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

const ratio = (a: number, b: number) => (a / b).toFixed(2).replace(".", ",");
const lines = [
  "| Belge | Ham, okunur (bayt) | Ham, sıkışık (bayt) | SDK (bayt) | Bayt oranı okunur / sıkışık | Ham, okunur (token) | Ham, sıkışık (token) | SDK (token) | Token oranı okunur / sıkışık |",
  "|---|---|---|---|---|---|---|---|---|",
];
const sum = (f: (r: Row) => number) => rows.reduce((acc, r) => acc + f(r), 0);
for (const r of rows) {
  lines.push(
    `| ${r.name} | ${r.rawBytes} | ${r.rawCompactBytes} | ${r.sdkBytes} | ${ratio(r.rawBytes, r.sdkBytes)} / ${ratio(r.rawCompactBytes, r.sdkBytes)} | ${r.rawTokens} | ${r.rawCompactTokens} | ${r.sdkTokens} | ${ratio(r.rawTokens, r.sdkTokens)} / ${ratio(r.rawCompactTokens, r.sdkTokens)} |`,
  );
}
lines.push(
  `| **Toplam** | ${sum((r) => r.rawBytes)} | ${sum((r) => r.rawCompactBytes)} | ${sum((r) => r.sdkBytes)} | ${ratio(
    sum((r) => r.rawBytes),
    sum((r) => r.sdkBytes),
  )} / ${ratio(
    sum((r) => r.rawCompactBytes),
    sum((r) => r.sdkBytes),
  )} | ${sum((r) => r.rawTokens)} | ${sum((r) => r.rawCompactTokens)} | ${sum((r) => r.sdkTokens)} | ${ratio(
    sum((r) => r.rawTokens),
    sum((r) => r.sdkTokens),
  )} / ${ratio(
    sum((r) => r.rawCompactTokens),
    sum((r) => r.sdkTokens),
  )} |`,
);
process.stdout.write(`${lines.join("\n")}\n`);
