// The directive CI's model author (ADR 0066 §3, ADR 0075): the director writes the brief's shot
// list and the motion designer writes the script in one pass, without the engine's returns,
// because the CI measures what a directive set produces before the loop corrects it. The harness
// then runs the four returns itself: `tsc`, the sandbox, the engine core, the expectation.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import type { Applier, Author, Brief, Compiler, DirectiveSet } from "@atelier/directives/ci";
import type { Proposal } from "@atelier/types";
import type { ShotList } from "@atelier/types/agent";
import { libraryCards, shotListSection } from "./agents/context.ts";
import { fillPlans, PLAN_PRUNE } from "./agents/director.ts";
import { ENGINE_FACTS } from "./agents/motion-designer.ts";
import { ask } from "./agents/structured.ts";
import type { Core } from "./engine/core.ts";
import { compileInSandbox } from "./engine/sandbox.ts";
import type { Model } from "./model/client.ts";
import { actorOf, opening, section, system } from "./model/prompt.ts";

/** The product every CI brief is about; the briefs write it in their copy. */
const PRODUCT = "aurmotion";

/** What the author did for one brief. */
export interface Authored {
  readonly example: string;
  readonly list: ShotList;
  readonly rounds: { readonly director: number; readonly designer: number };
}

/** The model author: shot lists and scripts land in `dir`, one record per brief in `authored`.
 * `facts` adds the engine facts the brain tells writers (off for a measurement of the set as it
 * is, on to see what the facts change). */
export function modelAuthor(
  model: Model,
  core: Core,
  dir: string,
  authored: Authored[],
  facts = false,
): Author {
  return async (brief: Brief, set: DirectiveSet): Promise<string> => {
    const context = libraryCards();
    const briefText = section(
      "brief",
      `${brief.brief}\n\nThe film's language: ${brief.language}. The product: ${PRODUCT}.`,
    );
    const actor = actorOf(set, "director");
    const { value: list, rounds: director } = await ask({
      model,
      core,
      role: "director",
      purpose: `ci ${brief.example} shot-list`,
      system: system(set, "director"),
      messages: [
        opening(
          context,
          `${briefText}\n\nThis brief is already directed: it is the chosen route. Write its shot list: your Outputs 2 and 3, \`route\` \`brief\`. Each shot's \`plan\` is a motion spec of kind \`plan\` for that shot: its relations, without a \`property\` (the brain writes the plan's author and its events). Every shot after the first names its bond in \`bond_in\`.`,
        ),
      ],
      variant: "shot_list",
      root: "ShotList",
      prune: PLAN_PRUNE,
      fill: fillPlans(actor),
    });
    const { value: submission, rounds: designer } = await ask({
      model,
      core,
      role: "motion-designer",
      purpose: `ci ${brief.example} script`,
      system: system(set, "motion-designer"),
      messages: [
        opening(
          context,
          [
            briefText,
            shotListSection(list),
            `Write this film as one script with its claims, in one pass: the engine's returns are not available here. Copy the director's words verbatim. Follow the brief exactly where it gives a number, a duration, a curve or a relation; where it does not, decide as the craft handbook says.${facts ? ` ${ENGINE_FACTS}` : ""}`,
          ].join("\n\n"),
        ),
      ],
      variant: "submission",
      root: "Submission",
    });
    const path = join(dir, `${brief.example}.ts`);
    writeFileSync(path, submission.script);
    writeFileSync(
      join(dir, `${brief.example}.shot-list.json`),
      `${JSON.stringify(list, null, 2)}\n`,
    );
    writeFileSync(
      join(dir, `${brief.example}.claims.json`),
      `${JSON.stringify(submission.claims, null, 2)}\n`,
    );
    authored.push({ example: brief.example, list, rounds: { director, designer } });
    return path;
  };
}

/** The harness's compiler: the brain's sandbox, so model-written code never runs in Node. */
export const sandboxCompiler: Compiler = async (script) => {
  const result = compileInSandbox(readFileSync(script, "utf8"), pathToFileURL(script).href);
  if ("compiled" in result) {
    return result.compiled;
  }
  if ("refused" in result) {
    throw new Error(
      `the sandbox refused the script (${result.refused.code}): ${result.refused.message}`,
    );
  }
  const loc = result.error.loc;
  throw new Error(
    loc === undefined ? result.error.message : `${result.error.message} (line ${loc.line})`,
  );
};

/** The harness's applier: the engine core's accept pipeline. */
export function coreApplier(core: Core): Applier {
  return async (proposal: Proposal) => core.birth(proposal);
}
