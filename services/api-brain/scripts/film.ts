// A brief to a film (A4.2's definition of done): routes, the shot list through the product-swap
// gate, the look, the script through the four returns, the animatic and the provenance record.
//
//   node services/api-brain/scripts/film.ts <brief.json> <out-dir>
//
// The brief file holds `text`, `language`, `product` and `brandKit`. The route is the fixed
// choice (the first); in the product the user chooses (⏸).

import { mkdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { loadSet } from "@atelier/directives/ci";
import { Core } from "../src/engine/core.ts";
import { anthropicMessages, Ledger, Model } from "../src/model/client.ts";
import { makeFilm } from "../src/pipeline.ts";
import { requireKey } from "./env.ts";

const [briefPath, outDir] = process.argv.slice(2);
if (briefPath === undefined || outDir === undefined) {
  process.stderr.write("usage: film.ts <brief.json> <out-dir>\n");
  process.exit(2);
}
requireKey();
const input = JSON.parse(readFileSync(briefPath, "utf8")) as {
  text: string;
  language: string;
  product: string;
  brandKit: string;
};
const dir = resolve(outDir);
mkdirSync(dir, { recursive: true });
const set = await loadSet(new URL("../../../directives/", import.meta.url));
// Every call is appended to calls.jsonl as it returns, so a stopped run keeps its count.
const model = new Model(anthropicMessages(), new Ledger(resolve(dir, "calls.jsonl")));
const provenance = await makeFilm({
  model,
  core: Core.load(),
  set,
  brief: { text: input.text, language: input.language, product: input.product },
  brandKit: input.brandKit,
  dir,
});
process.stdout.write(
  `${JSON.stringify(
    {
      done: provenance.done,
      chosen: provenance.chosen,
      document: provenance.document,
      attempts: provenance.attempts,
      swapRounds: provenance.swap.length,
      totals: provenance.totals,
    },
    null,
    2,
  )}\n`,
);
