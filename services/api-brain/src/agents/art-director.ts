// The art director (`directives/roles/art-director.md`, Outputs 1–2): the tokens every script
// declares, the library curves the brand moves on, the assets with their licence, and the motion
// identity as ranges and behaviours. Style frames and the reduced-motion set wait for rendering
// on the brain's side (A3.3); the look is held by the engine core's gate.

import type { DirectiveSet } from "@atelier/directives/ci";
import type { Look, ShotList } from "@atelier/types/agent";
import type { Core } from "../engine/core.ts";
import type { Model } from "../model/client.ts";
import { opening, section, system } from "../model/prompt.ts";
import { type Brief, briefSection, libraryCards, shotListSection } from "./context.ts";
import { ask } from "./structured.ts";

/** The look of `brief`'s film for the chosen route's shot list. `brandKit` lists the assets the
 * brand provides, with their licences; the look may only use those. */
export async function look(
  model: Model,
  core: Core,
  set: DirectiveSet,
  brief: Brief,
  list: ShotList,
  brandKit: string,
): Promise<{ readonly look: Look; readonly rounds: number }> {
  const task = [
    briefSection(brief),
    shotListSection(list),
    section("brand-kit", brandKit),
    "Write the look of this film: your Outputs 1 and 2. `tokens` are colours, palettes and type styles by the document's names, each with source `document` and the reason it is this brand's; never a curve. `curves` names the library curves this brand moves on, from the motion library above. `assets` lists, by id, every asset a token uses, from the brand kit only, with its licence in the note. `identity` is ranges and behaviour rules derived from the brand, not single values. Write reasons and notes in the film's language.",
  ].join("\n\n");
  const { value, rounds } = await ask({
    model,
    core,
    role: "art-director",
    purpose: "look",
    system: system(set, "art-director"),
    messages: [opening(libraryCards(), task)],
    variant: "look",
    root: "Look",
    // The look's gate refuses curves among its tokens; with them the strict grammar exceeds what
    // the API compiles (measured, ADR 0075).
    kinds: { Token: ["color", "palette", "type"] },
  });
  return { look: value, rounds };
}
