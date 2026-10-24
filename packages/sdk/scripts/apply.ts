// Runs one script through the engine and explains the outcome against the script's lines.
//
//   node scripts/apply.ts <script.ts | batch.json> [--out <outcome.json>]
//
// A `.json` input is a raw operation batch, as the experiment's hand-written ones. `--out` saves the binary's exact output; `examples/out/04-celiski.rejection.json` is made so.

import { writeFile } from "node:fs/promises";
import { relative } from "node:path";
import { fileURLToPath } from "node:url";
import { explain, format } from "@atelier/sdk";
import { proposal } from "@atelier/sdk/node";
import { EXAMPLE_ENVELOPE } from "../examples/index.ts";
import { applyBirth, loadOp, REPO_ROOT } from "./engine.ts";

const [file, flag, out] = process.argv.slice(2);
if (file === undefined || (flag !== undefined && (flag !== "--out" || out === undefined))) {
  process.stderr.write("usage: node scripts/apply.ts <script.ts> [--out <outcome.json>]\n");
  process.exit(2);
}

const { op, map } = await loadOp(file);
const { text, outcome } = applyBirth(proposal(EXAMPLE_ENVELOPE, op));
if (out !== undefined) {
  await writeFile(out, text);
}
const shorten = (f: string) => relative(REPO_ROOT, f.startsWith("file:") ? fileURLToPath(f) : f);
if ("accepted" in outcome) {
  process.stdout.write(
    `accepted ${outcome.accepted.hash} (${outcome.accepted.canonical.length} bytes)\n`,
  );
} else if ("rejected" in outcome) {
  process.stdout.write(`${format(explain(outcome.rejected, map), shorten)}\n`);
} else {
  process.stdout.write(`invalid proposal: ${JSON.stringify(outcome.invalid)}\n`);
}
