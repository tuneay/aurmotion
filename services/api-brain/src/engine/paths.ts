// Where the engine's two build products are: the core's WebAssembly module and the sandbox's
// process (ADR 0074). Both come from `pnpm --filter @atelier/api-brain build:engine`; a missing
// one is an error that names the command, never a fallback.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The repository root. */
export const REPO_ROOT: string = fileURLToPath(new URL("../../../../", import.meta.url));

/** Cargo's target directory: `CARGO_TARGET_DIR` when set, else the workspace's `target/`. */
export function targetDir(): string {
  const { CARGO_TARGET_DIR: dir } = process.env;
  return dir ?? join(REPO_ROOT, "target");
}

/** The engine core as WebAssembly. */
export function coreWasmPath(): string {
  return need(join(targetDir(), "wasm32-unknown-unknown", "release", "atelier_core.wasm"));
}

/** The sandbox as a process. */
export function sandboxBinPath(): string {
  return need(join(targetDir(), "release", "atelier-code-run"));
}

function need(path: string): string {
  if (!existsSync(path)) {
    throw new Error(`${path} is missing; run \`pnpm --filter @atelier/api-brain build:engine\``);
  }
  return path;
}
