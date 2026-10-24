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
