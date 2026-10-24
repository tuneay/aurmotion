// The judge calibration harness (ADR 0053, 0066): the 50-pair set's source, the blind view, the
// two orders and their outcome, Bradley–Terry strength with a bootstrap interval, Kendall τ
// against the human panel, the pre-written statistical power, the calibration gate and the
// self-preference measure. Built and tested here; run in A4.4.

export {
  calibrationGate,
  type Gate,
  selfPreference,
} from "./gate.ts";
export {
  type ClipPackage,
  crossFamily,
  family,
  flipRate,
  ORDERS,
  outcome,
  type PairOutcome,
  type PairPackage,
  view,
} from "./judge.ts";
export {
  type Catalog,
  type CatalogReference,
  libraryCandidates,
  MOMENTS,
  type Plan,
  plan,
  ready,
  TARGET,
} from "./pairs.ts";
export {
  bradleyTerry,
  decide,
  kendallTau,
  normalQuantile,
  POWER_TABLE,
  type Strength,
  samplesForPreference,
} from "./stats.ts";
