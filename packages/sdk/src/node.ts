// The Node host (A4.0): runs a script module with V8's call sites as the source of script
// positions. Node strips types in place, so a `.ts` script's lines and columns are its own; no
// JavaScript source map is needed. The QuickJS host of the brain (A4.2) supplies its own `Host`.

import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import type { Op, Proposal } from "@atelier/types";
import { type Compiled, compileScript, isScript } from "./film.ts";
import type { Host } from "./host.ts";
import type { DistributiveOmit } from "./refs.ts";
import type { Loc } from "./source-map.ts";

/** The directory of the SDK's own sources; frames inside it are the SDK, not the script. */
const SDK_DIR = new URL("./", import.meta.url).href;

/** A host that reads the script position from V8's structured stack trace. */
export function v8Host(): Host {
  return {
    locate(): Loc | undefined {
      const previousPrepare = Error.prepareStackTrace;
      const previousLimit = Error.stackTraceLimit;
      Error.stackTraceLimit = 32;
      Error.prepareStackTrace = (_error, callSites) => callSites;
      const holder: { stack?: unknown } = {};
      Error.captureStackTrace(holder);
      const sites = holder.stack as NodeJS.CallSite[];
      Error.prepareStackTrace = previousPrepare;
      Error.stackTraceLimit = previousLimit;
      for (const site of sites) {
        const file = site.getFileName();
        if (
          file === undefined ||
          file === null ||
          file.startsWith(SDK_DIR) ||
          file.startsWith("node:")
        ) {
          continue;
        }
        const line = site.getLineNumber();
        const column = site.getColumnNumber();
        if (line === null || column === null) {
          continue;
        }
        return { file, line, column };
      }
      return undefined;
    },
  };
}

/** Imports a script module (a path or a `file:` URL) and compiles its default export. */
export async function runScript(file: string): Promise<Compiled> {
  const url = file.startsWith("file:") ? file : pathToFileURL(resolve(file)).href;
  const module: unknown = await import(url);
  const exported = (module as { default?: unknown }).default;
  if (!isScript(exported)) {
    throw new Error(
      `${file}: the default export is not a script; write \`export default script(…)\``,
    );
  }
  return compileScript(exported, v8Host());
}

/** A record's envelope without its operation (`spec/04` §1). */
export type Envelope = DistributiveOmit<Proposal, "type" | "payload">;

/** The proposal that submits `op` under `envelope`. */
export function proposal(envelope: Envelope, op: Op): Proposal {
  return { ...envelope, ...op };
}
