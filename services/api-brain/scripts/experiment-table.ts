// The experiment's tables (ADR 0076) from `results.json`: per arm the birth, then each edit and the
// edits' totals: attempts and pipeline submissions until accepted, first-try acceptances, patch
// size in real tokens, correct and in-scope edits, the plans' timing misses, wall clock, cost; and
// the claims tool's calls where the run had one (ADR 0076's second measurement).
//
//   node services/api-brain/scripts/experiment-table.ts <out-dir>...
//
// Several out-dirs (repetitions, or arms run apart) are read together, each arm named by its dir.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Step } from "../src/experiment/run.ts";

const dirs = process.argv.slice(2);
if (dirs.length === 0) {
  process.stderr.write("usage: experiment-table.ts <out-dir>...\n");
  process.exit(2);
}
type Arm = { steps: Step[]; totals: { calls: number; counts: number; usd: number } };
const results: Record<string, Arm> = {};
for (const dir of dirs) {
  const one = JSON.parse(readFileSync(join(dir, "results.json"), "utf8")) as Record<string, Arm>;
  for (const [arm, value] of Object.entries(one)) {
    results[dirs.length === 1 ? arm : `${arm} (${dir.split("/").pop() ?? dir})`] = value;
  }
}

const median = (xs: number[]): number => {
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length === 0
    ? Number.NaN
    : s.length % 2 === 1
      ? (s[m] ?? 0)
      : ((s[m - 1] ?? 0) + (s[m] ?? 0)) / 2;
};
const yes = (b: boolean | undefined): string => (b === undefined ? "–" : b ? "yes" : "no");

const lines: string[] = [];
for (const [arm, { steps, totals }] of Object.entries(results)) {
  lines.push(`### ${arm}`, "");
  lines.push(
    "| Step | Done | Attempts | Applies | Claim calls | Turns | Patch (tok) | Written (tok) | Correct | In scope | Plan misses | Wall (s) | USD |",
    "|---|---|---|---|---|---|---|---|---|---|---|---|---|",
  );
  for (const s of steps) {
    lines.push(
      `| ${s.step} | ${yes(s.done)} | ${s.attempts} | ${s.applies} | ${s.claimCalls ?? "–"} | ${s.turns} | ${s.patch.tokens} | ${s.written.tokens} | ${yes(s.correct?.ok)} | ${yes(s.scope?.ok)} | ${s.planMissed} | ${(s.wallMs / 1000).toFixed(1)} | ${s.usd.toFixed(3)} |`,
    );
  }
  const edits = steps.filter((s) => s.step !== "birth");
  const done = edits.filter((s) => s.done);
  lines.push(
    "",
    `Edits: ${done.length}/${edits.length} done; first-try acceptances ${edits.filter((s) => s.done && s.attempts === 1).length}; attempts total ${edits.reduce((a, s) => a + s.attempts, 0)}, median ${median(edits.map((s) => s.attempts))}; claim calls ${edits.reduce((a, s) => a + (s.claimCalls ?? 0), 0)}; correct ${edits.filter((s) => s.correct?.ok).length}; in scope ${edits.filter((s) => s.scope?.ok).length}; patch median ${median(done.map((s) => s.patch.tokens))} tok, total ${done.reduce((a, s) => a + s.patch.tokens, 0)}; written total ${edits.reduce((a, s) => a + s.written.tokens, 0)} tok; wall median ${(median(edits.map((s) => s.wallMs)) / 1000).toFixed(1)} s. Arm: ${totals.calls} calls, ${totals.counts} token counts, $${totals.usd.toFixed(2)}.`,
    "",
  );
}
process.stdout.write(`${lines.join("\n")}\n`);
