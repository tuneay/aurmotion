// The motion designer (`directives/roles/motion-designer.md`): writes the film as one SDK script
// with its claims, and reads the four returns through the brain's tools until the engine accepts
// the film and the linter has no error (ADR 0051 §5). The tools are the session's; the model
// calls them, the brain runs them.

import type { DirectiveSet } from "@atelier/directives/ci";
import type { Look, ShotList, Submission } from "@atelier/types/agent";
import type { Model } from "../model/client.ts";
import { opening, system } from "../model/prompt.ts";
import { strictSchema } from "../model/schema.ts";
import { type FilmSession, say } from "../tools/session.ts";
import { type Brief, briefSection, libraryCards, lookSection, shotListSection } from "./context.ts";
import { type LoopEnd, NO_INPUT, type Tool, toolLoop } from "./loop.ts";

/** The most model turns one film may take. */
export const MAX_TURNS = 12;

/** What the engine refuses that the directive does not say; the brain tells every writer. */
export const ENGINE_FACTS =
  "The engine refuses locks from an agent (`spec/04` §4): a lock is the user's. Do not call `f.lock`; name what must not change as a claim.";

/** The compile loop's tools over `session`. */
export function filmTools(session: FilmSession): Tool[] {
  return [
    {
      name: "compile",
      description:
        "Return 1. Typechecks your script with tsc and compiles it with the SDK in the engine's sandbox; keeps it as the film's current script. Give the whole script and your claims.",
      schema: strictSchema("Submission"),
      run: (input) => say.compile(session.compile(input as Submission)),
    },
    {
      name: "apply",
      description:
        "Return 2. Runs the last compiled batch through the engine's accept pipeline as the document's birth: accepted, or the rejection placed on your script's lines.",
      schema: NO_INPUT,
      run: () => say.apply(session.apply()),
    },
    {
      name: "lint",
      description:
        "Return 3. The linter's findings on the accepted document, each on the script line that wrote it.",
      schema: NO_INPUT,
      run: () => say.lint(session.lint()),
    },
    {
      name: "telemetry",
      description:
        "Return 4. The director's plans and your claims read against the accepted document. Until telemetry exists (A3.2) only timing is measured, from the solver's timeline.",
      schema: NO_INPUT,
      run: () => say.telemetry(session.telemetry()),
    },
  ];
}

/** What is still missing before the film is done, or `undefined`. */
export function pendingFilm(session: FilmSession): string | undefined {
  if (session.accepted === undefined) {
    return "the engine has not accepted the film; compile and apply until it does";
  }
  const lint = session.lint();
  if (lint.kind === "findings" && lint.findings.some((f) => f.level === "error")) {
    return "the linter has errors on the accepted film; fix them";
  }
  return undefined;
}

/** Writes the film of `list` with `look` in `session`. */
export async function writeFilm(
  model: Model,
  set: DirectiveSet,
  session: FilmSession,
  brief: Brief,
  list: ShotList,
  look: Look,
): Promise<LoopEnd> {
  session.plans = list.shots.map((s) => s.plan);
  const context = [libraryCards(), lookSection(look)].join("\n\n");
  const task = [
    briefSection(brief),
    shotListSection(list),
    `Write this film as one script with its claims. Copy the director's words verbatim: \`narrative_contract\`, \`genre\`, every shot's \`intent\` and \`product_truth\`, the copy. Give each shot the director's id and each layer the id the plans name. Declare the look's tokens by their names and its curves with \`f.lib\`. ${ENGINE_FACTS}\nSubmit with \`compile\`, then call \`apply\`, \`lint\` and \`telemetry\`; you may call all four in one turn, they run in that order and each one reports if the one before failed. The film is done when \`apply\` accepts it and \`lint\` has no error; then stop calling tools and say so in one line.`,
  ].join("\n\n");
  return toolLoop({
    model,
    role: "motion-designer",
    purpose: "film",
    system: system(set, "motion-designer"),
    messages: [opening(context, task)],
    tools: filmTools(session),
    pending: () => pendingFilm(session),
    maxTurns: MAX_TURNS,
  });
}
