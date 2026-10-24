// The directive CI harness (ADR 0066): a directive set is loaded with its versions and pins,
// its rule codes are checked against the research report, and a version is evaluated on the
// five example briefs through an author (a model in A4.2; the committed example scripts here),
// the SDK and the engine's accept pipeline. The ratchet compares two reports.

export { BRIEFS, type Brief, EXAMPLE_ENVELOPE, type Expectation } from "./briefs.ts";
export {
  type Applier,
  type Author,
  type BriefResult,
  type Compiler,
  type EvaluateOptions,
  evaluate,
  type Match,
  type Outcome,
  type Ratchet,
  type Report,
  ratchet,
} from "./harness.ts";
export {
  actorId,
  checkSet,
  type DirectiveFile,
  type DirectiveSet,
  type Header,
  loadSet,
  type Pin,
  parseHeader,
} from "./manifest.ts";
export {
  citedCodes,
  RULE_CODE,
  researchCodes,
  unknownCodes,
  unsourcedNumbers,
} from "./rules.ts";
export { type Diagnostic, typecheck } from "./typecheck.ts";
