// One arm of the correction-loop experiment (ADR 0062 §3, ADR 0076): the same brief, shot list
// and look; the birth by the motion designer, then the same edit requests one by one, each by the
// editor in a fresh conversation that sees the arm's own source (the script, or the operations so
// far) and never the document. Per step it measures the attempts until the pipeline accepts, the
// patch's size with the real tokenizer, whether the edit did what was asked and stayed in its
// scope, the plans' timing diff, the wall clock and the cost.
//
// The second measurement (ADR 0076, the founder's fourth option) changes the harness in two ways,
// both arms alike where both have the part: claims are stated with their own tool (`claims`), so
// the authoring tools carry only the script, the revision or the operation; and `revise` reads a
// `\uXXXX` escape as its letter when the text as given does not address the script
// (`FilmSession.revise`). The criterion and the ten edits are the same.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { DirectiveSet } from "@atelier/directives/ci";
import type { Envelope } from "@atelier/sdk/node";
import type { Claim, Look, ShotList } from "@atelier/types/agent";
import {
  type Brief,
  briefSection,
  libraryCards,
  lookSection,
  shotListSection,
} from "../agents/context.ts";
import { type LoopEnd, NO_INPUT, type Tool, toolLoop } from "../agents/loop.ts";
import { ENGINE_FACTS, filmTools, MAX_TURNS, pendingFilm } from "../agents/motion-designer.ts";
import type { Core } from "../engine/core.ts";
import type { Model } from "../model/client.ts";
import { opening, section, system } from "../model/prompt.ts";
import { strictSchema } from "../model/schema.ts";
import { FilmSession, say } from "../tools/session.ts";
import { changedPaths, type Edit, outside, scopeOf, type View } from "./edits.ts";
import { RawSession } from "./raw.ts";
import { rawReference, sdkReference } from "./reference.ts";

/** The most model turns one edit may take. */
export const EDIT_TURNS = 6;

/** What one step measured. */
export interface Step {
  readonly step: string;
  readonly done: boolean;
  /** Authoring calls: scripts or operations written, whatever came of them. */
  readonly attempts: number;
  /** Submissions to the accept pipeline. */
  readonly applies: number;
  /** Calls of the claims tool: not authoring, counted apart (ADR 0076's second measurement;
   * absent from the runs before it, whose authoring tools carried the claims). */
  readonly claimCalls?: number;
  readonly turns: number;
  /** Turns cut at the output ceiling (paid, unread, asked again). */
  readonly cuts: number;
  /** The accepted authoring payload: bytes and real tokens. */
  readonly patch: { readonly bytes: number; readonly tokens: number };
  /** Every authoring payload of the step together. */
  readonly written: { readonly bytes: number; readonly tokens: number };
  readonly wallMs: number;
  readonly correct?: { readonly ok: boolean; readonly detail: string };
  readonly scope?: {
    readonly ok: boolean;
    readonly changed: readonly string[];
    readonly outside: readonly string[];
  };
  /** Plan relations the solved timeline misses after the step. */
  readonly planMissed: number;
  readonly calls: number;
  readonly usd: number;
}

/** What an arm needs. */
export interface ArmInput {
  readonly model: Model;
  readonly core: Core;
  readonly set: DirectiveSet;
  readonly brief: Brief;
  readonly list: ShotList;
  readonly look: Look;
  readonly edits: readonly Edit[];
  readonly envelope: Envelope;
  readonly dir: string;
  /** Where to start instead of a birth by the model: an accepted script (SDK arm) or the accepted
   * operations so far (raw arm), from an earlier run; edits continue from there. */
  readonly start?: { readonly script?: string; readonly ops?: readonly string[] };
}

const EDIT_SCHEMA = (() => {
  const claim = strictSchema("Claim") as { $defs?: Record<string, unknown> };
  const { $defs, ...body } = claim;
  return { claimDefs: { ...($defs ?? {}), Claim: body } };
})();

/** An authoring tool's input schema: its payload alone. The payload is the brain's transport
 * (text), not a domain type. */
function authoringSchema(payload: Record<string, unknown>): Record<string, unknown> {
  return {
    type: "object",
    properties: payload,
    required: Object.keys(payload),
    additionalProperties: false,
  };
}

/** The claims tool of an arm: the claims from the generated Claim schema, read by their Rust type
 * and held by `hold`. */
function claimsTool(hold: (claims: readonly Claim[]) => string): Tool {
  return {
    name: "claims",
    description:
      "States claims about the film: each names what must hold and why, in the film's language. They are read by their type and held; telemetry reads them against the accepted document. Claims do not change the document.",
    schema: {
      type: "object",
      properties: { claims: { type: "array", items: { $ref: "#/$defs/Claim" } } },
      required: ["claims"],
      additionalProperties: false,
      $defs: EDIT_SCHEMA.claimDefs,
    },
    run: (raw) => hold((raw as { claims: Claim[] }).claims),
  };
}

/** The SDK arm's birth tools: `compile` takes the script alone; the rest are the film's. */
function sdkBirthTools(session: FilmSession): Tool[] {
  return [
    {
      name: "compile",
      description:
        "Return 1. Typechecks your script with tsc and compiles it with the SDK in the engine's sandbox; keeps it as the film's current script. Give the whole script; state its claims with `claims`.",
      schema: authoringSchema({ script: { type: "string" } }),
      run: (raw) =>
        say.compile(
          session.compile({
            script: (raw as { script: string }).script,
            claims: [...session.claims],
          }),
        ),
    },
    claimsTool((claims) => say.claim(session.claim(claims))),
    ...filmTools(session).filter((t) => t.name !== "compile"),
  ];
}

/** The view of an accepted document. */
function view(core: Core, canonical: string): View {
  const timeline = core.timeline(canonical);
  const anchors = "timeline" in timeline ? timeline.timeline.anchors : {};
  return { doc: JSON.parse(canonical) as View["doc"], anchors };
}

async function size(
  model: Model,
  texts: readonly string[],
): Promise<{ bytes: number; tokens: number }> {
  let bytes = 0;
  let tokens = 0;
  for (const t of texts) {
    bytes += Buffer.byteLength(t, "utf8");
    tokens += t === "" ? 0 : await model.tokens(t);
  }
  return { bytes, tokens };
}

/** Runs the SDK arm. */
export async function sdkArm(input: ArmInput): Promise<Step[]> {
  const { model, core, set, brief, list, look, dir } = input;
  mkdirSync(dir, { recursive: true });
  const session = new FilmSession(core, join(dir, "scripts"), input.envelope);
  session.plans = list.shots.map((s) => s.plan);
  const steps: Step[] = [];
  const context = [libraryCards(), lookSection(look)].join("\n\n");

  if (input.start?.script !== undefined) {
    const given = session.compile({ script: input.start.script, claims: [] });
    if (given.kind !== "compiled" || session.apply().kind !== "accepted") {
      throw new Error(`the given script is not accepted: ${JSON.stringify(given)}`);
    }
  }
  // Birth: the motion designer with the four returns (unless an earlier run gave it).
  const birthTask = [
    briefSection(brief),
    shotListSection(list),
    `Write this film as one script, and state its claims with \`claims\`. Copy the director's words verbatim. Give each shot the director's id and each layer the id the plans name. ${ENGINE_FACTS}\nSubmit with \`compile\`, then call \`apply\`, \`lint\` and \`telemetry\`; you may call them in one turn, they run in that order. The film is done when \`apply\` accepts it and \`lint\` has no error; then stop calling tools.`,
  ].join("\n\n");
  if (input.start?.script === undefined)
    steps.push(
      await measure(model, core, dir, "birth", async () => {
        const end = await toolLoop({
          model,
          role: "motion-designer",
          purpose: "sdk birth",
          system: system(set, "motion-designer"),
          messages: [opening(context, birthTask)],
          tools: sdkBirthTools(session),
          pending: () => pendingFilm(session),
          maxTurns: MAX_TURNS,
        });
        return {
          end,
          authored: end.calls
            .filter((c) => c.tool === "compile")
            .map((c) => (c.input as { script: string }).script),
          accepted: session.baseline?.script ?? "",
          state: () => ({
            done: pendingFilm(session) === undefined,
            canonical: session.baseline?.canonical,
          }),
          planMissed: () => missed(session.telemetry()),
          attempts: () => session.attempts,
        };
      }),
    );
  save(dir, "birth.ts", session.baseline?.script ?? "");

  // Edits: the editor, a fresh conversation each, on the arm's own source.
  const reference = sdkReference();
  const revise: Tool = {
    name: "revise",
    description:
      "Return 1 for a patch. Applies your edits to the current script (each `find` must occur exactly once and becomes `replace`), typechecks it with tsc and compiles it in the sandbox. State the claims your patch establishes with `claims`.",
    schema: authoringSchema({
      edits: {
        type: "array",
        items: {
          type: "object",
          properties: { find: { type: "string" }, replace: { type: "string" } },
          required: ["find", "replace"],
          additionalProperties: false,
        },
      },
    }),
    run: (raw) => {
      const input = raw as { edits: Array<{ find: string; replace: string }> };
      return say.compile(session.revise(input.edits, []));
    },
  };
  for (const edit of input.edits) {
    const base = session.baseline;
    if (base === undefined) {
      break;
    }
    const before = view(core, base.canonical);
    const startAttempts = { ...session.attempts };
    const task = [
      section("current-script", base.script),
      `The user asks: «${edit.request}»\nYou see the film's script, not its document. Make the smallest change that does what was asked, with \`revise\`, and state the claim it establishes, with the user's reason, with \`claims\`; then call \`apply\`, \`lint\` and \`telemetry\` (all in one turn if you like; they run in order). ${ENGINE_FACTS} The edit is done when \`apply\` accepts it and \`lint\` has no error; then stop calling tools.`,
    ].join("\n\n");
    const tools = [
      revise,
      claimsTool((claims) => say.claim(session.claim(claims))),
      ...filmTools(session).filter((t) => t.name !== "compile"),
    ];
    steps.push(
      await measure(model, core, dir, edit.id, async () => {
        const startHash = session.baseline?.hash;
        const end = await toolLoop({
          model,
          role: "editor",
          purpose: `sdk ${edit.id}`,
          system: system(set, "editor"),
          messages: [opening([context, reference, shotListSection(list)].join("\n\n"), task)],
          tools,
          pending: () =>
            session.baseline?.hash === startHash
              ? "the engine has not accepted a change yet; revise and apply until it does"
              : pendingFilm(session),
          maxTurns: EDIT_TURNS,
        });
        const accepted = session.accepted !== undefined && session.baseline?.hash !== startHash;
        return {
          end,
          authored: end.calls
            .filter((c) => c.tool === "revise")
            .map((c) => JSON.stringify(c.input)),
          accepted: accepted ? lastAuthored(end, "revise") : "",
          state: () => ({
            done: accepted && pendingFilm(session) === undefined,
            canonical: accepted ? session.baseline?.canonical : undefined,
          }),
          planMissed: () => missed(session.telemetry()),
          attempts: () => ({
            compile: session.attempts.compile - startAttempts.compile,
            apply: session.attempts.apply - startAttempts.apply,
            claims: session.attempts.claims - startAttempts.claims,
          }),
          before,
          edit,
        };
      }),
    );
    save(dir, `${edit.id}.ts`, session.baseline?.script ?? "");
  }
  return steps;
}

/** Runs the raw-operation arm. */
export async function rawArm(input: ArmInput): Promise<Step[]> {
  const { model, core, set, brief, list, look, dir } = input;
  mkdirSync(dir, { recursive: true });
  const session = new RawSession(core, input.envelope);
  session.plans = list.shots.map((s) => s.plan);
  const steps: Step[] = [];
  const reference = rawReference();
  const context = [libraryCards(), lookSection(look), reference].join("\n\n");
  const tools: Tool[] = [
    {
      name: "apply_ops",
      description:
        "Returns 1 and 2. Submits one operation (JSON text: an object with `type` and `payload`; a `batch` for several) after the operations already accepted, through the engine's accept pipeline: accepted, or the rejection with its document paths. State the claims it establishes with `claims`.",
      schema: authoringSchema({ ops: { type: "string" } }),
      run: (raw) => say.apply(session.applyOps((raw as { ops: string }).ops, [])),
    },
    claimsTool((claims) => say.claim(session.claim(claims))),
    {
      name: "lint",
      description: "Return 3. The linter's findings on the accepted document, by document path.",
      schema: NO_INPUT,
      run: () => say.lint(session.lint()),
    },
    {
      name: "telemetry",
      description:
        "Return 4. The director's plans and your claims read against the accepted document; until telemetry exists (A3.2) only timing, from the solver's timeline.",
      schema: NO_INPUT,
      run: () => say.telemetry(session.telemetry()),
    },
  ];
  const pending = (startHash: string | undefined): string | undefined => {
    if (session.accepted === undefined || session.accepted.hash === startHash) {
      return "the engine has not accepted your operations; submit until it does";
    }
    const lint = session.lint();
    return lint.kind === "findings" && lint.findings.some((f) => f.level === "error")
      ? "the linter has errors on the accepted film; fix them"
      : undefined;
  };

  const birthTask = [
    briefSection(brief),
    shotListSection(list),
    `Write this film as one \`batch\` operation that builds the document from nothing, and state its claims with \`claims\`. Copy the director's words verbatim. Give each shot the director's id and each layer the id the plans name. The document carries the values of the library tokens it uses. ${ENGINE_FACTS.replace("Do not call `f.lock`", "Do not write a lock")}\nSubmit with \`apply_ops\`, then call \`lint\` and \`telemetry\`; you may call all three in one turn, they run in that order. The film is done when \`apply_ops\` is accepted and \`lint\` has no error; then stop calling tools.`,
  ].join("\n\n");
  for (const text of input.start?.ops ?? []) {
    if (session.applyOps(text, []).kind !== "accepted") {
      throw new Error("a given operation is not accepted");
    }
  }
  if (input.start?.ops === undefined)
    steps.push(
      await measure(model, core, dir, "birth", async () => {
        const end = await toolLoop({
          model,
          role: "motion-designer",
          purpose: "raw birth",
          system: system(set, "motion-designer"),
          messages: [opening(context, birthTask)],
          tools,
          pending: () => pending(undefined),
          maxTurns: MAX_TURNS,
        });
        return {
          end,
          authored: end.calls
            .filter((c) => c.tool === "apply_ops")
            .map((c) => (c.input as { ops: string }).ops),
          accepted: session.written[0] ?? "",
          state: () => ({
            done: pending(undefined) === undefined,
            canonical: session.accepted?.canonical,
          }),
          planMissed: () => missed(session.telemetry()),
          attempts: () => session.attempts,
        };
      }),
    );
  save(dir, "birth.json", `${JSON.stringify(session.written.slice(0, 1), null, 2)}\n`);

  for (const edit of input.edits) {
    const current = session.accepted;
    if (current === undefined) {
      break;
    }
    const before = view(core, current.canonical);
    const startAttempts = { ...session.attempts };
    const startLog = session.written.length;
    const task = [
      section("operations-so-far", session.written.map((w, i) => `#${i + 1}\n${w}`).join("\n\n")),
      `The user asks: «${edit.request}»\nYou see the operations written so far, not the document. Make the smallest change that does what was asked, as operations applied after them, with \`apply_ops\`, and state the claim it establishes, with the user's reason, with \`claims\`; then call \`lint\` and \`telemetry\` (all in one turn if you like). ${ENGINE_FACTS.replace("Do not call `f.lock`", "Do not write a lock")} The edit is done when \`apply_ops\` is accepted and \`lint\` has no error; then stop calling tools.`,
    ].join("\n\n");
    steps.push(
      await measure(model, core, dir, edit.id, async () => {
        const startHash = current.hash;
        const end = await toolLoop({
          model,
          role: "editor",
          purpose: `raw ${edit.id}`,
          system: system(set, "editor"),
          messages: [
            opening(
              [libraryCards(), lookSection(look), reference, shotListSection(list)].join("\n\n"),
              task,
            ),
          ],
          tools,
          pending: () => pending(startHash),
          maxTurns: EDIT_TURNS,
        });
        const accepted = session.written.length > startLog;
        return {
          end,
          authored: end.calls
            .filter((c) => c.tool === "apply_ops")
            .map((c) => JSON.stringify(c.input)),
          accepted: accepted ? lastAuthored(end, "apply_ops") : "",
          state: () => ({
            done: pending(startHash) === undefined,
            canonical: accepted ? session.accepted?.canonical : undefined,
          }),
          planMissed: () => missed(session.telemetry()),
          attempts: () => ({
            compile: session.attempts.compile - startAttempts.compile,
            apply: session.attempts.apply - startAttempts.apply,
            claims: session.attempts.claims - startAttempts.claims,
          }),
          before,
          edit,
        };
      }),
    );
    save(dir, `${edit.id}.json`, `${JSON.stringify(session.written.slice(startLog), null, 2)}\n`);
  }
  return steps;
}

/** The input of the last call of `tool` in the step: the accepted one, since a step ends on
 * acceptance. */
function lastAuthored(end: LoopEnd, tool: string): string {
  const calls = end.calls.filter((c) => c.tool === tool);
  const last = calls.at(-1);
  return last === undefined ? "" : JSON.stringify(last.input);
}

function missed(t: ReturnType<FilmSession["telemetry"]>): number {
  return t.kind === "timing" ? t.critiques : 0;
}

function save(dir: string, name: string, text: string): void {
  writeFileSync(join(dir, name), text);
}

/** Runs one step and measures it; the step's tool calls and their returns are kept beside it. */
async function measure(
  model: Model,
  core: Core,
  dir: string,
  step: string,
  run: () => Promise<{
    end: LoopEnd;
    authored: readonly string[];
    accepted: string;
    state: () => { done: boolean; canonical: string | undefined };
    planMissed: () => number;
    attempts: () => { compile: number; apply: number; claims: number };
    before?: View;
    edit?: Edit;
  }>,
): Promise<Step> {
  const callsBefore = model.ledger.calls.length;
  const started = performance.now();
  const r = await run();
  const wallMs = performance.now() - started;
  save(dir, `${step}.tools.json`, `${JSON.stringify(r.end.calls, null, 2)}\n`);
  const calls = model.ledger.calls.slice(callsBefore);
  const { done, canonical } = r.state();
  const attempts = r.attempts();
  let correct: Step["correct"];
  let scope: Step["scope"];
  if (r.edit !== undefined && r.before !== undefined) {
    if (canonical === undefined) {
      correct = { ok: false, detail: "no accepted patch" };
    } else {
      const after = view(core, canonical);
      correct = r.edit.check(r.before, after);
      const changed = changedPaths(r.before.doc, after.doc);
      const out = outside(changed, scopeOf(r.edit, r.before, after));
      scope = { ok: out.length === 0, changed, outside: out };
    }
  }
  return {
    step,
    done,
    attempts: attempts.compile,
    applies: attempts.apply,
    claimCalls: attempts.claims,
    turns: r.end.turns,
    cuts: r.end.cuts,
    patch: await size(model, r.accepted === "" ? [] : [r.accepted]),
    written: await size(model, r.authored),
    wallMs,
    ...(correct === undefined ? {} : { correct }),
    ...(scope === undefined ? {} : { scope }),
    planMissed: done ? r.planMissed() : -1,
    calls: calls.length,
    usd: calls.reduce((s, c) => s + c.usd, 0),
  };
}
