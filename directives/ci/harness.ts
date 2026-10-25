// Evaluates one directive version on the briefs: the author (a model in A4.2, the committed
// example scripts here) writes a script per brief; the script is typechecked, compiled with the
// SDK and applied through the engine's accept pipeline; the outcome is compared with the brief's
// expectation (the golden hash, or 04's rejection). The ratchet then compares two reports.

import { type Compiled, explain, format } from "@atelier/sdk";
import { type Envelope, proposal, runScript } from "@atelier/sdk/node";
import type { Issue, Proposal, Rejection } from "@atelier/types";
import type { Brief, Expectation } from "./briefs.ts";
import { EXAMPLE_ENVELOPE } from "./briefs.ts";
import type { DirectiveSet } from "./manifest.ts";
import { type Diagnostic, typecheck } from "./typecheck.ts";

/** What `atelier-doc-apply` reports (ADR 0059 §2). */
export type Outcome =
  | { readonly accepted: { readonly canonical: string; readonly hash: string } }
  | { readonly rejected: Rejection }
  | { readonly invalid: readonly Issue[] };

/** Writes the script for a brief under a directive set; returns the script's path. */
export type Author = (brief: Brief, set: DirectiveSet) => Promise<string>;

/** Submits a proposal to the accept pipeline. */
export type Applier = (proposal: Proposal) => Promise<Outcome>;

/** One brief's result. */
export interface BriefResult {
  readonly example: string;
  readonly script: string;
  /** `tsc`'s diagnostics; the first return. */
  readonly diagnostics: readonly Diagnostic[];
  /** Whether the SDK compiled the script to a batch. */
  readonly compiled: boolean;
  /** The SDK's or the host's error when it did not. */
  readonly error?: string;
  /** The accept pipeline's outcome, when the script compiled. */
  readonly outcome?: Outcome;
  /** A rejection read against the script's lines; the second return. */
  readonly explained?: string;
  /** Whether the outcome is the brief's expectation. */
  readonly met: boolean;
  /** Why not, in one line. */
  readonly detail: string;
}

/** What meets an `accepted` expectation: the golden hash, which only an author that knows the
 * example documents can reach (the fixture author), or any acceptance, the measure for a model
 * author writing from the brief (ADR 0075). A rejection expectation is the same in both. */
export type Match = "golden" | "accepted";

/** Compiles a script file to its batch and source map, throwing on a script error. */
export type Compiler = (script: string) => Promise<Compiled>;

/** A directive version's report on a brief set. */
export interface Report {
  /** The set's hash (`DirectiveSet.hash`). */
  readonly set: string;
  /** What an acceptance had to be to count. */
  readonly match: Match;
  readonly results: readonly BriefResult[];
  readonly met: number;
  readonly total: number;
}

/** How a run evaluates. */
export interface EvaluateOptions {
  /** Off skips `tsc` (the examples are typechecked by the SDK's own suite). */
  readonly typecheck?: boolean;
  /** The birth record's envelope; the examples' own by default. A model author's records carry
   * its agent as actor (`spec/04` §1). */
  readonly envelope?: Envelope;
  /** How a script is compiled: the Node host by default; the brain passes its sandbox. */
  readonly compile?: Compiler;
  /** `golden` by default. */
  readonly match?: Match;
}

/** Runs every brief. */
export async function evaluate(
  set: DirectiveSet,
  briefs: readonly Brief[],
  author: Author,
  apply: Applier,
  options: EvaluateOptions = {},
): Promise<Report> {
  const match = options.match ?? "golden";
  const results: BriefResult[] = [];
  for (const brief of briefs) {
    results.push(await one(set, brief, author, apply, options, match));
  }
  return {
    set: set.hash,
    match,
    results,
    met: results.filter((r) => r.met).length,
    total: results.length,
  };
}

async function one(
  set: DirectiveSet,
  brief: Brief,
  author: Author,
  apply: Applier,
  options: EvaluateOptions,
  match: Match,
): Promise<BriefResult> {
  const script = await author(brief, set);
  const diagnostics = (options.typecheck ?? true) ? typecheck(script) : [];
  const base = { example: brief.example, script, diagnostics };
  if (diagnostics.length > 0) {
    const first = diagnostics[0];
    return {
      ...base,
      compiled: false,
      met: false,
      detail: `tsc: ${first?.message ?? ""} (${script}:${first?.line ?? 0})`,
    };
  }
  let compiled: Compiled;
  try {
    compiled = await (options.compile ?? runScript)(script);
  } catch (e) {
    const error = e instanceof Error ? e.message : String(e);
    return { ...base, compiled: false, error, met: false, detail: `compile: ${error}` };
  }
  const outcome = await apply(proposal(options.envelope ?? EXAMPLE_ENVELOPE, compiled.op));
  const explained =
    "rejected" in outcome ? format(explain(outcome.rejected, compiled.map)) : undefined;
  const [met, detail] = compare(brief.expect, outcome, match);
  return {
    ...base,
    compiled: true,
    outcome,
    ...(explained === undefined ? {} : { explained }),
    met,
    detail,
  };
}

function compare(expect: Expectation, outcome: Outcome, match: Match): [boolean, string] {
  if ("invalid" in outcome) {
    return [false, `invalid record: ${outcome.invalid.map((i) => i.code).join(", ")}`];
  }
  if ("accepted" in expect) {
    if ("rejected" in outcome) {
      return [
        false,
        `rejected (${outcome.rejected.code}); expected ${match === "golden" ? "the golden document" : "an accepted document"}`,
      ];
    }
    if (match === "accepted") {
      return [true, `accepted ${outcome.accepted.hash.slice(0, 8)}`];
    }
    return outcome.accepted.hash === expect.accepted.hash
      ? [true, `accepted, golden ${expect.accepted.hash.slice(0, 8)}`]
      : [
          false,
          `accepted ${outcome.accepted.hash.slice(0, 8)}, not the golden ${expect.accepted.hash.slice(0, 8)}`,
        ];
  }
  if ("accepted" in outcome) {
    return [false, "accepted; expected a rejection"];
  }
  const { code, conflict } = outcome.rejected;
  const excess = conflict?.excess_ms;
  const same =
    code === expect.rejected.code &&
    excess !== undefined &&
    excess.den === 1 &&
    excess.num === expect.rejected.excess_ms;
  return same
    ? [true, `rejected ${code}, ${expect.rejected.excess_ms} ms short, as expected`]
    : [
        false,
        `rejected ${code} (${excess?.num ?? "?"}/${excess?.den ?? "?"} ms); expected ${expect.rejected.code}, ${expect.rejected.excess_ms} ms`,
      ];
}

/** The ratchet's reading of two reports (FELSEFE, principle 1; docs/direktif-mimarisi.md §4). */
export interface Ratchet {
  /** `regressed`: a brief the champion met, the challenger misses; `improved`: no regression
   * and at least one brief newly met; `tied`: the same briefs met, which is no evidence either
   * way and leaves the decision to the blind comparison (ADR 0053 §6). */
  readonly verdict: "improved" | "tied" | "regressed";
  readonly regressions: readonly string[];
  readonly improvements: readonly string[];
}

/** Compares a challenger's report with the champion's on the same briefs, measured the same way. */
export function ratchet(champion: Report, challenger: Report): Ratchet {
  if (champion.match !== challenger.match) {
    throw new Error(
      `the champion counts ${champion.match} acceptances and the challenger ${challenger.match}; the reports do not compare`,
    );
  }
  const met = (report: Report): ReadonlySet<string> =>
    new Set(report.results.filter((r) => r.met).map((r) => r.example));
  const before = met(champion);
  const after = met(challenger);
  const regressions = [...before].filter((e) => !after.has(e)).sort();
  const improvements = [...after].filter((e) => !before.has(e)).sort();
  const verdict =
    regressions.length > 0 ? "regressed" : improvements.length > 0 ? "improved" : "tied";
  return { verdict, regressions, improvements };
}
