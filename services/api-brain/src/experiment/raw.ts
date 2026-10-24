// The raw-operation arm of the correction-loop experiment (ADR 0062 §3, ADR 0076): the writer
// submits operations as JSON text, the birth first and each edit after it, and the engine core
// replays the accepted log with the new record last. There is no script, so a rejection comes back
// on document paths, not lines; that is the arm's nature, not a handicap the harness adds.

import { explain, format } from "@atelier/sdk";
import type { Envelope } from "@atelier/sdk/node";
import type { Op, Proposal } from "@atelier/types";
import type { Claim, MotionSpec } from "@atelier/types/agent";
import type { Core } from "../engine/core.ts";
import {
  type ApplyReturn,
  type ClaimReturn,
  type LintReturn,
  readClaims,
  readPlans,
  type TelemetryReturn,
} from "../tools/session.ts";

/** One raw writer's log: the accepted proposals, the last document, the attempts. */
export class RawSession {
  readonly core: Core;
  private readonly base: Envelope;
  private ops = 0;
  /** The accepted proposals, in order. */
  readonly log: Proposal[] = [];
  /** The operations as the writer wrote them, accepted ones only, in order. */
  readonly written: string[] = [];
  claims: Claim[] = [];
  plans: readonly MotionSpec[] = [];
  accepted: { readonly canonical: string; readonly hash: string } | undefined;
  readonly attempts = { compile: 0, apply: 0, claims: 0 };

  constructor(core: Core, envelope: Envelope) {
    this.core = core;
    this.base = envelope;
  }

  /** Submits `text` (one operation's JSON) after the log. */
  applyOps(text: string, claims: readonly Claim[]): ApplyReturn {
    this.attempts.compile += 1;
    // The claims are held as in the SDK arm: read with their Rust type before anything is applied.
    const refused = readClaims(this.core, claims);
    if (refused !== undefined) {
      return { kind: "invalid", detail: refused };
    }
    let op: Op;
    try {
      op = JSON.parse(text) as Op;
    } catch (e) {
      return { kind: "invalid", detail: `not JSON: ${e instanceof Error ? e.message : String(e)}` };
    }
    if (typeof op !== "object" || op === null || Array.isArray(op)) {
      return {
        kind: "invalid",
        detail: "an operation is one JSON object with `type` and `payload`",
      };
    }
    this.attempts.apply += 1;
    this.ops += 1;
    const id = this.base.op_id.slice(0, 24) + String(this.ops).padStart(12, "0");
    const proposal = {
      ...this.base,
      op_id: id,
      parent_seq: this.log.length,
      ...op,
    } as Proposal;
    const outcome = this.core.log([...this.log, proposal]);
    if ("accepted" in outcome) {
      this.log.push(proposal);
      this.written.push(text);
      this.claims = [...this.claims, ...claims];
      this.accepted = { canonical: outcome.accepted.canonical, hash: outcome.accepted.hash };
      return { kind: "accepted", hash: outcome.accepted.hash };
    }
    if ("rejected" in outcome) {
      return {
        kind: "rejected",
        rejection: outcome.rejected,
        text: format(explain(outcome.rejected, { entries: [] })),
      };
    }
    return {
      kind: "invalid",
      detail: outcome.invalid
        .map((i) => `${i.code} at ${i.path || "(root)"}: ${i.detail}`)
        .join("; "),
    };
  }

  /** Claims stated apart from the operations (ADR 0076's second measurement), held as the SDK
   * arm holds them. */
  claim(claims: readonly Claim[]): ClaimReturn {
    this.attempts.claims += 1;
    const refused = readClaims(this.core, claims);
    if (refused !== undefined) {
      return { kind: "invalid", detail: refused };
    }
    this.claims = [...this.claims, ...claims];
    return { kind: "held", count: claims.length };
  }

  lint(): LintReturn {
    if (this.accepted === undefined) {
      return { kind: "nothing", detail: "nothing accepted yet" };
    }
    const out = this.core.lint(this.accepted.canonical);
    return "invalid" in out
      ? { kind: "nothing", detail: "the document does not parse" }
      : { kind: "findings", findings: out.findings };
  }

  telemetry(): TelemetryReturn {
    if (this.accepted === undefined) {
      return { kind: "nothing", detail: "nothing accepted yet" };
    }
    const timeline = this.core.timeline(this.accepted.canonical);
    if (!("timeline" in timeline)) {
      return { kind: "nothing", detail: "the accepted document does not solve" };
    }
    return readPlans(this.core, this.accepted.canonical, timeline, this.plans, this.claims);
  }
}
