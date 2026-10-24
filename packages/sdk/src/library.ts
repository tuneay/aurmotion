// The engine's motion library `atelier.motion@1` (ADR 0028), read from its one data file. A
// script names a library token; the draft copies the library's value into the document, as
// `spec/02` §0 asks (the document carries the values of the tokens it uses).

import type { Token } from "@atelier/types";
import library from "../../../crates/atelier-motion/library/atelier.motion@1.json" with {
  type: "json",
};

/** The names the library publishes. */
export type LibraryName = keyof typeof library.tokens;

/**
 * The kind of a library token, read from the fields that tell the token kinds apart (`spec/02`
 * §7): a spring has `duration_ms`, `exp_in` has `tau_ms`, a bezier has control points, a linear
 * token has only its range. JSON imports widen `kind` itself to `string`, so the shape is the
 * typed source.
 */
export type LibraryKind<N extends LibraryName> = (typeof library.tokens)[N] extends {
  duration_ms: number;
}
  ? "spring"
  : (typeof library.tokens)[N] extends { tau_ms: number }
    ? "exp_in"
    : (typeof library.tokens)[N] extends { x1_milli: number }
      ? "bezier"
      : "linear";

/** The library's `source` label, as every one of its tokens carries it. */
export const LIBRARY_SOURCE: string = library.source;

/**
 * The library's copy of `name`. The file is data `atelier-motion` reads with the document's own
 * typing rules and compares with `spec/02` §7 in its tests, so the cast only names what the
 * JSON already is.
 */
export function libraryToken(name: LibraryName): Token {
  return library.tokens[name] as Token;
}
