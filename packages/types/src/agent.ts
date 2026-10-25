// Generated from the Rust types in crates/atelier-perception (ADR 0016, ADR 0065). Do not edit;
// run scripts/check.sh types.

/**
 * Any agent output, self-describing: what the brain's structured output channel carries
 * and the root of the generated schema (ADR 0065). Each variant is one of the types above.
 */
export type AgentOutput =
  | {
      motion_spec: MotionSpec;
    }
  | {
      routes: Routes;
    }
  | {
      claim: Claim;
    }
  | {
      verdict: Verdict;
    }
  | {
      judge_view: JudgeView;
    }
  | {
      calibration_pair: CalibrationPair;
    }
  | {
      shot_list: ShotList;
    }
  | {
      look: Look;
    }
  | {
      swap_answer: SwapAnswer;
    }
  | {
      submission: Submission;
    };
/**
 * Where a token came from (`atelier.motion@1`, `document`); also an actor id.
 */
export type Source = string;
/**
 * A node, constraint, motion, keyframe, asset, lock or property name; an enum value.
 */
export type Id = string;
/**
 * The evidence behind a rule's threshold (FELSEFE, principle 3).
 */
export type Evidence = "standard" | "recommendation" | "house_rule";
/**
 * The unit of a [`Measure`].
 */
export type MeasureUnit = "ms" | "px" | "permille" | "mdeg" | "count";
/**
 * How serious a critique is (`docs/arastirma/01-…` §8, "Nasıl okunmalı").
 */
export type Level = "info" | "warning" | "error";
/**
 * The kinds of change a remedy proposes.
 */
export type Change =
  | "remove"
  | {
      set: JsonValue;
    }
  | {
      at_most: Time;
    }
  | {
      at_least: Time;
    }
  | {
      fixed_at_most: Time;
    }
  | {
      fixed_at_least: Time;
    }
  | {
      at_most_ms: number;
    }
  | {
      at_least_ms: number;
    }
  | {
      at_most_px: number;
    }
  | {
      at_least_px: number;
    }
  | {
      spring_at_most: number;
    }
  | {
      spring_at_least: number;
    }
  | {
      shorten_text: Shorten;
    };
/**
 * Any value of the document model: no null, integers only.
 */
export type JsonValue =
  | boolean
  | number
  | string
  | JsonValue[]
  | {
      [k: string]: JsonValue | undefined;
    };
/**
 * A time or time difference (`spec/01` §6.2): milliseconds or beats, never both.
 */
export type Time = Ms | Beats;
/**
 * A reason or description (`cause`, `intent`, `note`…): 1–500 scalar values, one line.
 */
export type Description = string;
/**
 * A curve family with its numbers; the analyzer's classification of a measured motion
 * (`docs/cozumler.md` Y1.2) or a plan's token (`spec/02` §7).
 */
export type CurveClass =
  | {
      spring: {
        /**
         * b, thousandths.
         */
        bounce_milli: number;
        /**
         * T, milliseconds.
         */
        duration_ms: number;
      };
    }
  | {
      bezier: {
        /**
         * First control point x.
         */
        x1_milli: number;
        /**
         * Second control point x.
         */
        x2_milli: number;
        /**
         * First control point y.
         */
        y1_milli: number;
        /**
         * Second control point y.
         */
        y2_milli: number;
      };
    }
  | {
      exp_in: {
        /**
         * τ, milliseconds.
         */
        tau_ms: number;
      };
    }
  | "linear"
  | "unclassified";
/**
 * The unit of a property value (`spec/02` §4).
 */
export type Unit = "px" | "permille" | "mdeg";
/**
 * Which role filled a [`MotionSpec`].
 */
export type SpecKind = "plan" | "measurement" | "critique";
/**
 * Which moment of an event.
 */
export type Edge = "start" | "end" | "peak";
/**
 * How a relation binds its offset.
 */
export type Bound = "exactly" | "at_least" | "at_most";
/**
 * A BLAKE3 content hash in lowercase hex.
 */
export type ContentHash = string;
/**
 * The director's typicality estimate for a route (ADR 0054 §1).
 */
export type Typicality = "low" | "mid" | "high";
/**
 * Where a claim comes from (ADR 0051 §6).
 */
export type ClaimOrigin = "script" | "correction";
/**
 * A rubric dimension (`docs/mimari.md` §3.5, ADR 0053 §4).
 */
export type Dimension =
  | "composition"
  | "typography"
  | "motion"
  | "brand"
  | "story"
  | "slop"
  | "brand_presence"
  | "visible_traces";
/**
 * Which clip a judge prefers; `a` and `b` are the pair's, whatever the order shown.
 */
export type Preference = "a" | "b" | "tie";
/**
 * The judge's side of a pairwise comparison (ADR 0053).
 */
export type Order = "ab" | "ba";
/**
 * Where a clip's frames come from.
 */
export type ClipSource =
  | {
      reference: {
        /**
         * Its id in `references/catalog.json`.
         */
        reference: string;
        /**
         * Its tier, copied so a pair can be read without the catalog.
         */
        tier: Tier;
      };
    }
  | {
      own: {
        /**
         * The document's state hash.
         */
        document: ContentHash;
        /**
         * The render's hash report (ADR 0050).
         */
        render: ContentHash;
      };
    };
/**
 * A reference's quality tier (`references/README.md`).
 */
export type Tier = "a" | "b" | "c";
/**
 * The kind of moment both clips of a pair show.
 */
export type Moment = "opening" | "logo_lockup" | "ui_demo" | "transition" | "closing";
/**
 * Where a calibration pair comes from (ADR 0053, first experiment).
 */
export type PairOrigin = "library" | "own";
/**
 * Whether a pair can be judged yet.
 */
export type PairStatus = "pending" | "ready";
/**
 * Feature films show the real interface; brand films show its metaphor.
 */
export type Genre = "feature" | "brand";
/**
 * An asset kind.
 */
export type AssetKind = "font" | "image" | "video" | "audio" | "vector" | "table";
/**
 * `Id` parts joined by dots: `spring.smooth`.
 */
export type TokenId = string;
/**
 * A token's value, copied into the document (`spec/02` §7).
 */
export type Token =
  | {
      /**
       * b, 0–999 thousandths.
       */
      bounce_milli: number;
      /**
       * T, 1–5000 ms.
       */
      duration_ms: number;
      kind: "spring";
      /**
       * Where it was copied from.
       */
      source: Source;
    }
  | {
      kind: "bezier";
      /**
       * Longest allowed duration; ≤ 10 000.
       */
      max_ms: number;
      /**
       * Shortest allowed duration; 1 ≤ min ≤ max.
       */
      min_ms: number;
      /**
       * Where it was copied from.
       */
      source: Source;
      /**
       * 0–1000.
       */
      x1_milli: number;
      /**
       * 0–1000.
       */
      x2_milli: number;
      /**
       * −1000–2000.
       */
      y1_milli: number;
      /**
       * −1000–2000.
       */
      y2_milli: number;
    }
  | {
      kind: "exp_in";
      /**
       * Longest allowed duration.
       */
      max_ms: number;
      /**
       * Shortest allowed duration.
       */
      min_ms: number;
      /**
       * Where it was copied from.
       */
      source: Source;
      /**
       * τ, 1–5000 ms.
       */
      tau_ms: number;
    }
  | {
      kind: "linear";
      /**
       * Longest allowed duration.
       */
      max_ms: number;
      /**
       * Shortest allowed duration.
       */
      min_ms: number;
      /**
       * Where it was copied from.
       */
      source: Source;
    }
  | {
      kind: "color";
      /**
       * Where it was copied from.
       */
      source: Source;
      /**
       * The color.
       */
      srgb: Srgb;
    }
  | {
      kind: "palette";
      /**
       * Where it was copied from.
       */
      source: Source;
      /**
       * 1–16 colors, in order.
       */
      srgb: Srgb[];
    }
  | {
      /**
       * A `font` asset.
       */
      font: Id;
      kind: "type";
      /**
       * Thousandths, 500–3000.
       */
      line_height_milli: number;
      /**
       * 1–2000.
       */
      size_px: number;
      /**
       * Where it was copied from.
       */
      source: Source;
      /**
       * Thousandths of an em, −200–200.
       */
      tracking_milli_em: number;
      /**
       * The `wght` axis value, 1–1000.
       */
      weight: number;
    };
/**
 * An sRGB color: `#rrggbb`, lowercase.
 */
export type Srgb = string;

/**
 * The motion spec: one shot's motion as plan, measurement or critique, in one schema
 * (`docs/mimari.md` §3.5). A plan lists the events and relations the director wants; a
 * measurement lists the events and relations the analyzer found; a critique lists critiques.
 * Each kind may fill every part: a measurement can carry the linter's critiques, a plan can
 * carry the director's own warnings.
 */
export interface MotionSpec {
  /**
   * Who wrote it, in the actor grammar: `director@3`, `critic@1`, `atelier-perception@0`
   * (`spec/04` §1). The judge never sees this field (ADR 0053 §2): [`JudgeView`].
   */
  by: Source;
  /**
   * Critiques: time, element, measure, suggestion (FELSEFE, principle 10).
   */
  critiques: Critique[];
  /**
   * Motions of one property of one element, in start order.
   */
  events: MotionEvent[];
  /**
   * Who filled it: plan, measurement or critique.
   */
  kind: SpecKind;
  /**
   * Timing relations between event edges: "the title enters 120 ms after the card".
   */
  relations: Relation[];
  /**
   * The shot.
   */
  shot: Id;
}
/**
 * One critique: time, element, measure, suggestion (FELSEFE, principle 10). "0:12.4'te
 * başlık ile kart aynı karede giriyor; kartı 120 ms geciktir."
 */
export interface Critique {
  /**
   * Which layers.
   */
  elements: Id[];
  /**
   * When it ends.
   */
  end_ms: Rational;
  /**
   * The rule's evidence.
   */
  evidence: Evidence;
  /**
   * What the plan or the rule expected, when there is a number to expect.
   */
  expected?: Measure;
  /**
   * How serious.
   */
  level: Level;
  /**
   * What was measured.
   */
  measured: Measure;
  /**
   * The rule.
   */
  rule: string;
  /**
   * When it starts, film milliseconds.
   */
  start_ms: Rational;
  /**
   * What to do.
   */
  suggestion: Suggestion;
}
/**
 * An exact time in milliseconds, in lowest terms; `den ≥ 1` (`spec/01` §6.3).
 */
export interface Rational {
  /**
   * Denominator.
   */
  den: number;
  /**
   * Numerator.
   */
  num: number;
}
/**
 * A measured quantity.
 */
export interface Measure {
  /**
   * Its unit.
   */
  unit: MeasureUnit;
  /**
   * The value, exact.
   */
  value: Rational;
  /**
   * What was measured: `offset`, `simultaneous_starts`, `bounce`, `hold`…
   */
  what: Id;
}
/**
 * What to do about a critique.
 */
export interface Suggestion {
  /**
   * The same as a single document change, when the critic can name the path (ADR 0027).
   */
  fix?: Fix;
  /**
   * The suggestion, for people and agents.
   */
  text: Description;
}
/**
 * One change to the document.
 */
export interface Fix {
  /**
   * The change.
   */
  change: Change;
  /**
   * The place it changes (`spec/04` §3).
   */
  path: string;
}
/**
 * Milliseconds.
 */
export interface Ms {
  /**
   * Milliseconds.
   */
  ms: number;
}
/**
 * A musical duration: `beats/div` beats.
 */
export interface Beats {
  /**
   * Numerator, |n| ≤ 10 000.
   */
  beats: number;
  /**
   * Denominator: 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48 or 64.
   */
  div: number;
}
/**
 * How much shorter a text must be.
 */
export interface Shorten {
  /**
   * At least this many Unicode scalar values fewer.
   */
  by: number;
  /**
   * So at most this many.
   */
  to_at_most: number;
}
/**
 * One motion: one property of one element over a window.
 */
export interface MotionEvent {
  /**
   * The motion's `because`; a plan carries it, a measurement does not (`HRK-20`).
   */
  cause?: Description;
  /**
   * The curve: the token's numbers in a plan, the classification in a measurement.
   */
  curve: CurveClass;
  /**
   * The layer.
   */
  element: Id;
  /**
   * When it ends.
   */
  end_ms: Rational;
  /**
   * The value at the start, in `unit`.
   */
  from: number;
  /**
   * When the speed peaks, if the curve has a peak inside the window.
   */
  peak_ms?: Rational;
  /**
   * The property, by the document's name: `x`, `y`, `scale`, `opacity`…
   */
  property: Id;
  /**
   * When it starts, film milliseconds.
   */
  start_ms: Rational;
  /**
   * The value at the end, in `unit`.
   */
  to: number;
  /**
   * The unit of `from` and `to`.
   */
  unit: Unit;
}
/**
 * A timing relation: `a` happens `offset_ms` after `b`, bound as `bound` says.
 */
export interface Relation {
  /**
   * The later edge.
   */
  a: EventEdge;
  /**
   * The earlier edge.
   */
  b: EventEdge;
  /**
   * How the offset binds.
   */
  bound: Bound;
  /**
   * `a − b`, milliseconds; negative when `a` comes first.
   */
  offset_ms: Rational;
}
/**
 * One edge of an event, for relations and claims.
 */
export interface EventEdge {
  /**
   * Which edge.
   */
  edge: Edge;
  /**
   * The layer.
   */
  element: Id;
  /**
   * The property; absent means the element's first start or last end over all its events.
   */
  property?: Id;
}
/**
 * The director's routes for one brief (ADR 0054 §1): three, at least one `low`.
 */
export interface Routes {
  /**
   * The brief's content hash, so the routes are tied to the words they answer.
   */
  brief: ContentHash;
  /**
   * The routes.
   */
  routes: Route[];
}
/**
 * One creative route.
 */
export interface Route {
  /**
   * Its id, unique in the set.
   */
  id: Id;
  /**
   * The visual metaphor or the narrative angle.
   */
  metaphor: Description;
  /**
   * "The user does X, the product changes Y, Z happens" (FELSEFE, principle 11).
   */
  narrative_contract: Description;
  /**
   * The premise in one line.
   */
  premise: Description;
  /**
   * The director's own estimate.
   */
  typicality: Typicality;
  /**
   * Why this route fits the brief.
   */
  why: Description;
}
/**
 * A claim: a relation the film must keep, with its reason. The editor writes one beside
 * every patch (`docs/cozumler.md` Y9.5); the same correction is never asked twice.
 */
export interface Claim {
  /**
   * Why.
   */
  because: Description;
  /**
   * Its id.
   */
  id: Id;
  /**
   * Where it comes from.
   */
  origin: ClaimOrigin;
  /**
   * What must hold.
   */
  relation: Relation;
  /**
   * The shot it reads.
   */
  shot: Id;
}
/**
 * One judge's verdict on one pair in one order.
 */
export interface Verdict {
  /**
   * The judge, in the actor grammar: `judge@1`.
   */
  by: Source;
  /**
   * Per dimension.
   */
  dimensions: DimensionVerdict[];
  /**
   * The model that judged, so the cross-family rule can be checked: `claude-opus-5-5`.
   */
  model: Source;
  /**
   * The order the clips were shown in.
   */
  order: Order;
  /**
   * The pair.
   */
  pair: Id;
  /**
   * The overall preference.
   */
  preferred: Preference;
}
/**
 * The judge's reading of one dimension.
 */
export interface DimensionVerdict {
  /**
   * The anchor the judge compared against, when the rubric has one for this dimension.
   */
  anchor?: AnchorFrame;
  /**
   * Why, as a critique: time, element, measure, suggestion. A verdict without one does
   * not count (ADR 0053 §4).
   */
  because: Critique;
  /**
   * The dimension.
   */
  dimension: Dimension;
  /**
   * Which clip is better on it.
   */
  preferred: Preference;
}
/**
 * A frame of a reference the rubric anchors a dimension to: "motion 5/5 = 0001 at 6.0 s".
 */
export interface AnchorFrame {
  /**
   * The frame's time in the reference, milliseconds.
   */
  at_ms: number;
  /**
   * The reference's id in `references/catalog.json`.
   */
  reference: string;
}
/**
 * What a judge sees of a pair: the brief and two clips in the order asked, called first
 * and second so the view says nothing about which is the pair's `a` (ADR 0053 §1–§2).
 */
export interface JudgeView {
  /**
   * What both clips try to do.
   */
  brief: Description;
  /**
   * Shown first.
   */
  first: ClipView;
  /**
   * The order shown.
   */
  order: Order;
  /**
   * The pair.
   */
  pair: Id;
  /**
   * Shown second.
   */
  second: ClipView;
}
/**
 * What a judge sees of one clip (ADR 0053 §2): the render, the telemetry, nothing of the
 * author. The type has no field for a script, a prompt or a rationale, so blinding is a
 * matter of construction, not of care.
 */
export interface ClipView {
  /**
   * The clip's content hash.
   */
  clip: ContentHash;
  /**
   * The contact sheet's content hash.
   */
  contact_sheet: ContentHash;
  /**
   * The measured motion spec of the clip; never a plan or a critique.
   */
  telemetry: MotionSpec;
}
/**
 * One pair of the calibration set (ADR 0053, first experiment): 50 pairs, 20 from the
 * library and 30 of our own, each judged in both orders by two judge setups and ranked by
 * a human panel.
 */
export interface CalibrationPair {
  /**
   * The first clip.
   */
  a: Clip;
  /**
   * The second clip.
   */
  b: Clip;
  /**
   * What both clips try to do; what the judge reads beside the frames.
   */
  brief?: Description;
  /**
   * The human panel's preference, once ranked.
   */
  human?: Preference;
  /**
   * Its id.
   */
  id: Id;
  /**
   * The kind of moment both clips show.
   */
  moment: Moment;
  /**
   * Where it comes from.
   */
  origin: PairOrigin;
  /**
   * Whether it can be shown.
   */
  status: PairStatus;
}
/**
 * A clip: a window of a source.
 */
export interface Clip {
  /**
   * The window's end.
   */
  end_ms: number;
  /**
   * Where the frames come from.
   */
  source: ClipSource;
  /**
   * The window's start in the source, milliseconds.
   */
  start_ms: number;
}
/**
 * The director's shot list for the chosen route (`roles/director.md`, Output 2–3): the film's
 * contract and genre, and per shot what it says, what it proves, what the eye follows, how
 * long it lasts, its copy, how it is bonded to the shot before and its plan. The motion
 * designer copies the words verbatim and names its layers by the plan's elements.
 */
export interface ShotList {
  /**
   * A feature film shows the real interface; a brand film shows a metaphor.
   */
  genre: Genre;
  /**
   * "The user does X, the product changes Y, Z happens", in the film's language.
   */
  narrative_contract: Description;
  /**
   * The chosen route.
   */
  route: Id;
  /**
   * The shots, in order.
   */
  shots: ShotPlan[];
}
/**
 * One shot of a [`ShotList`].
 */
export interface ShotPlan {
  /**
   * How the shot is joined to the one before: a persistent element, a match cut or a
   * camera move (`SRK-01`); absent for the first shot only.
   */
  bond_in?: Description;
  /**
   * The copy, one entry per card: at most five words each (`TYP-14`).
   */
  copy: Description[];
  /**
   * How long, normally in beats.
   */
  duration: Time;
  /**
   * The layer the eye follows (FELSEFE, principle 4).
   */
  focus: Id;
  /**
   * The shot's node id in the document.
   */
  id: Id;
  /**
   * What the shot is for, in the film's language.
   */
  intent: Description;
  /**
   * The relations and events the shot must show; the analyzer measures against it.
   */
  plan: MotionSpec;
  /**
   * What only this product does here; it must not survive the product swap (ADR 0054 §2).
   */
  product_truth: Description;
}
/**
 * The art director's look (`roles/art-director.md`, Output 1–2): the tokens every script
 * declares, the library curves the brand moves on, the assets the tokens need and the brand's
 * motion identity as ranges and behaviours.
 */
export interface Look {
  /**
   * The assets the tokens use, by id: fonts with their licence, the logo.
   */
  assets: LookAsset[];
  /**
   * The library curves this brand uses, by name (`spring.smooth`); a script copies them with
   * `f.lib` (ADR 0058 §2).
   */
  curves: TokenId[];
  /**
   * How this brand moves (`docs/cozumler.md` Y13.2).
   */
  identity: Identity;
  /**
   * Colours, palettes and type styles by the document's names (`color.paper`), each with
   * the reason it is this brand's. Never a curve: curves come from the library.
   */
  tokens: LookToken[];
}
/**
 * One asset of a [`Look`].
 */
export interface LookAsset {
  /**
   * Its kind and note; no hash until the file is provided.
   */
  asset: Asset;
  /**
   * The document's id for it.
   */
  id: Id;
}
/**
 * An asset slot (`spec/02` §8).
 */
export interface Asset {
  /**
   * The content's BLAKE3 hash; absent while the asset is asked for but not provided.
   */
  hash?: ContentHash;
  /**
   * What it is.
   */
  kind: AssetKind;
  /**
   * What it is and where it came from.
   */
  note: Description;
}
/**
 * A brand's motion identity: every field a range or a behaviour rule, never a single value,
 * so two films of the brand can differ and still be hers (`roles/art-director.md`).
 */
export interface Identity {
  /**
   * The range of the breath before a section change (`SES-10`).
   */
  breath_ms: Span;
  /**
   * How colour behaves.
   */
  color: Description;
  /**
   * How cut density behaves over the film.
   */
  cut_density: Description;
  /**
   * The motifs, each with when it leads, supports or vanishes (`MRK-03`).
   */
  motifs: Description[];
  /**
   * The motion personality in one line, derived from the logo, the product and the voice.
   */
  personality: Description;
  /**
   * The range of shot lengths.
   */
  shot_ms: Span;
  /**
   * The signature transition, derived from the brand's own material.
   */
  signature_transition: Description;
  /**
   * How the brand sounds; carried to the sound designer (A5).
   */
  sound: Description;
  /**
   * How type behaves.
   */
  typography: Description;
}
/**
 * A closed range of milliseconds.
 */
export interface Span {
  /**
   * The longest; at least `min_ms`.
   */
  max_ms: number;
  /**
   * The shortest.
   */
  min_ms: number;
}
/**
 * One token of a [`Look`].
 */
export interface LookToken {
  /**
   * Why it is this brand's, in the film's language.
   */
  because: Description;
  /**
   * The document's name for it.
   */
  name: TokenId;
  /**
   * The token, source `document` until the brand package carries it.
   */
  token: Token;
}
/**
 * The blind answer of the product-swap gate (ADR 0054 §2): with another product's name in
 * the sentence, is it still true? Yes rejects the shot.
 */
export interface SwapAnswer {
  /**
   * Why, in one line.
   */
  because: Description;
  /**
   * Whether the sentence is still true of the other product.
   */
  still_true: boolean;
}
/**
 * The motion designer's output (`roles/motion-designer.md`, Output): the script and the claims
 * beside it. The script is TypeScript text; the brain compiles it (ADR 0051 §3).
 */
export interface Submission {
  /**
   * The relations the film must keep, each with its reason (ADR 0051 §6).
   */
  claims: Claim[];
  /**
   * The script: `export default script((f) => { … })`.
   */
  script: string;
}
