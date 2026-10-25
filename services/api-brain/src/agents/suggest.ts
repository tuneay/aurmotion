// The director's answer to the desktop (ADR 0099): the editor (`directives/roles/editor.md`)
// reads the user's request on the document the desktop sent, at the place it points, and writes
// each reading's patch as operations on that document through the brain's tools, until the
// engine core accepts every change and the linter has no new error (ADR 0075 §6: an edit takes at
// most six model turns). The answer is the records, one per change, the most likely reading first
// and one alternative when the request is ambiguous (`urun-akisi.md` §5); the desktop makes them
// suggestion branches (ADR 0098). The model, the role's effort and the cache layers are ADR
// 0075's; nothing here changes them.

import type { DirectiveSet } from "@atelier/directives/ci";
import type { Claim } from "@atelier/types/agent";
import type { Answer, BrainReply, BrainRequest, Cost } from "@atelier/types/desktop";
import type { Core } from "../engine/core.ts";
import type { Model } from "../model/client.ts";
import { actorOf, opening, section, system } from "../model/prompt.ts";
import { strictSchema } from "../model/schema.ts";
import { type DocumentValue, PatchError, PatchSession } from "../tools/patch.ts";
import { say } from "../tools/session.ts";
import { libraryCards } from "./context.ts";
import { type LoopEnd, type Tool, toolLoop } from "./loop.ts";
import { ENGINE_FACTS } from "./motion-designer.ts";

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
    `${requestWords(request)}\nYou see the current document; the desktop applies your changes to it as suggestions the user tries beside the current state and takes whole, in part, or not at all. Call \`reading\` first. Then write each reading's patch as operations on the document as sent, with \`apply_ops\`: the smallest change that does what was asked, in one dimension; each call one change the user can take or leave. State the claim each patch establishes, with the user's reason, with \`claims\`; then call \`lint\` for each reading. ${ENGINE_FACTS.replace("Do not call `f.lock`", "Do not write a lock")} If the request asks for nothing you can write here, or it is so already, call \`decline\`. The answer is done when every reading has at least one accepted change and \`lint\` shows no new error; then stop calling tools.`,
  ].join("\n\n");
  const loop = await toolLoop({
    model,
    role: "editor",
    purpose: `suggest ${request.id}`,
    system: system(set, "editor"),
    messages: [opening(libraryCards(), task)],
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
