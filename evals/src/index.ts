// evals (A4.4; ADR 0103, 0104): the golden set and its bit-for-bit reproduction, the ratchet's
// diff, the judge protocol's run (blind pairs, two orders in two rounds, ballots), the
// cluster-bootstrapped Bradley–Terry tournament, the calibration gate v1, the champion/challenger
// rule, the portfolio uniqueness guard v1, the second-order default counter, the secondary
// measures and the pre-registered A/B plan. No model is called here.

export { blake3, deriveKey, STATE_HASH_CONTEXT, stateHash } from "./blake3.ts";
export { canonical, compact, DECIMALS, normalise, q6, sha256 } from "./canonical.ts";
export {
  crown,
  type Decision,
  decideChampion,
  type Evidence,
  type L1Count,
  type Reign,
  SIGN_ALPHA,
} from "./champion.ts";
export {
  curveKey,
  type DocumentView,
  type Element,
  type Film,
  type LayerClass,
  layersOf,
  type Motion,
  ms,
  PRIMITIVE_CLASS,
  readFilm,
  type Shot,
  SUBJECT_CLASSES,
  type Telemetry,
} from "./film.ts";
export { ALPHA, type GateReading, gate, majority, type Panel } from "./gate.ts";
export {
  backendOf,
  type FrameHashes,
  GOLDEN_DIR,
  type GoldenPair,
  loadPair,
  type Manifest,
  manifest,
  pairFile,
  pairIds,
  REPO_ROOT,
} from "./golden.ts";
export { type AbPlan, detectable, type PlanReading, readPlan } from "./plan.ts";
export {
  type BrandKit,
  type Choices,
  type CounterReading,
  choices,
  countDefaults,
  type Entry,
  earthMover,
  type GuardReading,
  guard,
  MRK_06,
  type Signature,
  type Similarity,
  signature,
  similarity,
  totalVariation,
  typographyOnly,
} from "./portfolio.ts";
export {
  type ArmResult,
  type Ask,
  armResults,
  type Ballot,
  type BlindPair,
  ballot,
  type Comparison,
  clipHash,
  type Entrant,
  type Judge,
  judgeView,
  outcomes,
  plan,
  QUESTION,
  readBallot,
  type Session,
  SHEET,
  sheetFrames,
  sheetHash,
} from "./protocol.ts";
export { mulberry32, seedOf, shuffle } from "./random.ts";
export {
  type DiffLine,
  type Feature,
  type Features,
  features,
  type RatchetDiff,
  type ReferenceMeasures,
  ratchetDiff,
  type Standing,
} from "./ratchet.ts";
export { type HandCounts, type RunRecord, type Secondary, secondary } from "./secondary.ts";
export { signTest, strengthOf, type Tournament, tournament, verdict } from "./tournament.ts";
