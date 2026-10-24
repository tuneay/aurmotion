// The QuickJS host (A4.2, ADR 0074): the brain runs a script in the engine's sandbox (ADR 0045)
// as one module that holds the SDK and the script. Every call site names that one module, so a
// script position is a line inside the script's known range, shifted back to the script's own
// numbering. QuickJS-ng gives V8's structured call sites with two differences this host undoes,
// so a script's source map is the Node host's, entry for entry:
//
// - its columns count UTF-8 bytes; V8's count UTF-16 code units;
// - a frame's position is the last source position before the call (often an argument, such
//   as `ms` in `f.constraint("c", a.after(b, ms(0)), "…")`); V8's is the called name.
//
// The host knows the called name from the frame inside the script's (the SDK method the script
// called) and finds that call in the script's text: the nearest call of that name whose span
// holds the reported position.

import type { Host } from "./host.ts";
import type { Loc } from "./source-map.ts";

/** Where the script sits in the module the sandbox runs. */
export interface Region {
  /** The name a script position reports: the script's own file name. */
  readonly file: string;
  /** The module line of the script's line 1. */
  readonly first: number;
  /** How many lines the script has. */
  readonly lines: number;
  /** The script's text as the sandbox runs it (types stripped in place). */
  readonly source: string;
}

/** The call site methods QuickJS-ng and V8 share; the SDK reads no other. */
interface CallSite {
  getFunctionName(): string | null;
  getLineNumber(): number | null;
  getColumnNumber(): number | null;
}

/** `Error`'s V8 extensions, which QuickJS-ng also has and the language's own types do not name. */
interface StackApi {
  captureStackTrace(target: object): void;
  prepareStackTrace: ((error: Error, sites: CallSite[]) => unknown) | undefined;
  stackTraceLimit: number;
}

/** One call in a script's text: the called name, where it starts, where its argument list ends. */
export interface CallSpan {
  readonly name: string;
  /** UTF-16 offset of the name's first character. */
  readonly start: number;
  /** UTF-16 offset of the closing parenthesis. */
  readonly end: number;
}

const IDENT = /[A-Za-z0-9_$]/;

/** Every `name(…)` in `source`, skipping strings, template literals and comments. */
export function calls(source: string): CallSpan[] {
  const out: CallSpan[] = [];
  const open: Array<{ name: string; start: number } | undefined> = [];
  // The brace depth at which each open template substitution (`${`) returns to its text.
  const templates: number[] = [];
  let braces = 0;
  let i = 0;
  /** Skips a template literal's text from just after its opening `` ` `` or a closing `}`. */
  const templateText = (): void => {
    while (i < source.length && source[i] !== "`") {
      if (source[i] === "\\") {
        i += 2;
      } else if (source[i] === "$" && source[i + 1] === "{") {
        templates.push(braces);
        braces += 1;
        i += 2;
        return;
      } else {
        i += 1;
      }
    }
    i += 1;
  };
  while (i < source.length) {
    const c = source[i] ?? "";
    const next = source[i + 1] ?? "";
    if (c === "/" && next === "/") {
      while (i < source.length && source[i] !== "\n") {
        i += 1;
      }
    } else if (c === "/" && next === "*") {
      const close = source.indexOf("*/", i + 2);
      i = close < 0 ? source.length : close + 2;
    } else if (c === '"' || c === "'") {
      i += 1;
      while (i < source.length && source[i] !== c) {
        i += source[i] === "\\" ? 2 : 1;
      }
      i += 1;
    } else if (c === "`") {
      i += 1;
      templateText();
    } else if (c === "{") {
      braces += 1;
      i += 1;
    } else if (c === "}") {
      braces -= 1;
      i += 1;
      if (templates.at(-1) === braces) {
        templates.pop();
        templateText();
      }
    } else if (c === "(") {
      let j = i - 1;
      while (j >= 0 && /\s/.test(source[j] ?? "")) {
        j -= 1;
      }
      let k = j;
      while (k >= 0 && IDENT.test(source[k] ?? "")) {
        k -= 1;
      }
      const name = source.slice(k + 1, j + 1);
      open.push(name === "" || /^[0-9]/.test(name) ? undefined : { name, start: k + 1 });
      i += 1;
    } else if (c === ")") {
      const call = open.pop();
      if (call !== undefined) {
        out.push({ ...call, end: i });
      }
      i += 1;
    } else {
      i += 1;
    }
  }
  return out.sort((a, b) => a.start - b.start);
}

/** The UTF-16 offset of QuickJS's position (1-based line, 1-based UTF-8 byte column). */
export function offsetOf(source: string, line: number, byteColumn: number): number {
  let offset = 0;
  for (let l = 1; l < line; l += 1) {
    const nl = source.indexOf("\n", offset);
    if (nl < 0) {
      return source.length;
    }
    offset = nl + 1;
  }
  let bytes = 1;
  while (bytes < byteColumn && offset < source.length && source[offset] !== "\n") {
    const code = source.codePointAt(offset) ?? 0;
    bytes += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
    offset += code > 0xffff ? 2 : 1;
  }
  return offset;
}

/** V8's position of `offset`: 1-based line and 1-based UTF-16 column. */
export function locOf(source: string, offset: number): { line: number; column: number } {
  const before = source.slice(0, offset);
  const nl = before.lastIndexOf("\n");
  return { line: before.split("\n").length, column: offset - nl };
}

/** The call of `name` that holds `offset`: the nearest one before it whose argument list has not
 * closed. `undefined` when the text has none. */
export function callAt(
  spans: readonly CallSpan[],
  name: string,
  offset: number,
): CallSpan | undefined {
  let best: CallSpan | undefined;
  for (const span of spans) {
    if (span.name === name && span.start <= offset && offset <= span.end) {
      if (best === undefined || span.start > best.start) {
        best = span;
      }
    }
  }
  return best;
}

/** A host whose positions are the call sites inside `region`, in the script's numbering and in
 * V8's terms. */
export function regionHost(region: Region): Host {
  let spans: CallSpan[] | undefined;
  return {
    locate(): Loc | undefined {
      const api = Error as unknown as StackApi;
      const previousPrepare = api.prepareStackTrace;
      const previousLimit = api.stackTraceLimit;
      api.stackTraceLimit = 64;
      api.prepareStackTrace = (_error, sites) => sites;
      const holder: { stack?: unknown } = {};
      api.captureStackTrace(holder);
      const sites = holder.stack as CallSite[];
      api.prepareStackTrace = previousPrepare;
      api.stackTraceLimit = previousLimit;
      for (const [index, site] of sites.entries()) {
        const line = site.getLineNumber();
        const column = site.getColumnNumber();
        if (line === null || column === null) {
          continue;
        }
        if (line < region.first || line >= region.first + region.lines) {
          continue;
        }
        const own = line - region.first + 1;
        const offset = offsetOf(region.source, own, column);
        const called = sites[index - 1]?.getFunctionName();
        spans ??= calls(region.source);
        const call =
          called === null || called === undefined ? undefined : callAt(spans, called, offset);
        const at = locOf(region.source, call === undefined ? offset : call.start);
        return { file: region.file, line: at.line, column: at.column };
      }
      return undefined;
    },
  };
}
