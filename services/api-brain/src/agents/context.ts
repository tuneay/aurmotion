// What every agent of a film reads beside its directives: the brief (layer 7's subject), the
// library cards (layer 4: the motion library and the primitive contracts the SDK's constructors
// stand for) and the project lock (layer 5: the look, once the art director has written it).
// Layer 6 (the chosen references) joins when the reference intake does (A4.3).

import { readFileSync } from "node:fs";
import type { Look, ShotList } from "@atelier/types/agent";
import { section } from "../model/prompt.ts";

/** A brief as the brain receives it. */
export interface Brief {
  /** The brief as written, in the film's language. */
  readonly text: string;
  /** The film's language (`film.language`). */
  readonly language: string;
  /** The product's name as the copy writes it; the product-swap gate replaces it. */
  readonly product: string;
}

const MOTION = new URL("../../../../crates/atelier-motion/", import.meta.url);

/** The primitives the SDK has constructors for (ADR 0058 §2). */
export const PRIMITIVES = [
  "text@1",
  "word_swap@1",
  "grain_gradient@1",
  "iris@1",
  "mark@1",
  "solid@1",
] as const;

/** Layer 4: the library's tokens and the primitive contracts, as the engine publishes them. */
export function libraryCards(): string {
  const library = readFileSync(new URL("library/atelier.motion@1.json", MOTION), "utf8");
  const contracts = PRIMITIVES.map((id) =>
    readFileSync(new URL(`primitives/${id}.json`, MOTION), "utf8").trim(),
  );
  return [
    section("motion-library", library),
    section("primitive-contracts", contracts.join("\n")),
  ].join("\n\n");
}

/** The brief as a section. */
export function briefSection(brief: Brief): string {
  return section(
    "brief",
    `${brief.text}\n\nThe film's language: ${brief.language}. The product: ${brief.product}.`,
  );
}

/** The director's shot list as a section. */
export function shotListSection(list: ShotList): string {
  return section("shot-list", JSON.stringify(list, null, 2));
}

/** Layer 5: the art director's look as a section. */
export function lookSection(look: Look): string {
  return section("look", JSON.stringify(look, null, 2));
}
