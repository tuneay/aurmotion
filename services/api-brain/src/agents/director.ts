// The director (`directives/roles/director.md`): three routes with typicality estimates, at least
// one `low` (ADR 0054 §1); after the user's choice (⏸), the shot list with each shot's plan; and,
// when the product-swap gate refuses shots, their rewrite. Every answer is a structured output
// read by the engine core with its gate.

import type { DirectiveSet } from "@atelier/directives/ci";
import type { Route, Routes, ShotList } from "@atelier/types/agent";
import type { Core } from "../engine/core.ts";
import type { Model } from "../model/client.ts";
import { actorOf, opening, section, system } from "../model/prompt.ts";
import { type Brief, briefSection, libraryCards } from "./context.ts";
import { ask } from "./structured.ts";
import type { SwapVerdict } from "./swap.ts";

/** What the director's plans leave to the brain: the author, no critiques, and no events until
 * telemetry can measure them (A3.2). A plan is its relations. With events, the strict grammar of a
 * shot list exceeds what the API compiles (measured, ADR 0075). */
export const PLAN_PRUNE: Readonly<Record<string, readonly string[]>> = {
  MotionSpec: ["by", "critiques", "events"],
};

/** Puts back what `PLAN_PRUNE` left out of every shot's plan. */
export function fillPlans(
  actor: string,
): (raw: Record<string, unknown>) => Record<string, unknown> {
  return (raw) => {
    const shots = Array.isArray(raw["shots"])
      ? (raw["shots"] as Array<Record<string, unknown>>)
      : [];
    return {
      ...raw,
      shots: shots.map((shot) => ({
        ...shot,
        plan: { ...(shot["plan"] as object), by: actor, critiques: [], events: [] },
      })),
    };
  };
}

/** The routes for `brief`. The brief's content hash is the brain's to write. */
export async function routes(
  model: Model,
  core: Core,
  set: DirectiveSet,
  brief: Brief,
): Promise<{ readonly routes: Routes; readonly rounds: number }> {
  const hash = core.hash(brief.text);
  const task = [
    briefSection(brief),
    "Write the three routes for this brief: your Output 1. Each route has an `id` (lower snake case), a premise, a metaphor or narrative angle, a narrative contract, your own typicality estimate and why it fits the brief. At least one route is `low`. Write the film's words in the film's language.",
  ].join("\n\n");
  const { value, rounds } = await ask({
    model,
    core,
    role: "director",
    purpose: "routes",
    system: system(set, "director"),
    messages: [opening("", task)],
    variant: "routes",
    root: "Routes",
    omit: ["brief"],
    fill: (raw) => ({ ...raw, brief: hash }),
  });
  return { routes: value, rounds };
}

/** The chosen route's shot list. `rejected` carries the product-swap gate's refusals of an earlier
 * list, which the director rewrites; the conversation is a fresh one either way. */
export async function shotList(
  model: Model,
  core: Core,
  set: DirectiveSet,
  brief: Brief,
  route: Route,
  previous?: { readonly list: ShotList; readonly rejected: readonly SwapVerdict[] },
): Promise<{ readonly list: ShotList; readonly rounds: number }> {
  const actor = actorOf(set, "director");
  const parts = [
    briefSection(brief),
    section("chosen-route", JSON.stringify(route, null, 2)),
    `The user chose route \`${route.id}\`. Write its shot list: your Outputs 2 and 3. \`route\` is \`${route.id}\`. Each shot's \`plan\` is a motion spec of kind \`plan\` for that shot: its relations. Name layers by the ids the motion designer will give them; the focus is one of them. Write relations without a \`property\`: until telemetry exists (A3.2) the engine measures timing on the solver's timeline, where a relation between element edges is exact; a property and planned events wait for telemetry, so the brain writes a plan's events as empty and its author as \`${actor}\`. Every shot after the first names its bond in \`bond_in\`; the first has none. Durations are in beats on the brief's tempo when it has one.`,
  ];
  if (previous !== undefined) {
    const lines = previous.rejected.map(
      (v) =>
        `- ${v.shot}: "${v.swapped}" is still true of ${v.other.name} (${v.other.what}): ${v.answer.because}`,
    );
    parts.push(
      section("your-earlier-list", JSON.stringify(previous.list, null, 2)),
      `The product-swap gate refused these shots (ADR 0054 §2): with another product's name in its place, the product truth was still true.\n${lines.join("\n")}\nRewrite those shots so their product truth names what only this product does here; keep the other shots as they are.`,
    );
  }
  const { value, rounds } = await ask({
    model,
    core,
    role: "director",
    purpose: previous === undefined ? "shot-list" : "shot-list-rewrite",
    system: system(set, "director"),
    messages: [opening(libraryCards(), parts.join("\n\n"))],
    variant: "shot_list",
    root: "ShotList",
    prune: PLAN_PRUNE,
    fill: fillPlans(actor),
  });
  return { list: value, rounds };
}

/** The route a fixed choice takes where the user would choose (⏸): the first in the director's
 * order. The experiment and the directive CI pass this way; the product asks the user. */
export function fixedChoice(set: Routes): Route {
  const first = set.routes[0];
  if (first === undefined) {
    throw new Error("a route set the gate passed has three routes");
  }
  return first;
}
