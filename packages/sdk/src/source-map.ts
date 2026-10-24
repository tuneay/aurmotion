// The source map: where in the script each part of the document was written, and how a
// rejection's paths and the solver's source labels find their way back to those lines
// (ADR 0051 §5, ADR 0058).

import type { CycleEdge, Fix, Issue, Rational, Rejection, Remedy } from "@atelier/types";

/** A place in a script: the file as the host names it, 1-based line and column. */
export interface Loc {
  readonly file: string;
  readonly line: number;
  readonly column: number;
}

/** One document path and the SDK call that wrote it. */
export interface SourceEntry {
  /** A document path (`spec/04` §3): `nodes/card`, `nodes/card/motions/enter`, `constraints/c`. */
  readonly path: string;
  readonly loc: Loc;
}

/** Every entry of one compiled script, sorted by path bytes. */
export interface SourceMap {
  readonly entries: readonly SourceEntry[];
}

/** Where a document path was written: the deepest entry at or above it. */
export interface Located {
  /** The path asked about. */
  readonly path: string;
  /** The entry that answered: `path` itself or its nearest ancestor; empty when none did. */
  readonly via: string;
  readonly loc: Loc | undefined;
}

/** Finds the deepest entry whose path is `path` or a `/`-ancestor of it. */
export function locate(map: SourceMap, path: string): Located {
  let best: SourceEntry | undefined;
  for (const entry of map.entries) {
    const covers = path === entry.path || path.startsWith(`${entry.path}/`);
    if (covers && (best === undefined || entry.path.length > best.path.length)) {
      best = entry;
    }
  }
  return { path, via: best?.path ?? "", loc: best?.loc };
}

/**
 * The document path a cycle edge's source label points at (`spec/03` §7.2). The label names a
 * rule; the path is the field that rule reads, so `locate` lands on the line that wrote it.
 */
export function labelPath(label: string): string {
  const colon = label.indexOf(":");
  const kind = colon === -1 ? label : label.slice(0, colon);
  const rest = colon === -1 ? "" : label.slice(colon + 1);
  const [node, motion] = splitOnce(rest, ".");
  switch (kind) {
    case "constraint":
      return `constraints/${rest}`;
    case "timing":
      return `nodes/${rest}/timing`;
    case "sequence": {
      const [, child] = splitOnce(rest, ":");
      return `nodes/${child}/transition_in`;
    }
    case "motion_duration":
      return `nodes/${node}/motions/${motion}/duration`;
    case "motion_role":
      return `nodes/${node}/motions/${motion}/role`;
    case "reading":
      return `nodes/${rest}/props`;
    case "primitive": {
      const [owner] = splitOnce(rest, ":");
      return `nodes/${owner}/props`;
    }
    case "containment":
      return motion === "" ? `nodes/${node}` : `nodes/${node}/motions/${motion}`;
    case "span":
      return `nodes/${rest}`;
    case "root":
      return "nodes/film";
    default:
      return "";
  }
}

function splitOnce(s: string, sep: string): [string, string] {
  const i = s.indexOf(sep);
  return i === -1 ? [s, ""] : [s.slice(0, i), s.slice(i + sep.length)];
}

/** A cycle edge with each of its sources placed in the script. */
export interface ExplainedEdge {
  readonly edge: CycleEdge;
  readonly sources: readonly { readonly label: string; readonly at: Located }[];
}

/** A remedy with each option placed in the script. */
export interface ExplainedRemedy {
  readonly remedy: Remedy;
  readonly options: readonly { readonly fix: Fix; readonly at: Located }[];
}

/** A rejection read against the script that produced the record. */
export interface Explained {
  readonly rejection: Rejection;
  readonly issues: readonly { readonly issue: Issue; readonly at: Located }[];
  readonly conflict:
    | {
        readonly excess_ms: Rational;
        readonly cycle: readonly ExplainedEdge[];
        readonly remedies: readonly ExplainedRemedy[];
      }
    | undefined;
}

/** Places every issue, cycle source and remedy option of `rejection` in the script. */
export function explain(rejection: Rejection, map: SourceMap): Explained {
  const at = (path: string): Located => locate(map, path);
  const conflict = rejection.conflict;
  return {
    rejection,
    issues: rejection.issues.map((issue) => ({ issue, at: at(issue.path) })),
    conflict:
      conflict === undefined
        ? undefined
        : {
            excess_ms: conflict.excess_ms,
            cycle: conflict.cycle.map((edge) => ({
              edge,
              sources: edge.sources.map((label) => ({ label, at: at(labelPath(label)) })),
            })),
            remedies: conflict.remedies.map((remedy) => ({
              remedy,
              options: remedy.options.map((fix) => ({ fix, at: at(fix.path) })),
            })),
          },
  };
}

/** `file:line:column`, with the file shortened by `shorten` (for example to a relative path). */
export function formatLoc(loc: Loc | undefined, shorten: (file: string) => string): string {
  return loc === undefined ? "(no script line)" : `${shorten(loc.file)}:${loc.line}:${loc.column}`;
}

function rational(r: Rational): string {
  return r.den === 1 ? `${r.num}` : `${r.num}/${r.den}`;
}

/** The explanation as text, one line per finding, source and option. */
export function format(explained: Explained, shorten: (file: string) => string = (f) => f): string {
  const lines: string[] = [];
  const where = (at: Located) => formatLoc(at.loc, shorten);
  lines.push(`rejected: ${explained.rejection.code}`);
  for (const { issue, at } of explained.issues) {
    lines.push(`  ${issue.code} at ${issue.path || "(root)"}: ${issue.detail}`);
    lines.push(`    ${where(at)}`);
  }
  const conflict = explained.conflict;
  if (conflict !== undefined) {
    lines.push(
      `conflict: ${rational(conflict.excess_ms)} ms missing over ${conflict.cycle.length} edges`,
    );
    conflict.cycle.forEach(({ edge, sources }, i) => {
      lines.push(`  ${i + 1}. ${edge.from} → ${edge.to} ≥ ${rational(edge.bound_ms)} ms`);
      for (const { label, at } of sources) {
        lines.push(`       ${label}  ${where(at)}`);
      }
    });
    for (const { remedy, options } of conflict.remedies) {
      lines.push(`  remedy for edge ${remedy.edge + 1} (${remedy.source}):`);
      for (const { fix, at } of options) {
        lines.push(`       ${fix.path}: ${JSON.stringify(fix.change)}  ${where(at)}`);
      }
    }
  }
  return lines.join("\n");
}
