// A film as evals reads it (ADR 0103): the accepted document and the telemetry's measured motion
// specs, turned into shots, elements and their motions. Nothing here renders and nothing is
// estimated: times come from the specs' exact rationals, the shot and layer facts from the
// document. What the telemetry does not list (a mask's exit, a reveal's glyphs) stays absent and
// is named absent by the readers, never written as 0.

import type { Critique, CurveClass, MotionEvent, MotionSpec, Rational } from "@atelier/types/agent";

/** The telemetry process's answer (`atelier_perception::report`). */
export interface Telemetry {
  readonly frames: readonly [number, number];
  readonly measured: readonly {
    readonly shot: string;
    readonly spec: { readonly motion_spec: MotionSpec };
    readonly text: string;
  }[];
}

/** The fields of an accepted document evals reads. */
export interface DocumentView {
  readonly nodes: Readonly<Record<string, DocumentNode>>;
  readonly assets: Readonly<Record<string, { readonly kind: string; readonly hash?: string }>>;
  readonly tokens: Readonly<Record<string, DocumentToken>>;
}

/** A node, the fields evals reads. */
export interface DocumentNode {
  readonly kind: string;
  readonly parent?: string;
  readonly order?: string;
  readonly use?: string;
  readonly text_role?: string;
  readonly fps?: Rational;
  readonly genre?: string;
  readonly language?: string;
  readonly background?: string;
  readonly transition_in?: { readonly bond: string };
  readonly motions?: Readonly<
    Record<string, { readonly role?: string; readonly props?: { readonly style?: unknown } }>
  >;
  readonly props?: Readonly<Record<string, unknown>>;
}

/** A token, the fields evals reads. */
export interface DocumentToken {
  readonly kind: string;
  readonly font?: string;
  readonly srgb?: string;
  readonly source?: string;
}

/** What a layer's primitive puts on screen (GRS-09, MRK-01). */
export type LayerClass = "type" | "mark" | "ui" | "effect" | "ground" | "unclassified";

/** The library's primitives by what they show (`crates/atelier-motion/primitives`). A primitive
 * missing here is `unclassified`, never guessed. */
export const PRIMITIVE_CLASS: Readonly<Record<string, LayerClass>> = {
  "text@1": "type",
  "text@2": "type",
  "word_swap@1": "type",
  "mark@1": "mark",
  "cursor@1": "ui",
  "burst@1": "effect",
  "focus@1": "effect",
  "iris@1": "effect",
  "solid@1": "ground",
  "grain_gradient@1": "ground",
  "grain_gradient@2": "ground",
};

/** Classes that are content a frame shows, beyond type: the product, its interface, the brand's
 * motif (GRS-09: a frame without any of them is a typography-only frame). */
export const SUBJECT_CLASSES: readonly LayerClass[] = ["mark", "ui"];

/** One measured motion of one property. */
export interface Motion {
  readonly property: string;
  readonly unit: string;
  readonly from: number;
  readonly to: number;
  readonly start_ms: number;
  readonly end_ms: number;
  /** The curve class as one word: `bezier(0,250,0,950)`, `exp_in(125)`, `spring(500,0)`… */
  readonly curve: string;
  /** τ when the curve is an exponential. */
  readonly tau_ms?: number;
}

/** A layer of a shot. */
export interface Element {
  readonly id: string;
  readonly primitive: string;
  readonly class: LayerClass;
  readonly text_role: string;
  /** The document's motion styles by role: `{ enter: "reveal", exit: "accelerate_out" }`. */
  readonly styles: Readonly<Record<string, string>>;
  /** When it is seen, if the telemetry lists it. */
  readonly visible?: { readonly start_ms: number; readonly end_ms: number };
  /** When its entrance is over: the last end of every motion that starts on its first visible
   * frame (a reveal's window outlasts its keyframe's). */
  readonly entered_ms?: number;
  /** When its exit begins: the first start of every motion that ends on its last visible frame. */
  readonly leaves_ms?: number;
  /** Motions that start on its first visible frame, the tightest per property. */
  readonly enter: readonly Motion[];
  /** Motions that end on its last visible frame. */
  readonly exit: readonly Motion[];
  /** Every other motion. */
  readonly moves: readonly Motion[];
}

/** A shot: a scene with its span and its layers in the order they appear. */
export interface Shot {
  readonly id: string;
  readonly start_ms: number;
  readonly end_ms: number;
  /** How it is bound to the shot before it: the document's `transition_in.bond`. */
  readonly bond: string;
  readonly elements: readonly Element[];
}

/** A film read from its document and telemetry. */
export interface Film {
  readonly fps: number;
  /** One frame, milliseconds. */
  readonly frame_ms: number;
  readonly frames: readonly [number, number];
  readonly genre: string;
  readonly language: string;
  readonly shots: readonly Shot[];
  /** The layers no scene holds (a film-level ground). */
  readonly loose: readonly Element[];
  /** The telemetry's L1 critiques, in shot order. */
  readonly critiques: readonly (Critique & { readonly shot: string })[];
}

/** A rational as milliseconds. */
export function ms(r: Rational): number {
  return r.num / r.den;
}

/** A curve class as one word. */
export function curveKey(c: CurveClass): string {
  if (typeof c === "string") {
    return c;
  }
  if ("bezier" in c) {
    const b = c.bezier;
    return `bezier(${b.x1_milli},${b.y1_milli},${b.x2_milli},${b.y2_milli})`;
  }
  if ("exp_in" in c) {
    return `exp_in(${c.exp_in.tau_ms})`;
  }
  return `spring(${c.spring.duration_ms},${c.spring.bounce_milli})`;
}

function motion(e: MotionEvent): Motion {
  const tau =
    typeof e.curve === "object" && "exp_in" in e.curve ? e.curve.exp_in.tau_ms : undefined;
  return {
    property: e.property,
    unit: e.unit,
    from: e.from,
    to: e.to,
    start_ms: ms(e.start_ms),
    end_ms: ms(e.end_ms),
    curve: curveKey(e.curve),
    ...(tau === undefined ? {} : { tau_ms: tau }),
  };
}

/** Of the events that move one property in one phase, the tightest: the earliest end; a
 * classified curve before `unclassified`. A reveal's own window and its keyframe's window
 * describe the same displacement; the keyframe's is the motion. */
function tightest(motions: readonly Motion[]): readonly Motion[] {
  const by = new Map<string, Motion>();
  for (const m of motions) {
    const seen = by.get(m.property);
    const better =
      seen === undefined ||
      m.end_ms < seen.end_ms ||
      (m.end_ms === seen.end_ms && seen.curve === "unclassified" && m.curve !== "unclassified");
    if (better) {
      by.set(m.property, m);
    }
  }
  return [...by.values()].sort((a, b) => a.property.localeCompare(b.property));
}

function styleOf(style: unknown): string | undefined {
  if (typeof style === "object" && style !== null && "enum" in style) {
    const v = (style as { enum: unknown }).enum;
    return typeof v === "string" ? v : undefined;
  }
  return undefined;
}

/** Reads a film. */
export function readFilm(document: DocumentView, telemetry: Telemetry): Film {
  const film = Object.values(document.nodes).find((n) => n.kind === "film");
  if (film?.fps === undefined) {
    throw new Error("the document has no film node with a frame rate");
  }
  const fps = film.fps.num / film.fps.den;
  const frame_ms = 1000 / fps;
  const events = new Map<string, MotionEvent[]>();
  const critiques: (Critique & { shot: string })[] = [];
  for (const m of telemetry.measured) {
    for (const e of m.spec.motion_spec.events) {
      events.set(e.element, [...(events.get(e.element) ?? []), e]);
    }
    for (const c of m.spec.motion_spec.critiques) {
      critiques.push({ ...c, shot: m.shot });
    }
  }
  const element = (id: string, node: DocumentNode): Element => {
    const all = events.get(id) ?? [];
    const seen = all.find((e) => e.property === "visible");
    const visible =
      seen === undefined ? undefined : { start_ms: ms(seen.start_ms), end_ms: ms(seen.end_ms) };
    const enter: Motion[] = [];
    const exit: Motion[] = [];
    const moves: Motion[] = [];
    for (const e of all) {
      if (e.property === "visible") {
        continue;
      }
      const m = motion(e);
      if (visible !== undefined && Math.abs(m.start_ms - visible.start_ms) <= frame_ms) {
        enter.push(m);
      } else if (visible !== undefined && Math.abs(m.end_ms - visible.end_ms) <= frame_ms) {
        exit.push(m);
      } else {
        moves.push(m);
      }
    }
    const styles: Record<string, string> = {};
    for (const [role, mo] of Object.entries(node.motions ?? {})) {
      const s = styleOf(mo.props?.style);
      if (s !== undefined) {
        styles[mo.role ?? role] = s;
      }
    }
    const primitive = node.use ?? "";
    return {
      id,
      primitive,
      class: PRIMITIVE_CLASS[primitive] ?? "unclassified",
      text_role: node.text_role ?? "none",
      styles,
      ...(visible === undefined ? {} : { visible }),
      ...(enter.length === 0 ? {} : { entered_ms: Math.max(...enter.map((m) => m.end_ms)) }),
      ...(exit.length === 0 ? {} : { leaves_ms: Math.min(...exit.map((m) => m.start_ms)) }),
      enter: tightest(enter),
      exit: tightest(exit),
      moves: [...moves].sort(
        (a, b) => a.start_ms - b.start_ms || a.property.localeCompare(b.property),
      ),
    };
  };
  const appearance = (a: Element, b: Element) =>
    (a.visible?.start_ms ?? Number.POSITIVE_INFINITY) -
      (b.visible?.start_ms ?? Number.POSITIVE_INFINITY) || a.id.localeCompare(b.id);
  const layers = Object.entries(document.nodes)
    .filter(([, n]) => n.kind === "layer")
    .sort(([a], [b]) => a.localeCompare(b));
  /** The nearest scene above a node, through groups. */
  const sceneOf = (node: DocumentNode): string | undefined => {
    let parent = node.parent;
    for (let depth = 0; parent !== undefined && depth < 64; depth += 1) {
      const up = document.nodes[parent];
      if (up === undefined) {
        return undefined;
      }
      if (up.kind === "scene") {
        return parent;
      }
      parent = up.parent;
    }
    return undefined;
  };
  const shots: Shot[] = [];
  for (const [id, node] of Object.entries(document.nodes)) {
    if (node.kind !== "scene") {
      continue;
    }
    const elements = layers
      .filter(([, n]) => sceneOf(n) === id)
      .map(([lid, n]) => element(lid, n))
      .sort(appearance);
    const spans = elements.flatMap((e) => (e.visible === undefined ? [] : [e.visible]));
    if (spans.length === 0) {
      throw new Error(`shot ${id}: the telemetry shows none of its layers`);
    }
    shots.push({
      id,
      start_ms: Math.min(...spans.map((s) => s.start_ms)),
      end_ms: Math.max(...spans.map((s) => s.end_ms)),
      bond: node.transition_in?.bond ?? "none",
      elements,
    });
  }
  shots.sort((a, b) => a.start_ms - b.start_ms || a.id.localeCompare(b.id));
  const loose = layers
    .filter(([, n]) => sceneOf(n) === undefined)
    .map(([lid, n]) => element(lid, n))
    .sort(appearance);
  return {
    fps,
    frame_ms,
    frames: telemetry.frames,
    genre: film.genre ?? "",
    language: film.language ?? "",
    shots,
    loose,
    critiques,
  };
}

/** Every layer of the film: its shots' and the loose ones. */
export function layersOf(film: Film): readonly Element[] {
  return [...film.shots.flatMap((s) => s.elements), ...film.loose];
}
