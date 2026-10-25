// The director's answer to the desktop (ADR 0099): the editor (`directives/roles/editor.md`)
// reads the user's request on the document the desktop sent, at the place it points, and writes
// each reading's patch as operations on that document, in the document's own vocabulary, until
// the SDK has post-birth edit scripts (the directive's Output 1; ADR 0058 §8). It reads the
// operations and paths of `spec/04` §2–§3 verbatim, as A4.2's raw arm did (ADR 0076). The
// document enters the engine core as its birth (one batch that builds it from the empty state,
// by the user); each reading is its own list of records after it, each record one change the
// user can take or leave (ADR 0098); the core replays the log with the new record last, the same
// accept pipeline as the desktop's (which checks again). The answer is done when every reading
// has an accepted change and the linter has no new error; an edit takes at most six model turns
// (ADR 0075 §6). The model, the role's effort and the cache layers are ADR 0075's; nothing here
// changes them.

import type { DirectiveSet } from "@atelier/directives/ci";
import { explain, format } from "@atelier/sdk";
import type { Op, Proposal } from "@atelier/types";
import type { Claim } from "@atelier/types/agent";
import type { Answer, BrainReply, BrainRequest, Cost } from "@atelier/types/desktop";
import { libraryCards } from "./agents/context.ts";
import { type LoopEnd, type Tool, toolLoop } from "./agents/loop.ts";
import { ENGINE_FACTS } from "./agents/motion-designer.ts";
import type { Core, Finding } from "./engine/core.ts";
import { rawReference } from "./experiment/reference.ts";
import type { Model } from "./model/client.ts";
import { actorOf, opening, section, system } from "./model/prompt.ts";
import { strictSchema } from "./model/schema.ts";
import {
  type ApplyReturn,
  type ClaimReturn,
  type LintReturn,
  readClaims,
  say,
} from "./tools/session.ts";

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

/** The most model turns an edit may take (ADR 0075 §6). */
export const EDIT_TURNS = 6;

/** The feels' words for the editor, until the feel lexicon exists (A9). */
const FEELS = {
  premium: "more premium",
  energetic: "more energetic",
  calm: "calmer",
} as const;

const STEPS = ["", "a little", "clearly", "much"] as const;

/** The request in words, as the editor reads it. */
export function requestWords(request: BrainRequest): string {
  const { ask, place } = request;
  const where = [
    `frame ${place.frame} (${place.ms} ms)`,
    place.layer === undefined ? "no layer selected" : `layer \`${place.layer}\` selected`,
    place.scene === "film" ? "no scene" : `in scene \`${place.scene}\``,
  ].join(", ");
  if (ask.kind === "say") {
    return `The user points at ${where} and asks: «${ask.words}»`;
  }
  const feels = ask.feels.map((f) => `${FEELS[f.feel]} (${STEPS[f.steps] ?? "much"})`).join(", ");
  const scope = ask.scope === "film" ? "the whole film" : `scene \`${ask.scope}\``;
  return `The user moves the feel sliders for ${scope}: ${feels}. The feel lexicon does not exist yet (A9): read the feel as two concrete readings, the most likely and one alternative. (Playhead at ${where}.)`;
}

/** The editor's tools over `session`. */
export function suggestTools(session: PatchSession, declined: { words?: string }): Tool[] {
  const claimSchema = strictSchema("Claim") as { $defs?: Record<string, unknown> };
  const { $defs, ...claim } = claimSchema;
  return [
    {
      name: "reading",
      description:
        "How you read the request, in the film's language: the most likely reading and, only when the request is ambiguous, one alternative. Call it first.",
      schema: {
        type: "object",
        properties: {
          most_likely: { type: "string" },
          alternative: { anyOf: [{ type: "string" }, { type: "null" }] },
        },
        required: ["most_likely", "alternative"],
        additionalProperties: false,
      },
      run: (raw) => {
        const r = raw as { most_likely: string; alternative: string | null };
        return session.read(r.most_likely, r.alternative ?? undefined);
      },
    },
    {
      name: "apply_ops",
      description:
        "Returns 1 and 2. Submits one operation (JSON text: an object with `type` and `payload`; a `batch` only for what must go together) as the next change of a reading, after that reading's changes so far, through the engine's accept pipeline on the document as sent: accepted, or the rejection with its document paths. Each call is one change the user can take or leave: write independent changes as separate calls. `label` says what the change does, in the film's language, in a few words.",
      schema: {
        type: "object",
        properties: {
          reading: { type: "integer", enum: [1, 2] },
          label: { type: "string" },
          ops: { type: "string" },
        },
        required: ["reading", "label", "ops"],
        additionalProperties: false,
      },
      run: (raw) => {
        const r = raw as { reading: number; label: string; ops: string };
        return say.apply(session.apply(r.reading, r.label, r.ops));
      },
    },
    {
      name: "claims",
      description:
        "States the claims your patch establishes, each with the user's reason as its `because`, in the film's language. They are read by their type and held. Claims do not change the document.",
      schema: {
        type: "object",
        properties: { claims: { type: "array", items: { $ref: "#/$defs/Claim" } } },
        required: ["claims"],
        additionalProperties: false,
        $defs: { ...($defs ?? {}), Claim: claim },
      },
      run: (raw) => say.claim(session.claim((raw as { claims: Claim[] }).claims)),
    },
    {
      name: "lint",
      description:
        "Return 3. The linter's findings on a reading's document after its changes. Findings the document already had when it was sent are not yours.",
      schema: {
        type: "object",
        properties: { reading: { type: "integer", enum: [1, 2] } },
        required: ["reading"],
        additionalProperties: false,
      },
      run: (raw) => say.lint(session.lint((raw as { reading: number }).reading)),
    },
    {
      name: "decline",
      description:
        "Answers without a change: the request asks for nothing you can write on this document, or what it asks is so already. Say why in one sentence, in the film's language.",
      schema: {
        type: "object",
        properties: { why: { type: "string" } },
        required: ["why"],
        additionalProperties: false,
      },
      run: (raw) => {
        declined.words = (raw as { why: string }).why;
        return "declined: stop calling tools";
      },
    },
  ];
}

/** The ledger's calls since `from`, as the desktop counts a request's cost. */
function costOf(model: Model, from: number, ms: number): Cost {
  const calls = model.ledger.calls.slice(from);
  return {
    calls: calls.length,
    input_tokens: calls.reduce((s, c) => s + c.input, 0),
    output_tokens: calls.reduce((s, c) => s + c.output, 0),
    cache_read_tokens: calls.reduce((s, c) => s + c.cacheRead, 0),
    cache_write_tokens: calls.reduce((s, c) => s + c.cacheWrite5m + c.cacheWrite1h, 0),
    usd: calls.reduce((s, c) => s + c.usd, 0),
    ms,
  };
}

/** What a suggestion run gives: the reply for the desktop and the loop, for the record. */
export interface Suggested {
  readonly reply: BrainReply;
  readonly loop: LoopEnd | undefined;
  readonly claims: readonly Claim[];
}

/** Answers `request`: the editor's readings and their records on the document it carries. */
export async function suggest(options: {
  readonly model: Model;
  readonly core: Core;
  readonly set: DirectiveSet;
  readonly request: BrainRequest;
}): Promise<Suggested> {
  const { model, core, set, request } = options;
  const started = performance.now();
  const from = model.ledger.calls.length;
  const actor = actorOf(set, "editor");
  const reply = (answer: Answer): BrainReply => ({
    id: request.id,
    answer,
    cost: costOf(model, from, performance.now() - started),
  });
  let session: PatchSession;
  try {
    session = new PatchSession(
      core,
      request.document as unknown as DocumentValue,
      request.state,
      actor,
    );
  } catch (e) {
    if (e instanceof PatchError) {
      return {
        reply: reply({
          kind: "failed",
          words: "Beyin belgeyi aynı duruma kuramadı; istek yapılmadı.",
          detail: e.message,
        }),
        loop: undefined,
        claims: [],
      };
    }
    throw e;
  }
  const declined: { words?: string } = {};
  const task = [
    section("current-document", JSON.stringify(request.document, null, 2)),
    `${requestWords(request)}\nYou see the current document; the desktop applies your changes to it as suggestions the user tries beside the current state and takes whole, in part, or not at all. Call \`reading\` first. Then write each reading's patch as operations on the document as sent, with \`apply_ops\`, in the grammar of the format reference (\`spec/04\` §2–§3: the operation types and the writable paths): the smallest change that does what was asked, in one dimension; each call one change the user can take or leave. State the claim each patch establishes, with the user's reason, with \`claims\`; then call \`lint\` for each reading. ${ENGINE_FACTS.replace("Do not call `f.lock`", "Do not write a lock")} If the request asks for nothing you can write here, or it is so already, call \`decline\`. The answer is done when every reading has at least one accepted change and \`lint\` shows no new error; then stop calling tools.`,
  ].join("\n\n");
  const loop = await toolLoop({
    model,
    role: "editor",
    purpose: `suggest ${request.id}`,
    system: system(set, "editor"),
    messages: [opening([libraryCards(), rawReference()].join("\n\n"), task)],
    tools: suggestTools(session, declined),
    pending: () => (declined.words === undefined ? session.pending() : undefined),
    maxTurns: EDIT_TURNS,
  });
  if (declined.words !== undefined) {
    return {
      reply: reply({ kind: "declined", words: declined.words }),
      loop,
      claims: session.claims,
    };
  }
  const proposals = session.readings
    .filter((r) => r.changes.length > 0)
    .map((r) => ({
      reading: r.text,
      actor,
      changes: r.changes.map((c) => ({
        label: c.label,
        op: JSON.parse(c.text) as { [k: string]: unknown },
      })),
    }));
  if (proposals.length === 0) {
    return {
      reply: reply({
        kind: "failed",
        words: `Yönetmen ${EDIT_TURNS} turda kabul edilen bir değişiklik yazamadı; belge değişmedi.`,
        detail: session.pending() ?? "no reading",
      }),
      loop,
      claims: session.claims,
    };
  }
  return { reply: reply({ kind: "proposed", proposals }), loop, claims: session.claims };
}
