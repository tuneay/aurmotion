// The secondary measures (brain review §7's table, ADR 0104 §4): judge-free and deterministic,
// read from the document, the telemetry and the run's record. What no rule or record carries yet
// is named `unmeasured` with the step that will measure it; nothing is estimated.

import type { Film } from "./film.ts";
import { layersOf, SUBJECT_CLASSES } from "./film.ts";
import { typographyOnly } from "./portfolio.ts";

/** A brain run's record, the fields the measures read (`services/api-brain` provenance). */
export interface RunRecord {
  readonly attempts: { readonly compile: number; readonly apply: number };
  readonly totals: { readonly calls: number; readonly usd: number };
  /** Every call's latency, milliseconds (`calls.jsonl`). */
  readonly call_ms: readonly number[];
}

/** Hand counts until a rule counts them (GRS-16's sourceless data: 3.2b; feasibility: 4.2b). */
export interface HandCounts {
  readonly fabricated_data: number;
  readonly substitutions: number;
}

/** One film's secondary measures. */
export interface Secondary {
  readonly film: string;
  /** GRS-09: the share of frames with type and no product, interface or brand motif. */
  readonly typography_only_share: number;
  /** The share of content layers that are a subject (mark, interface) rather than type. */
  readonly object_layer_share: number | null;
  /** HRK-21: the share of entrances in the most common (properties, curve, frames) bundle. */
  readonly entrance_bundle_share: number | null;
  /** Transitions bound by a declared bond (SRK-01 reads the declaration). */
  readonly declared_bond_share: number | null;
  /** The bond checked on the frames (same place, size and colour at the cut): 3.2b. */
  readonly verified_bond_share: "unmeasured";
  /** The focus element's bounds as a share of the frame's height: the telemetry's report does
   * not carry bounds yet (3.2b). */
  readonly focus_height_share: "unmeasured";
  readonly fabricated_data: number | null;
  readonly substitutions: number | null;
  /** Attempts, calls, cost and the model's time until acceptance; null for a hand-written film. */
  readonly run: {
    readonly attempts: number;
    readonly calls: number;
    readonly usd: number;
    readonly model_ms: number;
  } | null;
  /** The telemetry's L1 findings by level and rule. */
  readonly l1: Readonly<Record<"error" | "warning" | "info", Readonly<Record<string, number>>>>;
}

/** Reads a film's secondary measures. */
export function secondary(
  id: string,
  film: Film,
  run: RunRecord | undefined,
  hand: HandCounts | undefined,
): Secondary {
  const content = layersOf(film).filter(
    (e) => e.class === "type" || SUBJECT_CLASSES.includes(e.class),
  );
  const subjects = content.filter((e) => SUBJECT_CLASSES.includes(e.class));
  const entering = layersOf(film).filter((e) => e.class !== "ground" && e.enter.length > 0);
  const bundles = new Map<string, number>();
  for (const e of entering) {
    const key = e.enter
      .map((m) => `${m.property}:${m.curve}:${Math.round((m.end_ms - m.start_ms) / film.frame_ms)}`)
      .sort()
      .join("|");
    bundles.set(key, (bundles.get(key) ?? 0) + 1);
  }
  const transitions = film.shots.slice(1);
  const l1: Record<"error" | "warning" | "info", Record<string, number>> = {
    error: {},
    warning: {},
    info: {},
  };
  for (const c of film.critiques) {
    const level = l1[c.level];
    level[c.rule] = (level[c.rule] ?? 0) + 1;
  }
  return {
    film: id,
    typography_only_share: typographyOnly(film),
    object_layer_share: content.length === 0 ? null : subjects.length / content.length,
    entrance_bundle_share:
      entering.length < 2 ? null : Math.max(...bundles.values()) / entering.length,
    declared_bond_share:
      transitions.length === 0
        ? null
        : transitions.filter((s) => s.bond !== "none").length / transitions.length,
    verified_bond_share: "unmeasured",
    focus_height_share: "unmeasured",
    fabricated_data: hand?.fabricated_data ?? null,
    substitutions: hand?.substitutions ?? null,
    run:
      run === undefined
        ? null
        : {
            attempts: run.attempts.compile + run.attempts.apply,
            calls: run.totals.calls,
            usd: run.totals.usd,
            model_ms: run.call_ms.reduce((s, x) => s + x, 0),
          },
    l1,
  };
}
