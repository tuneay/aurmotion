// The ratchet's diff (ADR 0103 §3; golden examples report §6.1): a film the brain wrote from a
// golden pair's brief is read against the pair, feature by feature: the cuts, the entrances' and
// exits' distances and durations, the later lines' delays, the reading holds. Where the pair has a
// reference measurement, the question is whether the challenger is closer to the reference than
// our golden rewrite is; where it has none, whether the challenger matches the golden. The diff
// decides nothing: the blind comparison decides (ADR 0053); the diff says where.

import type { Element, Film, Motion } from "./film.ts";

/** One measured number of a film. */
export interface Feature {
  readonly value: number;
  readonly unit: "ms" | "px" | "permille" | "mdeg" | "count";
}

/** A film's features by key: `s2.e1.enter.y`, `s1.cut`… Shots and elements count from 1, in the
 * order they appear, so two films of one brief line up without sharing ids. */
export type Features = Readonly<Record<string, Feature>>;

function unitOf(u: string): Feature["unit"] {
  if (u === "px" || u === "permille" || u === "mdeg") {
    return u;
  }
  throw new Error(`${u}: not a unit of a motion`);
}

function span(motions: readonly Motion[]): { start: number; end: number } | undefined {
  if (motions.length === 0) {
    return undefined;
  }
  return {
    start: Math.min(...motions.map((m) => m.start_ms)),
    end: Math.max(...motions.map((m) => m.end_ms)),
  };
}

function elementFeatures(
  out: Record<string, Feature>,
  key: string,
  e: Element,
  shotStart: number,
  first: Element | undefined,
) {
  const visible = e.visible;
  if (visible === undefined) {
    return;
  }
  out[`${key}.appears`] = { value: visible.start_ms - shotStart, unit: "ms" };
  if (first?.visible !== undefined && first !== e) {
    out[`${key}.after_first`] = { value: visible.start_ms - first.visible.start_ms, unit: "ms" };
  }
  out[`${key}.visible`] = { value: visible.end_ms - visible.start_ms, unit: "ms" };
  for (const [phase, motions] of [
    ["enter", e.enter],
    ["exit", e.exit],
  ] as const) {
    const s = span(motions);
    if (s === undefined) {
      continue;
    }
    out[`${key}.${phase}.ms`] = { value: s.end - s.start, unit: "ms" };
    for (const m of motions) {
      out[`${key}.${phase}.${m.property}`] = { value: m.to - m.from, unit: unitOf(m.unit) };
      if (m.tau_ms !== undefined) {
        out[`${key}.${phase}.${m.property}.tau`] = { value: m.tau_ms, unit: "ms" };
      }
    }
  }
  e.moves.forEach((m, i) => {
    const mk = `${key}.move${i + 1}`;
    out[`${mk}.${m.property}`] = { value: m.to - m.from, unit: unitOf(m.unit) };
    out[`${mk}.at`] = { value: m.start_ms - visible.start_ms, unit: "ms" };
    out[`${mk}.ms`] = { value: m.end_ms - m.start_ms, unit: "ms" };
  });
  // The reading hold (TYP-01's window as the document measures it): from the entrance's end to
  // the exit's start. Without a measured exit (a mask's, which the telemetry does not list) the
  // hold is not written.
  if (e.text_role === "read" && e.leaves_ms !== undefined) {
    out[`${key}.hold`] = { value: e.leaves_ms - (e.entered_ms ?? visible.start_ms), unit: "ms" };
  }
}

/** A film's features. */
export function features(film: Film): Features {
  const out: Record<string, Feature> = {};
  out["shots"] = { value: film.shots.length, unit: "count" };
  out["duration"] = { value: film.shots.at(-1)?.end_ms ?? 0, unit: "ms" };
  film.shots.forEach((shot, i) => {
    const key = `s${i + 1}`;
    out[`${key}.cut`] = { value: shot.end_ms, unit: "ms" };
    out[`${key}.length`] = { value: shot.end_ms - shot.start_ms, unit: "ms" };
    const seen = shot.elements.filter((e) => e.class !== "ground" && e.visible !== undefined);
    out[`${key}.layers`] = { value: seen.length, unit: "count" };
    seen.forEach((e, r) => {
      elementFeatures(out, `${key}.e${r + 1}`, e, shot.start_ms, seen[0]);
    });
  });
  return out;
}

/** A measurement of the reference, keyed as our features are. */
export interface ReferenceMeasure extends Feature {
  /** Where it was measured: the report's section and its method. */
  readonly source: string;
}

/** A pair's reference measurements (`reference.json`). */
export interface ReferenceMeasures {
  readonly source: string;
  readonly fps: number;
  readonly measures: Readonly<Record<string, ReferenceMeasure>>;
  /** Measured moments with no feature on our side, kept so nothing measured is lost. */
  readonly unmatched: readonly {
    readonly what: string;
    readonly value: string;
    readonly source: string;
    readonly why: string;
  }[];
}

/** How the challenger stands on one feature. */
export type Standing =
  | "closer" // nearer the reference than the golden is, beyond the tolerance
  | "same" // as near as the golden, within the tolerance
  | "farther" // farther from the reference than the golden is
  | "matches" // no reference: within the tolerance of the golden
  | "differs" // no reference: beyond it
  | "missing" // the challenger has no such feature
  | "extra"; // the challenger has a feature the pair has not

/** One line of the diff. */
export interface DiffLine {
  readonly key: string;
  readonly unit: Feature["unit"];
  readonly reference?: number;
  readonly golden?: number;
  readonly challenger?: number;
  /** The tolerance the standing used: one frame of the challenger for times, 1 for the rest. */
  readonly tolerance: number;
  readonly standing: Standing;
}

/** The diff of a challenger against a golden pair. */
export interface RatchetDiff {
  readonly pair: string;
  readonly lines: readonly DiffLine[];
  /** How many lines of each standing. */
  readonly summary: Readonly<Record<Standing, number>>;
}

const STANDINGS: readonly Standing[] = [
  "closer",
  "same",
  "farther",
  "matches",
  "differs",
  "missing",
  "extra",
];

/** Diffs `challenger` against the pair's golden features and reference measurements. A count
 * is compared exactly. */
export function ratchetDiff(
  pair: string,
  golden: Features,
  reference: ReferenceMeasures | undefined,
  challenger: Features,
  challengerFrameMs: number,
): RatchetDiff {
  const keys = new Set([
    ...Object.keys(golden),
    ...Object.keys(reference?.measures ?? {}),
    ...Object.keys(challenger),
  ]);
  const lines: DiffLine[] = [];
  for (const key of [...keys].sort()) {
    const g = golden[key];
    const r = reference?.measures[key];
    const c = challenger[key];
    const unit = (g ?? r ?? c)?.unit ?? "count";
    const tolerance = unit === "ms" ? challengerFrameMs : unit === "count" ? 0 : 1;
    const base = {
      key,
      unit,
      tolerance,
      ...(r === undefined ? {} : { reference: r.value }),
      ...(g === undefined ? {} : { golden: g.value }),
      ...(c === undefined ? {} : { challenger: c.value }),
    };
    let standing: Standing;
    if (c === undefined) {
      standing = "missing";
    } else if (g === undefined && r === undefined) {
      standing = "extra";
    } else if (r !== undefined && g !== undefined) {
      const gap = Math.abs(g.value - r.value);
      const cgap = Math.abs(c.value - r.value);
      standing = cgap < gap - tolerance ? "closer" : cgap > gap + tolerance ? "farther" : "same";
    } else {
      const against = (r ?? g)?.value ?? 0;
      standing = Math.abs(c.value - against) <= tolerance ? "matches" : "differs";
    }
    lines.push({ ...base, standing });
  }
  const summary = Object.fromEntries(
    STANDINGS.map((s) => [s, lines.filter((l) => l.standing === s).length]),
  ) as Record<Standing, number>;
  return { pair, lines, summary };
}
