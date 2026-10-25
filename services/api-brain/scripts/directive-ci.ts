// The directive CI with the model author (ADR 0066 §3, ADR 0075): the five briefs written by the
// director and the motion designer in one pass, run through tsc, the sandbox and the engine core,
// counted as acceptances (a model cannot know the golden bytes). The report and its provenance
// (the set's hash, the agents' `role@version`, the model, every call) are kept; with a champion
// report the ratchet reads the two.
//
//   node services/api-brain/scripts/directive-ci.ts <label> [--champion <report.json>] [--facts]

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { BRIEFS, checkSet, evaluate, loadSet, type Report, ratchet } from "@atelier/directives/ci";
import { type Authored, coreApplier, modelAuthor, sandboxCompiler } from "../src/ci-author.ts";
import { Core } from "../src/engine/core.ts";
import { anthropicMessages, EFFORT, Ledger, MODEL, Model } from "../src/model/client.ts";
import { actorOf } from "../src/model/prompt.ts";
import { envelopeFor } from "../src/pipeline.ts";
import { requireKey } from "./env.ts";

const args = process.argv.slice(2);
const label = args[0];
if (label === undefined || label.startsWith("--")) {
  process.stderr.write("usage: directive-ci.ts <label> [--champion <report.json>] [--facts]\n");
  process.exit(2);
}
const option = (name: string): string | undefined => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
requireKey();
const set = await loadSet(new URL("../../../directives/", import.meta.url));
const problems = checkSet(set);
if (problems.length > 0) {
  process.stderr.write(`${problems.join("\n")}\n`);
  process.exit(1);
}
const core = Core.load();
const scripts = fileURLToPath(new URL(`../runs/ci-${label}/`, import.meta.url));
mkdirSync(scripts, { recursive: true });
// Every call is appended to calls.jsonl as it returns, so a stopped run keeps its count.
const model = new Model(anthropicMessages(), new Ledger(`${scripts}calls.jsonl`));
const authored: Authored[] = [];
const designer = actorOf(set, "motion-designer");
const report = await evaluate(
  set,
  BRIEFS,
  modelAuthor(model, core, scripts, authored, args.includes("--facts")),
  coreApplier(core),
  {
    envelope: envelopeFor(core.hash(set.hash), designer),
    compile: sandboxCompiler,
    match: "accepted",
  },
);
const provenance = {
  set: set.hash,
  files: set.files.map((f) => `${f.header.id}@${f.header.version}`),
  actors: { director: actorOf(set, "director"), motion_designer: designer },
  model: MODEL,
  effort: { director: EFFORT.director, "motion-designer": EFFORT["motion-designer"] },
  facts: args.includes("--facts"),
  authored,
  calls: model.ledger.calls,
  totals: model.ledger.total(),
};
const reports = new URL("../../../directives/ci/reports/", import.meta.url);
mkdirSync(reports, { recursive: true });
const out = new URL(`${label}.json`, reports);
writeFileSync(out, `${JSON.stringify({ provenance, report }, null, 2)}\n`);
for (const r of report.results) {
  process.stdout.write(`${r.met ? "met " : "miss"} ${r.example}: ${r.detail}\n`);
}
process.stdout.write(
  `${report.met}/${report.total} met (${report.match}); set ${report.set.slice(0, 12)}; ${model.ledger.calls.length} calls, $${model.ledger.total().usd.toFixed(2)}\n`,
);
const champion = option("--champion");
if (champion !== undefined) {
  const before = (JSON.parse(readFileSync(champion, "utf8")) as { report: Report }).report;
  const verdict = ratchet(before, report);
  process.stdout.write(
    `ratchet: ${verdict.verdict}${verdict.regressions.length > 0 ? ` (regressed: ${verdict.regressions.join(", ")})` : ""}${verdict.improvements.length > 0 ? ` (improved: ${verdict.improvements.join(", ")})` : ""}\n`,
  );
}
