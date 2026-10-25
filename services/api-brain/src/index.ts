// The AI brain service (A4.2): the director, art director and motion designer over the directive
// set, the compile loop's tools over the engine core (WebAssembly) and the script sandbox, the
// product-swap gate and the provenance of every film (ADR 0074–0076).

export { look } from "./agents/art-director.ts";
export { fixedChoice, routes, shotList } from "./agents/director.ts";
export { filmTools, writeFilm } from "./agents/motion-designer.ts";
export { draw, OTHERS, swapGate, swapName } from "./agents/swap.ts";
export { Core } from "./engine/core.ts";
export { compileInSandbox } from "./engine/sandbox.ts";
export { anthropicMessages, EFFORT, Ledger, MODEL, Model } from "./model/client.ts";
export { strictSchema } from "./model/schema.ts";
export { FilmSession } from "./tools/session.ts";
