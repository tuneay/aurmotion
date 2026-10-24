// The shape of an edit request in the correction-loop experiment (ADR 0062 §3, ADR 0076) and the
// two readings every edit gets: did it do what was asked (its own check on the documents and the
// solved timelines before and after), and did it stay in its scope (every changed path inside the
// edit's allowed paths). Both are written before either arm runs.

import type { Rational } from "@atelier/types";

/** A document and its solved timeline, as an edit's check reads them. */
export interface View {
  readonly doc: {
    readonly nodes: Record<string, NodeView>;
    readonly constraints: Record<string, Record<string, unknown>>;
    readonly tokens: Record<string, Record<string, unknown>>;
  };
  readonly anchors: Readonly<Record<string, Rational>>;
}

/** A node as the checks read it. */
export interface NodeView {
  readonly kind: string;
  readonly parent?: string;
  readonly use?: string;
  readonly props?: Record<string, Record<string, unknown>>;
  readonly motions?: Record<string, { readonly curve?: string; readonly duration?: unknown }>;
  readonly timing?: { readonly mode: string; readonly duration?: unknown };
  readonly transition_in?: Record<string, unknown>;
}

/** One edit request. */
export interface Edit {
  readonly id: string;
  /** The edit's class (`docs/cozumler.md` Y9.2). */
  readonly kind: "text" | "timing" | "style" | "structure" | "motion" | "bond";
  /** The user's words, in the film's language. */
  readonly request: string;
  /** Paths the edit may change: an exact path, or a prefix that ends with `/`; computed from the
   * views when the edit adds something whose id the writer chooses. */
  readonly scope: readonly string[] | ((before: View, after: View) => readonly string[]);
  /** Whether the edit did what was asked. */
  check(before: View, after: View): { readonly ok: boolean; readonly detail: string };
}

/** Milliseconds of a rational time. */
export function ms(r: Rational | undefined): number {
  return r === undefined ? Number.NaN : r.num / r.den;
}

/** Every path whose value differs between two documents, at the deepest level where they differ;
 * an added or removed key is its own path. Arrays compare whole. */
export function changedPaths(before: unknown, after: unknown, at = ""): string[] {
  if (JSON.stringify(before) === JSON.stringify(after)) {
    return [];
  }
  const isObject = (v: unknown): v is Record<string, unknown> =>
    typeof v === "object" && v !== null && !Array.isArray(v);
  if (!isObject(before) || !isObject(after)) {
    return [at];
  }
  const keys = [...new Set([...Object.keys(before), ...Object.keys(after)])].sort();
  return keys.flatMap((k) => changedPaths(before[k], after[k], at === "" ? k : `${at}/${k}`));
}

/** The changed paths that fall outside `scope`. */
export function outside(changed: readonly string[], scope: readonly string[]): string[] {
  return changed.filter(
    (path) =>
      !scope.some((s) => (s.endsWith("/") ? path.startsWith(s) || `${path}/` === s : path === s)),
  );
}

/** A check's result. */
export interface Checked {
  readonly ok: boolean;
  readonly detail: string;
}

/** The text of a text layer, or `undefined`. */
export function textOf(v: View, layer: string): string | undefined {
  const t = v.doc.nodes[layer]?.props?.["text"]?.["text"];
  return typeof t === "string" ? t : undefined;
}

/** `a − b` in milliseconds between two anchors of a view. */
export function gap(v: View, a: string, b: string): number {
  return ms(v.anchors[a]) - ms(v.anchors[b]);
}

/** A layer's text became `expected`. */
export function textIs(layer: string, expected: string): Edit["check"] {
  return (_before, after) => {
    const actual = textOf(after, layer);
    return { ok: actual === expected, detail: `${layer}: "${actual ?? "(none)"}"` };
  };
}

/** The gap `a − b` changed by `delta` ms (± `tolerance`). */
export function gapChangedBy(a: string, b: string, delta: number, tolerance = 0): Edit["check"] {
  return (before, after) => {
    const was = gap(before, a, b);
    const is = gap(after, a, b);
    return {
      ok: Math.abs(is - was - delta) <= tolerance,
      detail: `${a} − ${b}: ${was} → ${is} ms (wanted ${delta >= 0 ? "+" : ""}${delta})`,
    };
  };
}

/** A token's field became `expected`. */
export function tokenField(token: string, field: string, expected: unknown): Edit["check"] {
  return (_before, after) => {
    const actual = after.doc.tokens[token]?.[field];
    return {
      ok: JSON.stringify(actual) === JSON.stringify(expected),
      detail: `${token}.${field}: ${JSON.stringify(actual)}`,
    };
  };
}

/** A motion now runs on the library curve `curve`. */
export function curveIs(layer: string, slot: string, curve: string): Edit["check"] {
  return (_before, after) => {
    const actual = after.doc.nodes[layer]?.motions?.[slot]?.curve;
    return { ok: actual === curve, detail: `${layer}.${slot}: ${actual ?? "(none)"}` };
  };
}

/** Every check holds. */
export function all(...checks: Edit["check"][]): Edit["check"] {
  return (before, after) => {
    const results = checks.map((c) => c(before, after));
    return { ok: results.every((r) => r.ok), detail: results.map((r) => r.detail).join("; ") };
  };
}

/** The layer an edit names, found in the view before the edit: by the plan's id when the film has
 * it, else by its copy. A birth that named a layer otherwise still meets the same request. */
export function layerIn(v: View, id: string, text?: string): string | undefined {
  if (v.doc.nodes[id] !== undefined) {
    return id;
  }
  if (text === undefined) {
    return undefined;
  }
  return Object.keys(v.doc.nodes)
    .sort()
    .find((k) => textOf(v, k) === text);
}

/** The text layers under `shot` in the view, by id. */
export function textLayersUnder(v: View, shot: string): string[] {
  return Object.keys(v.doc.nodes)
    .sort()
    .filter((k) => v.doc.nodes[k]?.parent === shot && textOf(v, k) !== undefined);
}

/** The scope of an edit for this pair of views. */
export function scopeOf(edit: Edit, before: View, after: View): readonly string[] {
  return typeof edit.scope === "function" ? edit.scope(before, after) : edit.scope;
}
