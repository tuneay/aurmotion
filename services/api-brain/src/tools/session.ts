// The compile loop's four returns as the brain's tool surface (ADR 0051 §5; docs/oneriler §5.1;
// ADR 0075): compile (the script in the sandbox; `tsc` first), apply (the accept pipeline in the
// engine core), lint, and telemetry with the spec diff. One session is one film being written:
// it keeps the last script, the last batch and the last accepted document, and counts attempts.
// Each return comes back typed for the brain and as text for the model, placed on script lines.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { typecheck } from "@atelier/directives/ci";
import { type Compiled, explain, format, locate } from "@atelier/sdk";
import type { Envelope } from "@atelier/sdk/node";
import type { Op, Proposal, Rejection } from "@atelier/types";
import type { Claim, MotionSpec, Submission } from "@atelier/types/agent";
import type { Core, Finding, Timeline } from "../engine/core.ts";
import { compileInSandbox } from "../engine/sandbox.ts";
import { measuredFromTimeline } from "./measure.ts";

/** What `compile` gives. */
export type CompileReturn =
  | {
      readonly kind: "compiled";
      readonly ops: number;
      readonly entries: number;
      /** For a revision: the working script's changed lines, as they now read. */
      readonly lines?: readonly string[];
    }
  | { readonly kind: "invalid"; readonly detail: string }
  | {
      readonly kind: "diagnostics";
      readonly diagnostics: ReadonlyArray<{ line: number; column: number; message: string }>;
    }
  | {
      readonly kind: "error";
      readonly message: string;
      readonly line?: number;
      readonly column?: number;
    }
  | { readonly kind: "refused"; readonly code: string; readonly message: string };

/** What `apply` gives. */
export type ApplyReturn =
  | { readonly kind: "accepted"; readonly hash: string }
  | { readonly kind: "rejected"; readonly rejection: Rejection; readonly text: string }
  | { readonly kind: "invalid"; readonly detail: string }
  | { readonly kind: "nothing"; readonly detail: string };

/** What `claims` gives. */
export type ClaimReturn =
  | { readonly kind: "held"; readonly count: number }
  | { readonly kind: "invalid"; readonly detail: string };

/** Why `claims` cannot be held, each by its index and field, or `undefined`. */
export function readClaims(core: Core, claims: readonly Claim[]): string | undefined {
  for (const [i, claim] of claims.entries()) {
    const checked = core.check({ claim });
    if ("invalid" in checked) {
      return checked.invalid
        .map((x) => `${x.code} at claims/${i}/${x.path.replace(/^claim\/?/, "")}: ${x.detail}`)
        .join("; ");
    }
    if ("gate" in checked) {
      return `claims/${i}: ${checked.gate}`;
    }
  }
  return undefined;
}

/** What `lint` gives. */
export type LintReturn =
  | {
      readonly kind: "findings";
      readonly findings: ReadonlyArray<Finding & { readonly line?: number }>;
    }
  | { readonly kind: "nothing"; readonly detail: string };

/** What `telemetry` gives until A3.2: the spec diff's timing part, from the solver. */
export type TelemetryReturn =
  | {
      readonly kind: "timing";
      /** Critiques of the plans' relations against the solved timeline. */
      readonly critiques: number;
      readonly text: string;
      /** Claims read against the solved timeline. */
      readonly claims: ReadonlyArray<{ readonly id: string; readonly result: unknown }>;
    }
  | { readonly kind: "nothing"; readonly detail: string };

/** One film being written: the script, its batch, the accepted document, the attempts. */
export class FilmSession {
  readonly core: Core;
  readonly dir: string;
  private readonly base: Envelope;
  private ops = 0;
  /** The working copy: the last script submitted, whether or not it compiled. */
  working: string | undefined;
  /** The working copy's batch and source map, when it compiled. */
  compiled: Compiled | undefined;
  /** The working copy's file URL, when it compiled. */
  file: string | undefined;
  /** The claims of the last submission. */
  claims: readonly Claim[] = [];
  /** The director's plans, one per shot; the fourth return reads them. */
  plans: readonly MotionSpec[] = [];
  /** The document the compiled batch became, when the pipeline accepted it. */
  accepted: { readonly canonical: string; readonly hash: string } | undefined;
  /** The last accepted state: its script, document and claims. An edit starts from here. */
  baseline:
    | {
        readonly script: string;
        readonly canonical: string;
        readonly hash: string;
        readonly claims: readonly Claim[];
      }
    | undefined;
  readonly attempts = { compile: 0, apply: 0, claims: 0 };

  constructor(core: Core, dir: string, envelope: Envelope) {
    this.core = core;
    this.dir = dir;
    this.base = envelope;
    mkdirSync(dir, { recursive: true });
  }

  /** The record that submits `op`: the session's envelope with a fresh `op_id`. */
  proposal(op: Op, parentSeq = 0): Proposal {
    this.ops += 1;
    const id = this.base.op_id.slice(0, 24) + String(this.ops).padStart(12, "0");
    return { ...this.base, op_id: id, parent_seq: parentSeq, ...op } as Proposal;
  }

  /** Return 1: the submission read by its type, `tsc`, then the script in the sandbox. */
  compile(submission: Submission): CompileReturn {
    this.attempts.compile += 1;
    // An unreadable submission was never submitted: the working copy stays what it was.
    const checked = this.core.check({ submission });
    if (!("ok" in checked)) {
      return {
        kind: "invalid",
        detail: "gate" in checked ? checked.gate : checked.invalid.map(issueText).join("; "),
      };
    }
    this.working = submission.script;
    this.compiled = undefined;
    this.file = undefined;
    this.accepted = undefined;
    const path = join(this.dir, `script-${this.attempts.compile}.ts`);
    writeFileSync(path, submission.script);
    const diagnostics = typecheck(path);
    if (diagnostics.length > 0) {
      return {
        kind: "diagnostics",
        diagnostics: diagnostics.map((d) => ({
          line: d.line,
          column: d.column,
          message: d.message,
        })),
      };
    }
    const file = pathToFileURL(path).href;
    const result = compileInSandbox(submission.script, file);
    if ("refused" in result) {
      return { kind: "refused", ...result.refused };
    }
    if ("error" in result) {
      const loc = result.error.loc;
      return loc === undefined
        ? { kind: "error", message: result.error.message }
        : { kind: "error", message: result.error.message, line: loc.line, column: loc.column };
    }
    this.file = file;
    this.compiled = result.compiled;
    this.claims = submission.claims;
    return {
      kind: "compiled",
      ops: countOps(result.compiled.op),
      entries: result.compiled.map.entries.length,
    };
  }

  /** An edit of the working copy (the editor's patch, ADR 0058 §8's missing piece as a brain
   * tool): each `find` occurs exactly once in the script and becomes `replace`; the claims join
   * the baseline's. Then return 1 as for a whole script. */
  revise(
    edits: ReadonlyArray<{ find: string; replace: string }>,
    claims: readonly Claim[],
  ): CompileReturn {
    const base = this.working ?? this.baseline?.script;
    if (base === undefined) {
      return { kind: "invalid", detail: "there is no script to revise yet" };
    }
    let script = base;
    for (const [i, raw] of edits.entries()) {
      const edit = addressed(script, raw);
      if (edit === undefined) {
        this.attempts.compile += 1;
        return {
          kind: "invalid",
          detail: `edit ${i + 1}: \`find\` must occur exactly once in the working script, which already has your earlier revisions of this edit; it occurs ${count(script, raw.find)} times`,
        };
      }
      const at = script.indexOf(edit.find);
      script = script.slice(0, at) + edit.replace + script.slice(at + edit.find.length);
    }
    const kept = this.baseline?.claims ?? [];
    const result = this.compile({ script, claims: [...kept, ...claims] });
    return result.kind === "compiled" ? { ...result, lines: changedLines(base, script) } : result;
  }

  /** Claims stated apart from a script (ADR 0076's second measurement): each read by its Rust
   * type before it is held; then held with the current claims, the accepted state's too, since a
   * claim does not change the document. The fourth return reads them. */
  claim(claims: readonly Claim[]): ClaimReturn {
    this.attempts.claims += 1;
    const refused = readClaims(this.core, claims);
    if (refused !== undefined) {
      return { kind: "invalid", detail: refused };
    }
    this.claims = [...this.claims, ...claims];
    if (this.baseline !== undefined) {
      this.baseline = { ...this.baseline, claims: [...this.baseline.claims, ...claims] };
    }
    return { kind: "held", count: claims.length };
  }

  /** Return 2: the last batch through the accept pipeline as a birth, in the engine core. */
  apply(): ApplyReturn {
    if (this.compiled === undefined) {
      return {
        kind: "nothing",
        detail: "the working script has not compiled; fix it and compile before applying",
      };
    }
    this.attempts.apply += 1;
    const outcome = this.core.birth(this.proposal(this.compiled.op));
    if ("accepted" in outcome) {
      this.accepted = { canonical: outcome.accepted.canonical, hash: outcome.accepted.hash };
      this.baseline = {
        script: this.working ?? "",
        canonical: outcome.accepted.canonical,
        hash: outcome.accepted.hash,
        claims: this.claims,
      };
      return { kind: "accepted", hash: outcome.accepted.hash };
    }
    if ("rejected" in outcome) {
      const map = this.compiled.map;
      const text = format(explain(outcome.rejected, map), shortName);
      return { kind: "rejected", rejection: outcome.rejected, text };
    }
    return { kind: "invalid", detail: outcome.invalid.map(issueText).join("; ") };
  }

  /** Return 3: the linter on the accepted document, each finding on the line that wrote it. */
  lint(): LintReturn {
    if (this.accepted === undefined) {
      return { kind: "nothing", detail: "the working script is not accepted yet; apply first" };
    }
    const out = this.core.lint(this.accepted.canonical);
    if ("invalid" in out) {
      return { kind: "nothing", detail: out.invalid.map(issueText).join("; ") };
    }
    const map = this.compiled?.map;
    return {
      kind: "findings",
      findings: out.findings.map((f) => {
        const line = map === undefined ? undefined : locate(map, f.path).loc?.line;
        return line === undefined ? f : { ...f, line };
      }),
    };
  }

  /** Return 4: the spec diff and the claims. Telemetry is A3.2's; until then the timing part
   * is measured from the solved timeline and the rest waits (ADR 0075). */
  telemetry(): TelemetryReturn {
    if (this.accepted === undefined) {
      return { kind: "nothing", detail: "the working script is not accepted yet; apply first" };
    }
    const timeline = this.core.timeline(this.accepted.canonical);
    if (!("timeline" in timeline)) {
      return { kind: "nothing", detail: "the accepted document does not solve" };
    }
    return readPlans(this.core, this.accepted.canonical, timeline, this.plans, this.claims);
  }
}

/** The plans and claims against the timeline's measurement of each shot. */
export function readPlans(
  core: Core,
  canonical: string,
  timeline: Extract<Timeline, { timeline: unknown }>,
  plans: readonly MotionSpec[],
  claims: readonly Claim[],
): TelemetryReturn {
  const lines: string[] = [];
  let critiques = 0;
  for (const plan of plans) {
    const measured = measuredFromTimeline(canonical, timeline, plan.shot);
    const diff = core.diff(plan, measured).critiques;
    critiques += diff.length;
    for (const c of diff) {
      lines.push(`  ${plan.shot}: ${c.suggestion.text}`);
    }
  }
  const results = claims.map((claim) => {
    const measured = measuredFromTimeline(canonical, timeline, claim.shot);
    return { id: claim.id, result: core.claim(claim, measured).result };
  });
  for (const r of results) {
    lines.push(`  claim ${r.id}: ${JSON.stringify(r.result)}`);
  }
  const text = [
    "timing measured from the solved timeline (curves and values wait for telemetry, A3.2):",
    `  ${critiques} plan relation(s) missed`,
    ...lines,
  ].join("\n");
  return { kind: "timing", critiques, text, claims: results };
}

/** The lines of `after` that differ from `before` at the same number, at most ten, numbered. */
function changedLines(before: string, after: string): string[] {
  const a = before.split("\n");
  const b = after.split("\n");
  const out: string[] = [];
  for (let i = 0; i < b.length && out.length < 10; i += 1) {
    if (a[i] !== b[i]) {
      out.push(`${i + 1}: ${(b[i] ?? "").trim()}`);
    }
  }
  return out;
}

function count(text: string, find: string): number {
  return find === "" ? 0 : text.split(find).length - 1;
}

/** The edit as it addresses `script`: its `find` occurs there exactly once. A model that writes
 * a letter as a `\uXXXX` escape inside the tool's JSON string leaves the escape in the text, and
 * the script holds the letter (ADR 0076: six misses in two repetitions); when the text as given
 * does not occur once, the escapes are read as the letters they name, in `find` and `replace`
 * alike, and that text must occur once. */
export function addressed(
  script: string,
  edit: { readonly find: string; readonly replace: string },
): { readonly find: string; readonly replace: string } | undefined {
  if (count(script, edit.find) === 1) {
    return edit;
  }
  const letters = (text: string): string =>
    text.replace(/\\u([0-9a-fA-F]{4})/g, (_, hex: string) =>
      String.fromCharCode(parseInt(hex, 16)),
    );
  const read = { find: letters(edit.find), replace: letters(edit.replace) };
  return read.find !== edit.find && count(script, read.find) === 1 ? read : undefined;
}

function countOps(op: Op): number {
  return op.type === "batch" ? op.payload.ops.length : 1;
}

function issueText(i: { code: string; path: string; detail: string }): string {
  return `${i.code} at ${i.path || "(root)"}: ${i.detail}`;
}

/** Script positions are shown as `script:<line>:<col>`: the file name says nothing to the model. */
function shortName(_file: string): string {
  return "script";
}

/** The model-facing text of each return. */
export const say = {
  compile(r: CompileReturn): string {
    switch (r.kind) {
      case "compiled":
        return r.lines === undefined || r.lines.length === 0
          ? `compiled: ${r.ops} operations, ${r.entries} source map entries`
          : [
              `compiled: ${r.ops} operations, ${r.entries} source map entries; the working script's changed lines now read:`,
              ...r.lines.map((l) => `  ${l}`),
            ].join("\n");
      case "invalid":
        return `the submission is not readable: ${r.detail}`;
      case "diagnostics":
        return [
          `tsc: ${r.diagnostics.length} error(s)`,
          ...r.diagnostics.map((d) => `  script:${d.line}:${d.column}: ${d.message}`),
        ].join("\n");
      case "error":
        return r.line === undefined
          ? `the script threw: ${r.message}`
          : `the script threw at script:${r.line}:${r.column}: ${r.message}`;
      case "refused":
        return `the sandbox refused the script (${r.code}): ${r.message}`;
    }
  },
  claim(r: ClaimReturn): string {
    return r.kind === "held"
      ? `claims held: ${r.count}; telemetry reads them against the accepted document`
      : `the claims are not readable: ${r.detail}`;
  },
  apply(r: ApplyReturn): string {
    switch (r.kind) {
      case "accepted":
        return `accepted: document ${r.hash.slice(0, 12)}`;
      case "rejected":
        return r.text;
      case "invalid":
        return `not a record: ${r.detail}`;
      case "nothing":
        return r.detail;
    }
  },
  lint(r: LintReturn): string {
    if (r.kind === "nothing") {
      return r.detail;
    }
    if (r.findings.length === 0) {
      return "lint: no findings";
    }
    return [
      `lint: ${r.findings.length} finding(s)`,
      ...r.findings.map(
        (f) =>
          `  ${f.level} ${f.rule} at ${f.path}${f.line === undefined ? "" : ` (script:${f.line})`}: ${f.detail}`,
      ),
    ].join("\n");
  },
  telemetry(r: TelemetryReturn): string {
    return r.kind === "nothing" ? r.detail : r.text;
  },
};
