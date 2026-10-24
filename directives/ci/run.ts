// Runs the directive CI on the current set with the fixture author (the committed example
// scripts) and the engine, and prints the report; with `--champion <report.json>` it also prints
// the ratchet's verdict and fails on a regression.
//
//   node directives/ci/run.ts [--champion <report.json>] [--out <report.json>]
//
// A model author replaces the fixture author in A4.2; the harness does not change.

import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { BRIEFS } from "./briefs.ts";
import { applyWithEngine } from "./engine.ts";
import { evaluate, type Report, ratchet } from "./harness.ts";
import { checkSet, loadSet } from "./manifest.ts";

const args = process.argv.slice(2);
const option = (name: string): string | undefined => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const root = new URL("../", import.meta.url);
const set = await loadSet(root);
const problems = checkSet(set);
if (problems.length > 0) {
  process.stderr.write(`${problems.join("\n")}\n`);
  process.exit(1);
}
const examples = new URL("../../packages/sdk/examples/", import.meta.url);
const report = await evaluate(
  set,
  BRIEFS,
  async (brief) => fileURLToPath(new URL(`${brief.example}.ts`, examples)),
  applyWithEngine,
);
for (const r of report.results) {
  process.stdout.write(`${r.met ? "met " : "miss"} ${r.example}: ${r.detail}\n`);
}
process.stdout.write(`${report.met}/${report.total} met; set ${report.set.slice(0, 12)}\n`);
const out = option("--out");
if (out !== undefined) {
  await writeFile(out, `${JSON.stringify(report, null, 2)}\n`);
}
const champion = option("--champion");
if (champion !== undefined) {
  const before = JSON.parse(await readFile(champion, "utf8")) as Report;
  const verdict = ratchet(before, report);
  process.stdout.write(
    `ratchet: ${verdict.verdict}${verdict.regressions.length > 0 ? ` (${verdict.regressions.join(", ")})` : ""}\n`,
  );
  if (verdict.verdict === "regressed") {
    process.exit(1);
  }
}
