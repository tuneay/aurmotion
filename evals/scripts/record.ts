// Records the A/B dry run's verdicts (ADR 0103 §4): the fake model judges' verdicts and the fake
// panelists' filled ballots, written once to `fixtures/judging/dry-run.json`. The analysis reads
// the recorded file, as it will read a real run's; a test checks that recording again gives the
// same bytes. Simulated; never evidence about a film.
//
//   node evals/scripts/record.ts

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { canonical } from "../src/canonical.ts";
import { REPO_ROOT } from "../src/golden.ts";
import type { AbPlan } from "../src/plan.ts";
import { recordDryRun } from "../src/reports.ts";

const plan = JSON.parse(
  readFileSync(join(REPO_ROOT, "evals/plans/ab-v1-v2.json"), "utf8"),
) as AbPlan;
const dir = join(REPO_ROOT, "evals/fixtures/judging");
mkdirSync(dir, { recursive: true });
writeFileSync(join(dir, "dry-run.json"), canonical(recordDryRun(plan)));
process.stdout.write(`recorded ${join(dir, "dry-run.json")}\n`);
