// The film script host (ADR 0051 §2, ADR 0074): a script runs in the engine's QuickJS sandbox,
// linked with the SDK into one module (`bundle.ts`), and comes back as the batch and source map
// the Node host would give, or as an error placed on the script's line. The sandbox has no clock,
// files, network or randomness; a runaway script hits its fuel and is refused by code.

import { spawnSync } from "node:child_process";
import type { Compiled, Loc } from "@atelier/sdk";
import { bundle, ScriptShapeError } from "./bundle.ts";
import { sandboxBinPath } from "./paths.ts";

/** What compiling a script in the sandbox gives. */
export type SandboxResult =
  | { readonly compiled: Compiled }
  /** The SDK or the script threw: the message, and where in the script when known. */
  | { readonly error: { readonly message: string; readonly loc?: Loc } }
  /** The sandbox refused the module: a code (`time_limit`, `memory_limit`, `syntax`…). */
  | { readonly refused: { readonly code: string; readonly message: string } };

/** Compiles `source` (a script's TypeScript text) named `file`. */
export function compileInSandbox(source: string, file: string): SandboxResult {
  let module: string;
  try {
    module = bundle(source, file);
  } catch (e) {
    if (e instanceof ScriptShapeError) {
      return { error: { message: e.message } };
    }
    throw e;
  }
  const run = spawnSync(sandboxBinPath(), {
    input: JSON.stringify({ module, entry: "compile", input: {} }),
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (run.error !== undefined) {
    throw run.error;
  }
  if (run.status !== 0) {
    throw new Error(`atelier-code-run failed (${run.status}): ${run.stderr}`);
  }
  const out = JSON.parse(run.stdout) as
    | { ok: { compiled: Compiled } | { error: { message: string; loc?: Loc } } }
    | { error: { code: string; message: string } };
  if ("error" in out) {
    return { refused: out.error };
  }
  return out.ok;
}
