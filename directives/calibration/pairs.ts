// The calibration set's source (ADR 0053, first experiment): 50 pairs, 20 from the reference
// library and 30 of our own early outputs. A library pair is two references of different tiers
// showing the same kind of moment; the candidates are enumerated from the catalog, and a human
// writes each chosen pair's windows and brief before it is `ready`. Nothing here invents a
// moment: a candidate's windows are empty until written.

import type { CalibrationPair, Moment } from "@atelier/types/agent";

/** A reference as `references/catalog.json` lists it (the fields the set needs). */
export interface CatalogReference {
  readonly id: string;
  readonly quality_tier: "A" | "B" | "C";
  readonly brand: string;
  readonly format: string;
}

/** The catalog. */
export interface Catalog {
  readonly count: number;
  readonly references: readonly CatalogReference[];
}

/** The three kinds of moment the first experiment compares (ADR 0053). */
export const MOMENTS: readonly Moment[] = ["opening", "logo_lockup", "ui_demo"];

/** How many pairs of each origin the set has (ADR 0053). */
export const TARGET = { library: 20, own: 30 } as const;

/** Every library candidate: an A-tier reference against a lower-tier one, per moment, ids in
 * catalog order, status `pending` with empty windows and no brief. Deterministic: the same
 * catalog gives the same list. */
export function libraryCandidates(catalog: Catalog): readonly CalibrationPair[] {
  const refs = [...catalog.references].sort((x, y) => x.id.localeCompare(y.id));
  const out: CalibrationPair[] = [];
  for (const moment of MOMENTS) {
    for (const a of refs.filter((r) => r.quality_tier === "A")) {
      for (const b of refs.filter((r) => r.quality_tier !== "A")) {
        out.push({
          id: `lib_${moment}_${a.id}_${b.id}`,
          origin: "library",
          moment,
          a: { source: { reference: { reference: a.id, tier: "a" } }, start_ms: 0, end_ms: 0 },
          b: {
            source: { reference: { reference: b.id, tier: b.quality_tier === "B" ? "b" : "c" } },
            start_ms: 0,
            end_ms: 0,
          },
          status: "pending",
        });
      }
    }
  }
  return out;
}

/** A pair can be shown: marked ready, both windows written, the brief written. */
export function ready(pair: CalibrationPair): boolean {
  return (
    pair.status === "ready" &&
    pair.brief !== undefined &&
    pair.a.end_ms > pair.a.start_ms &&
    pair.b.end_ms > pair.b.start_ms
  );
}

/** The set as planned: the ready pairs taken in order up to each origin's target, and how many
 * each origin still lacks. */
export interface Plan {
  readonly pairs: readonly CalibrationPair[];
  readonly shortfall: { readonly library: number; readonly own: number };
}

/** Plans the set from the library pairs (candidates with their windows and briefs written) and
 * our own pairs. */
export function plan(library: readonly CalibrationPair[], own: readonly CalibrationPair[]): Plan {
  const take = (pairs: readonly CalibrationPair[], origin: "library" | "own", n: number) =>
    pairs.filter((p) => p.origin === origin && ready(p)).slice(0, n);
  const lib = take(library, "library", TARGET.library);
  const ours = take(own, "own", TARGET.own);
  return {
    pairs: [...lib, ...ours],
    shortfall: { library: TARGET.library - lib.length, own: TARGET.own - ours.length },
  };
}
