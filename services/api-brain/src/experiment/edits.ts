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
  /** Paths the edit may change: an exact path, or a prefix that ends with `/`. */
  readonly scope: readonly string[];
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
