// The real applier: `atelier-doc-apply`, the engine's accept pipeline as a binary (ADR 0059).
// Development tooling; the tests use committed outcomes and do not need cargo.

import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import type { Proposal } from "@atelier/types";
import type { Outcome } from "./harness.ts";

/** The repository root: two levels above `directives/ci`. */
export const REPO_ROOT: string = fileURLToPath(new URL("../../", import.meta.url));

/** Submits `proposal` as a document's birth; builds the binary first if it is stale. */
export async function applyWithEngine(proposal: Proposal): Promise<Outcome> {
  const run = spawnSync(
    "cargo",
    ["run", "--quiet", "--locked", "-p", "atelier-engine", "--bin", "atelier-doc-apply"],
    {
      cwd: REPO_ROOT,
      input: JSON.stringify(proposal),
      encoding: "utf8",
      maxBuffer: 64 * 1024 * 1024,
    },
  );
  if (run.error !== undefined) {
    throw run.error;
  }
  if (run.status !== 0) {
    throw new Error(`atelier-doc-apply failed (${run.status}):\n${run.stderr}`);
  }
  return JSON.parse(run.stdout) as Outcome;
}
