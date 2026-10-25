// A brief to a valid intent document and its animatic (A4.2's definition of done): the director's
// routes (⏸ the user's choice; a fixed choice here), the shot list held by the product-swap gate,
// the art director's look, the motion designer's script through the four returns. Every artefact
// and the provenance record (docs/veri-mimarisi.md §5.1) land in the run's folder.

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import type { DirectiveSet } from "@atelier/directives/ci";
import type { Envelope } from "@atelier/sdk/node";
import type { Look, Route, Routes, ShotList } from "@atelier/types/agent";
import { look as writeLook } from "./agents/art-director.ts";
import type { Brief } from "./agents/context.ts";
import {
  fixedChoice,
  routes as writeRoutes,
  shotList as writeShotList,
} from "./agents/director.ts";
import { writeFilm } from "./agents/motion-designer.ts";
import { type SwapVerdict, swapGate } from "./agents/swap.ts";
import { animatic } from "./animatic.ts";
import type { Core } from "./engine/core.ts";
import { type Principal, actorOf as userActor } from "./identity/session.ts";
import { EFFORT, MODEL, type Model } from "./model/client.ts";
import { actorOf } from "./model/prompt.ts";
import { FilmSession } from "./tools/session.ts";

/** How many times the director may rewrite refused shots before the run stops. */
export const SWAP_REWRITES = 2;

/** The record of one film's making. */
export interface Provenance {
  /** Who asked for the film (ADR 0079): the user and the organization it is made for. */
  readonly requestedBy:
    | { readonly kind: "user"; readonly id: string; readonly organization: string | undefined }
    | undefined;
  readonly brief: Brief & { readonly hash: string };
  readonly directives: {
    readonly set: string;
    readonly files: readonly string[];
    readonly actors: Readonly<Record<string, string>>;
  };
  readonly model: string;
  readonly effort: Readonly<Record<string, string>>;
  readonly routes: Routes;
  readonly chosen: string;
  readonly shotLists: readonly ShotList[];
  readonly swap: readonly (readonly SwapVerdict[])[];
  readonly look: Look | undefined;
  readonly script: string | undefined;
  readonly batch: string | undefined;
  readonly document: string | undefined;
  readonly claims: unknown;
  readonly returns: unknown;
  readonly attempts: { readonly compile: number; readonly apply: number };
  readonly done: boolean;
  readonly calls: unknown;
  readonly totals: unknown;
}

/** The envelope of a film's records: ids from the brief's hash, the motion designer as actor. */
export function envelopeFor(hash: string, actor: string): Envelope {
  const uuid = (tag: string): string =>
    `${hash.slice(0, 8)}-${hash.slice(8, 12)}-7${hash.slice(13, 16)}-8${hash.slice(17, 20)}-${tag}`;
  return {
    op_id: uuid("000000000000"),
    document_id: uuid(hash.slice(20, 32)),
    branch_id: uuid(hash.slice(32, 44)),
    parent_seq: 0,
    actor: { kind: "agent", id: actor },
    hlc: { ms: 1_761_264_000_000, counter: 0 },
    schema_ver: 1,
  };
}

/** Makes the film of `brief` in `dir`. */
export async function makeFilm(options: {
  readonly model: Model;
  readonly core: Core;
  readonly set: DirectiveSet;
  readonly brief: Brief;
  readonly brandKit: string;
  readonly dir: string;
  readonly route?: (routes: Routes) => Route;
  /** The person behind the request, when the API asks; the scripts ask as nobody. */
  readonly requestedBy?: Principal;
}): Promise<Provenance> {
  const { model, core, set, brief, dir } = options;
  const save = (name: string, value: unknown): void =>
    writeFileSync(
      join(dir, name),
      typeof value === "string" ? value : `${JSON.stringify(value, null, 2)}\n`,
    );
  const hash = core.hash(brief.text);
  const { routes } = await writeRoutes(model, core, set, brief);
  save("routes.json", routes);
  const route = (options.route ?? fixedChoice)(routes);

  const lists: ShotList[] = [];
  const swaps: SwapVerdict[][] = [];
  let { list } = await writeShotList(model, core, set, brief, route);
  for (let rewrite = 0; ; rewrite += 1) {
    lists.push(list);
    const gate = await swapGate(model, core, list, brief.product);
    swaps.push([...gate.verdicts]);
    if (gate.refused.length === 0) {
      break;
    }
    if (rewrite === SWAP_REWRITES) {
      save("shot-lists.json", lists);
      save("swap.json", swaps);
      throw new Error(
        `the product-swap gate still refuses ${gate.refused.map((v) => v.shot).join(", ")} after ${SWAP_REWRITES} rewrites`,
      );
    }
    ({ list } = await writeShotList(model, core, set, brief, route, {
      list,
      rejected: gate.refused,
    }));
  }
  save("shot-lists.json", lists);
  save("swap.json", swaps);

  const { look } = await writeLook(model, core, set, brief, list, options.brandKit);
  save("look.json", look);

  const actor = actorOf(set, "motion-designer");
  const session = new FilmSession(core, join(dir, "scripts"), envelopeFor(hash, actor));
  const end = await writeFilm(model, set, session, brief, list, look);
  save("conversation.json", end.calls);

  let returns: unknown;
  if (session.accepted !== undefined && session.compiled !== undefined) {
    save("script.ts", session.working ?? "");
    save("batch.json", session.compiled.op);
    save("document.json", session.accepted.canonical);
    const timeline = core.timeline(session.accepted.canonical);
    if ("timeline" in timeline) {
      save("timeline.json", timeline);
      save("animatic.svg", animatic(session.accepted.canonical, timeline));
    }
    returns = { lint: session.lint(), telemetry: session.telemetry() };
  }

  const by = options.requestedBy;
  const provenance: Provenance = {
    requestedBy:
      by === undefined ? undefined : { ...userActor(by), organization: by.organization?.id },
    brief: { ...brief, hash },
    directives: {
      set: set.hash,
      files: set.files.map((f) => `${f.header.id}@${f.header.version}`),
      actors: {
        director: actorOf(set, "director"),
        art_director: actorOf(set, "art-director"),
        motion_designer: actor,
      },
    },
    model: MODEL,
    effort: EFFORT,
    routes,
    chosen: route.id,
    shotLists: lists,
    swap: swaps,
    look,
    script: session.accepted === undefined ? undefined : session.working,
    batch: session.compiled === undefined ? undefined : core.hash(session.compiled.op),
    document: session.accepted?.hash,
    claims: session.claims,
    returns,
    attempts: session.attempts,
    done: end.done,
    calls: model.ledger.calls,
    totals: model.ledger.total(),
  };
  save("provenance.json", provenance);
  return provenance;
}
