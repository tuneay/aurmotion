// The first return of the compile loop (ADR 0051 §5): `tsc`'s diagnostics on a script, under
// the compiler options of the directives package, so an author's type error comes back as a
// line and a message, not as a crash. TypeScript 7 ships no stable compiler API, so `tsc` runs
// as a process on a one-file project written to a temporary folder.

import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** One diagnostic on the script. */
export interface Diagnostic {
  readonly line: number;
  readonly column: number;
  readonly code: number;
  readonly message: string;
}

const TSCONFIG = fileURLToPath(new URL("../tsconfig.json", import.meta.url));
const TSC = fileURLToPath(new URL("../node_modules/.bin/tsc", import.meta.url));
/** Where `types: ["node"]` resolves from: the project's own node_modules, not the temp folder's. */
const TYPE_ROOTS = [fileURLToPath(new URL("../node_modules/@types", import.meta.url))];
const LINE = /^(.+)\((\d+),(\d+)\): error TS(\d+): (.*)$/;

/** `tsc`'s diagnostics for `script`, in line order; empty when the script typechecks. */
export function typecheck(script: string, tsconfig: string = TSCONFIG): readonly Diagnostic[] {
  const dir = mkdtempSync(join(tmpdir(), "atelier-typecheck-"));
  try {
    const project = join(dir, "tsconfig.json");
    writeFileSync(
      project,
      JSON.stringify(
        {
          extends: tsconfig,
          compilerOptions: { typeRoots: TYPE_ROOTS },
          include: [],
          files: [script],
        },
        null,
        2,
      ),
    );
    const cwd = dirname(script);
    const run = spawnSync(TSC, ["-p", project, "--noEmit", "--pretty", "false"], {
      cwd,
      encoding: "utf8",
      maxBuffer: 16 * 1024 * 1024,
    });
    if (run.error !== undefined) {
      throw run.error;
    }
    const out: Diagnostic[] = [];
    for (const raw of run.stdout.split("\n")) {
      const m = LINE.exec(raw);
      if (m === null) {
        const last = out.at(-1);
        if (last !== undefined && raw.startsWith("  ")) {
          out[out.length - 1] = { ...last, message: `${last.message}\n${raw.trim()}` };
        }
        continue;
      }
      const [, file, line, column, code, message] = m;
      if (
        file === undefined ||
        resolve(cwd, file) !== resolve(script) ||
        line === undefined ||
        column === undefined ||
        code === undefined
      ) {
        continue;
      }
      out.push({
        line: Number(line),
        column: Number(column),
        code: Number(code),
        message: message ?? "",
      });
    }
    if (run.status !== 0 && out.length === 0 && run.stdout.trim() !== "") {
      throw new Error(`tsc failed:\n${run.stdout}${run.stderr}`);
    }
    return out.sort((a, b) => a.line - b.line || a.column - b.column);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
