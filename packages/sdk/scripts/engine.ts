// Runs a proposal through the engine's accept pipeline with `atelier-doc-apply` (ADR 0059).
// Development tooling: the fixtures and the experiment use it; tests do not need cargo.

import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import type { Compiled } from "@atelier/sdk";
import { runScript } from "@atelier/sdk/node";
import type { Issue, Op, Proposal, Rejection } from "@atelier/types";

/** The repository root: three levels above `packages/sdk/scripts`. */
export const REPO_ROOT: string = fileURLToPath(new URL("../../../", import.meta.url));

/** What `atelier-doc-apply` reports. */
export type Outcome =
  | { readonly accepted: { readonly canonical: string; readonly hash: string } }
  | { readonly rejected: Rejection }
  | { readonly invalid: readonly Issue[] };

/** The binary's exact stdout and its parsed outcome. */
export interface Applied {
  readonly text: string;
  readonly outcome: Outcome;
}

/** Submits `proposal` as a document's birth; builds the binary first if it is stale. */
export function applyBirth(proposal: Proposal): Applied {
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
  return { text: run.stdout, outcome: JSON.parse(run.stdout) as Outcome };
}

/** A script's compiled batch, or a hand-written batch read from a `.json` file (no source map). */
export async function loadOp(file: string): Promise<Compiled> {
  if (file.endsWith(".json")) {
    const op = JSON.parse(await readFile(file, "utf8")) as Op;
    return { op, map: { entries: [] } };
  }
  return runScript(file);
}
