// The portfolio's two gates (ADR 0054 §3–§4, ADR 0104 §2–§3), v1 at the local scale (S1: every
// film evals has measured; S2 across users comes with the cloud, A8):
//   - the uniqueness guard reads each film on two of ADR 0054's three axes, structure and motion
//     signature, and names the third, the visual embedding, unmeasured until an embedding model is
//     chosen; it reports the nearest films, of the same brand and of others;
//   - the second-order default counter counts fonts, palette relations, primitives, transitions
//     and recipes over the last 20 projects and flags a choice above 30 % (MRK-06), except a
//     choice the brand's kit owns (identity repeats, grammar does not).
// Every component of a distance is a share or a distance between shares, in [0, 1], so no scale
// constant is chosen; thresholds wait for the human panel (null: the gates measure and decide
// nothing until then).

import type { DocumentView, Element, Film } from "./film.ts";
import { layersOf, SUBJECT_CLASSES } from "./film.ts";

/** A film of the portfolio. */
export interface Entry {
  readonly id: string;
  readonly brand: string;
  readonly film: Film;
  readonly document: DocumentView;
}

/** A distribution: share by category, summing to 1 (or empty). */
export type Shares = Readonly<Record<string, number>>;

/** A film's signature on the guard's axes. */
export interface Signature {
  readonly id: string;
  readonly brand: string;
  readonly structure: {
    /** Cut positions as fractions of the film's length, the last cut excluded. */
    readonly cuts: readonly number[];
    readonly bonds: Shares;
  };
  readonly motion: {
    /** Measured motions by curve class. */
    readonly curves: Shares;
    /** Shannon entropy of `curves`, bits (ADR 0054's "curve entropy"; reported). */
    readonly curve_entropy: number;
    /** Entrances' property sets (`x`, `x+y`, `scale`…). */
    readonly entrances: Shares;
    /** The share of entrances that start on a frame another entrance starts on (HRK-01). */
    readonly same_frame: number;
    /** The share of a cascade's offsets equal, within a frame, to its most common offset
     * (ADR 0054's "cascade variance" as a share: 1 is a metronome, HRK-03/04). */
    readonly cascade_uniformity: number;
    /** The share of frames that show type and no subject (GRS-09). */
    readonly typography_only: number;
  };
}

function shares(items: readonly string[]): Shares {
  const out: Record<string, number> = {};
  for (const i of items) {
    out[i] = (out[i] ?? 0) + 1;
  }
  for (const k of Object.keys(out)) {
    out[k] = (out[k] ?? 0) / items.length;
  }
  return out;
}

function entropy(s: Shares): number {
  return -Object.values(s).reduce((h, p) => (p > 0 ? h + p * Math.log2(p) : h), 0);
}

/** Total variation distance between two distributions, in [0, 1]. */
export function totalVariation(a: Shares, b: Shares): number {
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  let sum = 0;
  for (const k of keys) {
    sum += Math.abs((a[k] ?? 0) - (b[k] ?? 0));
  }
  return sum / 2;
}

/** The area between two empirical distributions on [0, 1] (the one-dimensional earth mover's
 * distance), in [0, 1]; two empty sets are 0 apart, an empty and a full one 0.5. */
export function earthMover(a: readonly number[], b: readonly number[]): number {
  const grid = [...new Set([0, 1, ...a, ...b])].sort((x, y) => x - y);
  const cdf = (xs: readonly number[], t: number) =>
    xs.length === 0 ? 0.5 : xs.filter((x) => x <= t).length / xs.length;
  let area = 0;
  for (let i = 0; i + 1 < grid.length; i += 1) {
    const t = grid[i] ?? 0;
    area += Math.abs(cdf(a, t) - cdf(b, t)) * ((grid[i + 1] ?? t) - t);
  }
  return area;
}

/** The entrances: elements with a measured entrance, other than ground. */
function entrances(film: Film): readonly Element[] {
  return layersOf(film).filter((e) => e.class !== "ground" && e.enter.length > 0);
}

/** The share of frames that show type and no subject (GRS-09); frames show what is visible. */
export function typographyOnly(film: Film): number {
  const [first, end] = film.frames;
  const layers = layersOf(film).filter((e) => e.visible !== undefined && e.class !== "ground");
  let only = 0;
  for (let f = first; f < end; f += 1) {
    const t = f * film.frame_ms;
    const seen = layers.filter(
      (e) =>
        e.visible !== undefined && e.visible.start_ms <= t + 1e-6 && t + 1e-6 < e.visible.end_ms,
    );
    const subject = seen.some((e) => SUBJECT_CLASSES.includes(e.class));
    if (!subject && seen.some((e) => e.class === "type")) {
      only += 1;
    }
  }
  return end > first ? only / (end - first) : 0;
}

/** A film's signature. */
export function signature(entry: Entry): Signature {
  const { film } = entry;
  const length = film.shots.at(-1)?.end_ms ?? 0;
  const cuts = film.shots.slice(0, -1).map((s) => (length > 0 ? s.end_ms / length : 0));
  const bonds = shares(film.shots.slice(1).map((s) => s.bond));
  const motions = layersOf(film).flatMap((e) => [...e.enter, ...e.moves, ...e.exit]);
  const curves = shares(motions.map((m) => m.curve.replace(/\(.*$/, "")));
  const enters = entrances(film);
  const frameOf = (e: Element) => Math.round((e.visible?.start_ms ?? 0) / film.frame_ms);
  const starts = enters.map(frameOf);
  const same = starts.filter((f, i) => starts.some((g, j) => j !== i && g === f)).length;
  // A cascade: the entrances of one shot after its first, their offsets from the one before.
  const offsets = film.shots.flatMap((s) => {
    const f = s.elements.filter((e) => enters.includes(e)).map(frameOf);
    return f.slice(1).map((x, i) => x - (f[i] ?? x));
  });
  const modal = Object.entries(shares(offsets.map(String))).sort(
    ([x, a], [y, b]) => b - a || Number(x) - Number(y),
  )[0];
  const uniform =
    modal === undefined
      ? 0
      : offsets.filter((o) => Math.abs(o - Number(modal[0])) <= 1).length / offsets.length;
  return {
    id: entry.id,
    brand: entry.brand,
    structure: { cuts, bonds },
    motion: {
      curves,
      curve_entropy: entropy(curves),
      entrances: shares(enters.map((e) => e.enter.map((m) => m.property).join("+"))),
      same_frame: starts.length === 0 ? 0 : same / starts.length,
      cascade_uniformity: uniform,
      typography_only: typographyOnly(film),
    },
  };
}

/** How alike two films are, per axis: 1 − distance; the embedding axis is not measured. */
export interface Similarity {
  readonly a: string;
  readonly b: string;
  readonly structure: number;
  readonly motion: number;
  readonly embedding: null;
  /** The mean of the measured axes. */
  readonly overall: number;
}

/** Compares two signatures. */
export function similarity(a: Signature, b: Signature): Similarity {
  const structure =
    1 -
    (earthMover(a.structure.cuts, b.structure.cuts) +
      totalVariation(a.structure.bonds, b.structure.bonds)) /
      2;
  const ma = a.motion;
  const mb = b.motion;
  const motion =
    1 -
    (totalVariation(ma.curves, mb.curves) +
      totalVariation(ma.entrances, mb.entrances) +
      Math.abs(ma.same_frame - mb.same_frame) +
      Math.abs(ma.cascade_uniformity - mb.cascade_uniformity) +
      Math.abs(ma.typography_only - mb.typography_only)) /
      5;
  return {
    a: a.id,
    b: b.id,
    structure,
    motion,
    embedding: null,
    overall: (structure + motion) / 2,
  };
}

/** The guard's reading of one film against the portfolio. */
export interface GuardReading {
  readonly film: string;
  /** The most alike film of another brand (MRK-09's concern), if any. */
  readonly nearest_other_brand: Similarity | null;
  /** The most alike film of the same brand (identity may repeat; reported). */
  readonly nearest_same_brand: Similarity | null;
  /** The similarity above which the film must diverge; null until the panel sets it. */
  readonly threshold: number | null;
  readonly must_diverge: boolean | null;
}

/** Reads the guard for `film` against every other signature. */
export function guard(
  film: Signature,
  portfolio: readonly Signature[],
  threshold: number | null,
): GuardReading {
  const nearest = (pool: readonly Signature[]) =>
    pool
      .map((s) => similarity(film, s))
      .sort((x, y) => y.overall - x.overall || x.b.localeCompare(y.b))[0] ?? null;
  const others = portfolio.filter((s) => s.id !== film.id);
  const other = nearest(others.filter((s) => s.brand !== film.brand));
  return {
    film: film.id,
    nearest_other_brand: other,
    nearest_same_brand: nearest(others.filter((s) => s.brand === film.brand)),
    threshold,
    must_diverge: threshold === null || other === null ? null : other.overall > threshold,
  };
}

/** What a brand's kit owns: choices that are identity, exempt from the counter. */
export interface BrandKit {
  readonly brand: string;
  /** Font files by BLAKE3. */
  readonly fonts: readonly string[];
  /** Colours, `#rrggbb`. */
  readonly colors: readonly string[];
  /** Signature transitions and motions (`bond:match_cut`, `exit:collapse_edges`…). */
  readonly signatures: readonly string[];
}

/** One film's choices in the counter's five kinds. */
export interface Choices {
  readonly font: readonly string[];
  readonly palette: readonly string[];
  readonly primitive: readonly string[];
  readonly transition: readonly string[];
  /** Recipes are not in documents yet (`packages/recipes` opens with the first one, ADR 0066). */
  readonly recipe: null;
}

/** The counter's kinds. */
export const KINDS = ["font", "palette", "primitive", "transition"] as const;

/** A film's choices, read from its document. */
export function choices(entry: Entry): Choices {
  const doc = entry.document;
  const font = Object.values(doc.assets)
    .filter((a) => a.kind === "font")
    .map((a) => `font:${a.hash ?? ""}`);
  const film = Object.values(doc.nodes).find((n) => n.kind === "film");
  const color = (token: string | undefined) =>
    token === undefined ? undefined : doc.tokens[token]?.srgb;
  const ground = color(film?.background);
  const inks = Object.values(doc.nodes)
    .filter((n) => n.kind === "layer")
    .map((n) => {
      const c = n.props?.["color"];
      return typeof c === "object" && c !== null && "token" in c
        ? color(String((c as { token: unknown }).token))
        : undefined;
    })
    .filter((c): c is string => c !== undefined);
  const palette = [...new Set(inks)].sort().map((ink) => `palette:${ground ?? "none"}/${ink}`);
  const layers = layersOf(entry.film);
  const primitive = [...new Set(layers.map((e) => `primitive:${e.primitive}`))].sort();
  const transition = [
    ...new Set([
      ...entry.film.shots.slice(1).map((s) => `bond:${s.bond}`),
      ...layers.flatMap((e) => Object.entries(e.styles).map(([role, style]) => `${role}:${style}`)),
    ]),
  ].sort();
  return { font: [...new Set(font)].sort(), palette, primitive, transition, recipe: null };
}

/** MRK-06: the window and the share above which a choice is a second-order default. */
export const MRK_06 = { window: 20, share: 0.3 } as const;

/** One counted choice. */
export interface Counted {
  readonly choice: string;
  readonly kind: (typeof KINDS)[number];
  /** Projects in the window that use it. */
  readonly projects: number;
  readonly share: number;
  /** Over MRK-06's share and not exempt. */
  readonly default: boolean;
  /** Owned by the brand's kit of every project that uses it. */
  readonly exempt: boolean;
  /** `share − 0.30` for a default: what the tournament's diversity penalty multiplies. */
  readonly excess: number;
}

/** The counter's reading over the last `MRK_06.window` projects, oldest first. */
export interface CounterReading {
  readonly window: number;
  readonly counted: readonly Counted[];
  /** The tournament's penalty coefficient; null until calibrated (ADR 0054 §4). */
  readonly coefficient: number | null;
  readonly recipes: "unmeasured";
}

/** Counts the choices of the last 20 projects. */
export function countDefaults(
  projects: readonly { readonly entry: Entry; readonly kit: BrandKit | undefined }[],
): CounterReading {
  const window = projects.slice(-MRK_06.window);
  const owned = (kit: BrandKit | undefined, choice: string) =>
    kit !== undefined &&
    (kit.fonts.some((f) => choice === `font:${f}`) ||
      kit.colors.some((c) => choice.startsWith("palette:") && choice.split(/[:/]/).includes(c)) ||
      kit.signatures.includes(choice));
  const uses = new Map<string, { kind: (typeof KINDS)[number]; kits: (BrandKit | undefined)[] }>();
  for (const { entry, kit } of window) {
    const c = choices(entry);
    for (const kind of KINDS) {
      for (const choice of c[kind]) {
        const u = uses.get(choice) ?? { kind, kits: [] };
        u.kits.push(kit);
        uses.set(choice, u);
      }
    }
  }
  const counted: Counted[] = [...uses]
    .map(([choice, u]) => {
      const share = u.kits.length / window.length;
      const exempt = u.kits.every((k) => owned(k, choice));
      const over = share > MRK_06.share && !exempt;
      return {
        choice,
        kind: u.kind,
        projects: u.kits.length,
        share,
        default: over,
        exempt,
        excess: over ? share - MRK_06.share : 0,
      };
    })
    .sort((x, y) => y.share - x.share || x.choice.localeCompare(y.choice));
  return { window: window.length, counted, coefficient: null, recipes: "unmeasured" };
}
