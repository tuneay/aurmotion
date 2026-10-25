// Runs a golden example script through the engine's accept pipeline and writes what the render,
// the telemetry and the linter read (`docs/altin-ornekler-raporu.md`).
//
//   node scripts/golden.ts <script.ts> <out-dir>
//
// `<out-dir>/batch.json` is the compiled birth batch, `<out-dir>/document.json` the accepted
// canonical document; a rejection is explained against the script's lines and fails the run.

import { mkdir, writeFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { explain, format } from "@atelier/sdk";
import { proposal } from "@atelier/sdk/node";
import { batchText, EXAMPLE_ENVELOPE } from "../examples/index.ts";
import { applyBirth, loadOp, REPO_ROOT } from "./engine.ts";

const [file, out] = process.argv.slice(2);
if (file === undefined || out === undefined) {
  process.stderr.write("usage: node scripts/golden.ts <script.ts> <out-dir>\n");
  process.exit(2);
}

const { op, map } = await loadOp(file);
await mkdir(out, { recursive: true });
await writeFile(join(out, "batch.json"), batchText(op));
const { outcome } = applyBirth(proposal(EXAMPLE_ENVELOPE, op));
const shorten = (f: string) => relative(REPO_ROOT, f.startsWith("file:") ? fileURLToPath(f) : f);
if ("accepted" in outcome) {
  await writeFile(join(out, "document.json"), outcome.accepted.canonical);
  process.stdout.write(`accepted ${outcome.accepted.hash}\n`);
} else if ("rejected" in outcome) {
  process.stdout.write(`${format(explain(outcome.rejected, map), shorten)}\n`);
  process.exit(1);
} else {
  process.stdout.write(`invalid proposal: ${JSON.stringify(outcome.invalid)}\n`);
  process.exit(1);
}
