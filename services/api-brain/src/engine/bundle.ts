// The film script's module for the sandbox (ADR 0074): the SDK and one script linked into a single
// JavaScript module, because the engine's sandbox has no module loader (ADR 0045). Types are
// stripped in place (Node's own stripper), so the script keeps its lines and columns; the SDK's
// modules become functions in dependency order; the script's `@atelier/sdk` import becomes a read
// of the linked SDK. Anything outside this narrow grammar is refused by name, never guessed at.

import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The SDK's sources: `packages/sdk/src`. */
const SDK_SRC = fileURLToPath(new URL("../../../../packages/sdk/src/", import.meta.url));

/** The SDK modules the sandbox needs: the core and the QuickJS host, never the Node host. */
const ENTRIES = ["index.ts", "quickjs.ts"] as const;

/** One linked module: its key, the keys it reads, its body. */
interface Linked {
  readonly key: string;
  readonly deps: readonly string[];
  readonly body: string;
}

const IMPORT = /^import\s*\{([^}]*)\}\s*from\s*"([^"]+)";?/gm;
const IMPORT_JSON = /^import\s+(\w+)\s+from\s+"([^"]+\.json)"\s+with\s*\{[^}]*\};?/gm;
const EXPORT_FROM = /^export\s*\{([^}]*)\}\s*from\s*"([^"]+)";?/gm;
const EXPORT_DECL = /^export\s+(function\*?|class|const|let)\s+([A-Za-z_$][\w$]*)/gm;
const LEFTOVER = /^\s*(import|export)\b/m;

/** `a, b as c` → `[["a", "a"], ["b", "c"]]`, skipping what type stripping emptied. */
function names(list: string): Array<[string, string]> {
  return list
    .split(",")
    .map((s) => s.trim())
    .filter((s) => s !== "")
    .map((s) => {
      const m = /^([\w$]+)(?:\s+as\s+([\w$]+))?$/.exec(s);
      if (m === null || m[1] === undefined) {
        throw new Error(`bundle: cannot read the binding \`${s}\``);
      }
      return [m[1], m[2] ?? m[1]];
    });
}

/** Replaces `text` keeping its line count, so later lines keep their numbers. */
function sameLines(text: string, replacement: string): string {
  const missing = text.split("\n").length - replacement.split("\n").length;
  if (missing < 0) {
    throw new Error("bundle: a replacement is longer than what it replaces");
  }
  return replacement + "\n".repeat(missing);
}

function keyOf(file: string): string {
  return relative(SDK_SRC, file).replace(/\.ts$/, "");
}

/** Links one SDK module and, recursively, the modules it imports. */
function linkSdk(file: string, done: Map<string, Linked>): void {
  const key = keyOf(file);
  if (done.has(key)) {
    return;
  }
  let body = stripTypeScriptTypes(readFileSync(file, "utf8"), { mode: "strip" });
  const deps: string[] = [];
  const exported: Array<[string, string]> = [];
  const dep = (spec: string): string => {
    if (!spec.startsWith("./")) {
      throw new Error(`bundle: ${key} imports \`${spec}\`; the SDK imports only its own modules`);
    }
    const target = resolve(dirname(file), spec);
    linkSdk(target, done);
    const k = keyOf(target);
    deps.push(k);
    return k;
  };
  body = body.replace(IMPORT_JSON, (text, local: string, spec: string) => {
    const json = readFileSync(resolve(dirname(file), spec), "utf8");
    return sameLines(text, `const ${local} = ${JSON.stringify(JSON.parse(json))};`);
  });
  body = body.replace(IMPORT, (text, list: string, spec: string) => {
    const k = dep(spec);
    const bound = names(list).map(([from, as]) => (from === as ? from : `${from}: ${as}`));
    return sameLines(text, `const { ${bound.join(", ")} } = __m[${JSON.stringify(k)}];`);
  });
  body = body.replace(EXPORT_FROM, (text, list: string, spec: string) => {
    const k = dep(spec);
    for (const [from, as] of names(list)) {
      exported.push([as, `__m[${JSON.stringify(k)}].${from}`]);
    }
    return sameLines(text, "");
  });
  body = body.replace(EXPORT_DECL, (_text, kind: string, name: string) => {
    exported.push([name, name]);
    return `${kind} ${name}`;
  });
  if (LEFTOVER.test(body)) {
    const line = body.split("\n").find((l) => LEFTOVER.test(l));
    throw new Error(`bundle: ${key} has a module statement the linker does not read: ${line}`);
  }
  const record = exported.map(([as, from]) => `${as}: ${from}`).join(", ");
  done.set(key, { key, deps, body: `${body}\nreturn { ${record} };` });
}

/** The SDK's modules in dependency order, as one text that defines `__m`. */
function sdkPrelude(): string {
  const done = new Map<string, Linked>();
  for (const entry of ENTRIES) {
    linkSdk(join(SDK_SRC, entry), done);
  }
  const order: string[] = [];
  const state = new Map<string, "visiting" | "done">();
  const visit = (key: string): void => {
    if (state.get(key) === "done") {
      return;
    }
    if (state.get(key) === "visiting") {
      throw new Error(`bundle: the SDK's modules import each other in a cycle at ${key}`);
    }
    state.set(key, "visiting");
    for (const d of done.get(key)?.deps ?? []) {
      visit(d);
    }
    state.set(key, "done");
    order.push(key);
  };
  for (const key of [...done.keys()].sort()) {
    visit(key);
  }
  const parts = order.map((key) => {
    const linked = done.get(key);
    return `__m[${JSON.stringify(key)}] = (() => {\n${linked?.body ?? ""}\n})();`;
  });
  return `const __m = {};\n${parts.join("\n")}\nconst __sdk = __m["index"];\n`;
}

let prelude: string | undefined;

/** The script's own grammar in the sandbox: imports from `@atelier/sdk` only, one default
 * export of a script. Returns the script with the same lines, ready to sit after the prelude. */
export function linkScript(source: string): string {
  let body = stripTypeScriptTypes(source, { mode: "strip" });
  body = body.replace(IMPORT, (text, list: string, spec: string) => {
    if (spec !== "@atelier/sdk") {
      throw new ScriptShapeError(`the script imports \`${spec}\`; it imports only @atelier/sdk`);
    }
    const bound = names(list).map(([from, as]) => (from === as ? from : `${from}: ${as}`));
    return sameLines(text, `const { ${bound.join(", ")} } = __sdk;`);
  });
  const defaults = body.match(/^export default /gm)?.length ?? 0;
  if (defaults !== 1) {
    throw new ScriptShapeError(
      "the script has one `export default script((f) => { … })` and no other export",
    );
  }
  // `export default ` and `const __main = ` are both 15 characters: the line keeps its columns.
  body = body.replace(/^export default /m, "const __main = ");
  if (LEFTOVER.test(body)) {
    const line = body.split("\n").find((l) => LEFTOVER.test(l));
    throw new ScriptShapeError(`the script has a module statement the sandbox cannot run: ${line}`);
  }
  return body;
}

/** A script outside the sandbox's grammar; the message is for the author. */
export class ScriptShapeError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ScriptShapeError";
  }
}

/** The module the sandbox runs: the SDK, the script, and `compile`, which compiles the script
 * with the QuickJS host and reports an SDK or runtime error with its script position. */
export function bundle(source: string, file: string): string {
  prelude ??= sdkPrelude();
  const script = linkScript(source);
  const first = prelude.split("\n").length;
  const lines = script.split("\n").length;
  const region = JSON.stringify({ file, first, lines, source: script });
  const entry = `
export function compile() {
  const region = ${region};
  const host = __m["quickjs"];
  const at = (error) => {
    const frames = String(error && error.stack || "").split("\\n");
    for (const frame of frames) {
      const m = /:(\\d+):(\\d+)\\)?\\s*$/.exec(frame);
      if (m === null) continue;
      const line = Number(m[1]);
      if (line >= region.first && line < region.first + region.lines) {
        const offset = host.offsetOf(region.source, line - region.first + 1, Number(m[2]));
        return { file: region.file, ...host.locOf(region.source, offset) };
      }
    }
    return undefined;
  };
  if (!__sdk.isScript(__main)) {
    return { error: { message: "the default export is not a script; write \`export default script((f) => { … })\`" } };
  }
  try {
    return { compiled: __sdk.compileScript(__main, host.regionHost(region)) };
  } catch (e) {
    const loc = e instanceof __sdk.SdkError && e.loc !== undefined ? e.loc : at(e);
    const message = e instanceof Error ? e.name + ": " + e.message : String(e);
    return loc === undefined ? { error: { message } } : { error: { message, loc } };
  }
}
`;
  return `${prelude}${script}\n${entry}`;
}
