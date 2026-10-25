// ADR 0062 §4: the real tokenizer against A4.0's token estimate. The five example scripts and the
// five hand-written raw batches of A4.0's experiment (readable, and compact: the same JSON without
// whitespace), counted with Opus 5.5's tokenizer; the ratios beside the estimate's (1.91× readable,
// 1.53× compact, a4.0-sdk-deney-raporu.md §3).
//
//   node services/api-brain/scripts/density-real.ts

import { readFileSync } from "node:fs";
import { anthropicMessages, Model } from "../src/model/client.ts";
import { requireKey } from "./env.ts";

requireKey();
const model = new Model(anthropicMessages());
const sdk = new URL("../../../packages/sdk/examples/", import.meta.url);
const raw = new URL("../../../packages/sdk/experiment/raw/", import.meta.url);
const names = [
  "01-tek-baslik",
  "02-kart-basliktan-sonra",
  "03-m2-0001-54-67",
  "04-celiski",
  "05-elle-sabitleme",
];
const rows = [
  "| Example | SDK (tok) | Raw readable (tok) | Raw compact (tok) | Readable / SDK | Compact / SDK |",
  "|---|---|---|---|---|---|",
];
let s = 0;
let r = 0;
let c = 0;
for (const name of names) {
  const script = readFileSync(new URL(`${name}.ts`, sdk), "utf8");
  const readable = readFileSync(new URL(`${name}.batch.json`, raw), "utf8");
  const compact = JSON.stringify(JSON.parse(readable));
  const [ts, tr, tc] = [
    await model.tokens(script),
    await model.tokens(readable),
    await model.tokens(compact),
  ];
  s += ts;
  r += tr;
  c += tc;
  rows.push(
    `| ${name} | ${ts} | ${tr} | ${tc} | ${(tr / ts).toFixed(2)} | ${(tc / ts).toFixed(2)} |`,
  );
}
rows.push(`| **Total** | ${s} | ${r} | ${c} | ${(r / s).toFixed(2)} | ${(c / s).toFixed(2)} |`);
process.stdout.write(
  `${rows.join("\n")}\n\nEstimate (A4.0): readable 1.91×, compact 1.53×. Token counts: ${model.ledger.counts} (free).\n`,
);
