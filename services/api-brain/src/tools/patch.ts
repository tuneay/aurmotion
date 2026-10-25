// A patch session on a document the desktop sent (ADR 0099): the editor writes its patch as
// operations on the current document, in the document's own vocabulary, until the SDK has
// post-birth edit scripts (`directives/roles/editor.md`, Output 1; ADR 0058 §8). The document
// enters the engine core as its birth (one batch that builds it from the empty state, by the
// user: it is the user's document); each reading of the request is its own list of records after
// it, each record one change the user can take or leave (ADR 0098). The core replays the log with
// the new record last: the same accept pipeline as the desktop's, so what the editor gets
// accepted here the desktop accepts too (it checks again).

import { explain, format } from "@atelier/sdk";
import type { Op, Proposal } from "@atelier/types";
import type { Claim } from "@atelier/types/agent";
import type { Core, Finding } from "../engine/core.ts";
import { type ApplyReturn, type ClaimReturn, type LintReturn, readClaims } from "./session.ts";

/** A canonical document as the desktop sends it (`spec/02`). */
export interface DocumentValue {
  readonly schema: number;
  readonly nodes: Readonly<Record<string, unknown>>;
  readonly constraints: Readonly<Record<string, unknown>>;
  readonly tokens: Readonly<Record<string, unknown>>;
  readonly assets: Readonly<Record<string, unknown>>;
  readonly locks: Readonly<Record<string, unknown>>;
}

/** The batch that builds `doc` from the empty state: every node, then every entry of the root's
 * maps. The pipeline checks the whole record once at its end, so the order inside the batch is
 * only the document's own (`spec/04` §2). */
export function birthOf(doc: DocumentValue): Op {
  const ops: unknown[] = [];
  for (const [id, node] of Object.entries(doc.nodes)) {
    ops.push({ type: "insert_node", payload: { id, node } });
  }
  for (const root of ["tokens", "assets", "constraints", "locks"] as const) {
    for (const [id, value] of Object.entries(doc[root])) {
      ops.push({ type: "set", payload: { path: `${root}/${id}`, value } });
    }
  }
  return { type: "batch", payload: { ops } } as unknown as Op;
}

/** One reading's changes: the operations as written and their labels, accepted in order. */
export interface Reading {
  /** How the editor read the request, in the film's language. */
  text: string;
  readonly changes: Array<{ readonly label: string; readonly op: Op; readonly text: string }>;
  /** The document after the last accepted change. */
  accepted: { readonly canonical: string; readonly hash: string } | undefined;
}

/** Why a session could not start on the document sent. */
export class PatchError extends Error {}

/** The editor's session on one document. */
export class PatchSession {
  readonly core: Core;
  /** The agent the records are by, `role@version`. */
  readonly actor: string;
  private readonly birth: Proposal;
  private readonly ids: { readonly document: string; readonly branch: string };
  /** The document as sent, canonical, and its hash. */
  readonly base: { readonly canonical: string; readonly hash: string };
  /** The linter's errors on the document as sent: the editor does not answer for them. */
  readonly baseErrors: ReadonlySet<string>;
  /** The most likely reading, then an alternative when the request is ambiguous. */
  readonly readings: Reading[] = [];
  claims: Claim[] = [];
  private ops = 0;
  private readonly schema: number;
  readonly attempts = { apply: 0, claims: 0 };

  /** A session on `doc`, whose state hash the desktop says is `state`.
   * @throws PatchError when the document does not rebuild to that state in the core. */
  constructor(core: Core, doc: DocumentValue, state: string, actor: string) {
    this.core = core;
    this.actor = actor;
    const uuid = (tag: string): string =>
      `${state.slice(0, 8)}-${state.slice(8, 12)}-7${state.slice(13, 16)}-8${state.slice(17, 20)}-${tag}`;
    this.ids = { document: uuid(state.slice(20, 32)), branch: uuid(state.slice(32, 44)) };
    this.birth = this.proposal(birthOf(doc), 0, { kind: "user", id: "local" }, doc.schema);
    const outcome = core.log([this.birth]);
    if (!("accepted" in outcome)) {
      throw new PatchError(`the document does not rebuild in the core: ${JSON.stringify(outcome)}`);
    }
    if (outcome.accepted.hash !== state) {
      throw new PatchError(
        `the document rebuilds to ${outcome.accepted.hash}, not the state sent (${state})`,
      );
    }
    this.base = { canonical: outcome.accepted.canonical, hash: outcome.accepted.hash };
    const lint = core.lint(this.base.canonical);
    this.baseErrors = new Set(
      "findings" in lint
        ? lint.findings.filter((f) => f.level === "error").map((f) => `${f.rule} ${f.path}`)
        : [],
    );
    this.schema = doc.schema;
  }

  private proposal(
    op: Op,
    parent: number,
    actor: { readonly kind: "user" | "agent"; readonly id: string },
    schema: number,
  ): Proposal {
    this.ops += 1;
    return {
      op_id: `${this.ids.document.slice(0, 24)}${String(this.ops).padStart(12, "0")}`,
      document_id: this.ids.document,
      branch_id: this.ids.branch,
      parent_seq: parent,
      actor,
      hlc: { ms: 1_761_264_000_000, counter: 0 },
      schema_ver: schema,
      ...op,
    } as unknown as Proposal;
  }

  /** Sets how the request reads: the most likely reading and, when it is ambiguous, one
   * alternative. A reading's changes stay when its words are said again. */
  read(mostLikely: string, alternative: string | undefined): string {
    const texts = alternative === undefined ? [mostLikely] : [mostLikely, alternative];
    texts.forEach((text, i) => {
      const r = this.readings[i];
      if (r === undefined) {
        this.readings.push({ text, changes: [], accepted: undefined });
      } else {
        r.text = text;
      }
    });
    return texts.length === 1
      ? "one reading: write its changes as reading 1"
      : "two readings: write the most likely as reading 1 and the alternative as reading 2, each from the document as sent";
  }

  /** Submits `text` (one operation's JSON; a batch for what must go together) as the next
   * change of reading `n` (1 or 2), after that reading's changes so far. */
  apply(n: number, label: string, text: string): ApplyReturn {
    this.attempts.apply += 1;
    const reading = this.readings[n - 1];
    if (reading === undefined) {
      return { kind: "nothing", detail: `there is no reading ${n}; call \`reading\` first` };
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
    const log = [this.birth];
    for (const c of reading.changes) {
      log.push(this.proposal(c.op, log.length, { kind: "agent", id: this.actor }, this.schema));
    }
    log.push(this.proposal(op, log.length, { kind: "agent", id: this.actor }, this.schema));
    const outcome = this.core.log(log);
    if ("accepted" in outcome) {
      reading.changes.push({ label, op, text });
      reading.accepted = { canonical: outcome.accepted.canonical, hash: outcome.accepted.hash };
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

  /** Claims the patch establishes, read with their Rust type and held. */
  claim(claims: readonly Claim[]): ClaimReturn {
    this.attempts.claims += 1;
    const refused = readClaims(this.core, claims);
    if (refused !== undefined) {
      return { kind: "invalid", detail: refused };
    }
    this.claims = [...this.claims, ...claims];
    return { kind: "held", count: claims.length };
  }

  /** The linter's findings on reading `n`'s document; the ones the document sent already had
   * are marked, the editor answers only for new ones. */
  lint(n: number): LintReturn {
    const reading = this.readings[n - 1];
    if (reading?.accepted === undefined) {
      return { kind: "nothing", detail: `reading ${n} has no accepted change yet` };
    }
    const out = this.core.lint(reading.accepted.canonical);
    return "invalid" in out
      ? { kind: "nothing", detail: "the document does not parse" }
      : { kind: "findings", findings: out.findings };
  }

  /** The linter's errors a reading added to the document sent. */
  newErrors(n: number): Finding[] {
    const lint = this.lint(n);
    return lint.kind === "findings"
      ? lint.findings.filter(
          (f) => f.level === "error" && !this.baseErrors.has(`${f.rule} ${f.path}`),
        )
      : [];
  }

  /** What is still missing before the answer is done, or `undefined`. */
  pending(): string | undefined {
    if (this.readings.length === 0) {
      return "say how you read the request with `reading`";
    }
    for (const [i, r] of this.readings.entries()) {
      if (r.changes.length === 0) {
        return `reading ${i + 1} has no accepted change; write it with \`apply_ops\``;
      }
      if (this.newErrors(i + 1).length > 0) {
        return `reading ${i + 1} adds linter errors; fix them`;
      }
    }
    return undefined;
  }
}
