// Generated from the Rust types in crates/atelier-code (ADR 0016, ADR 0046). Do not edit;
// run scripts/check.sh types.

/**
 * A parameter value, named like the document's self-describing value (`spec/02` §4).
 * Lengths, ratios and angles are numbers rather than integers: a keyframed value lies between
 * its keyframes.
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Prop".
 */
export type Prop =
  | {
      text: string;
    }
  | {
      int: number;
    }
  | {
      bool: boolean;
    }
  | {
      enum: Id;
    }
  | {
      px: number;
    }
  | {
      milli: number;
    }
  | {
      mdeg: number;
    }
  | {
      time: Time;
    }
  | {
      token: TokenId;
    }
  | {
      asset: Id;
    }
  | {
      node: Id;
    }
  | {
      list: Prop[];
    };
/**
 * A node, constraint, motion, keyframe, asset, lock or property name; an enum value.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Id".
 */
export type Id = string;
/**
 * A time or time difference (`spec/01` §6.2): milliseconds or beats, never both.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Time".
 */
export type Time = Ms | Beats;
/**
 * `Id` parts joined by dots: `spring.smooth`.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "TokenId".
 */
export type TokenId = string;
/**
 * A motion's role.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Role".
 */
export type Role = "enter" | "exit" | "standard";
/**
 * A property's value; its channel decides which form is right.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "ChannelValue".
 *
 * This interface was referenced by `LogicOutput`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 */
export type ChannelValue = number | [number, number] | Drawing;
/**
 * A fill rule.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "FillRule".
 */
export type FillRule = "non_zero" | "even_odd";
/**
 * A path segment, in design pixels.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Seg".
 */
export type Seg =
  | {
      /**
       * @minItems 2
       * @maxItems 2
       */
      move: [number, number];
    }
  | {
      /**
       * @minItems 2
       * @maxItems 2
       */
      line: [number, number];
    }
  | {
      /**
       * @minItems 2
       * @maxItems 2
       */
      quad: [[number, number], [number, number]];
    }
  | {
      /**
       * @minItems 3
       * @maxItems 3
       */
      cubic: [[number, number], [number, number], [number, number]];
    }
  | "close";

/**
 * What a logic module is given at one frame.
 */
export interface LogicInput {
  /**
   * The design canvas.
   */
  canvas: Canvas;
  /**
   * The frame after the layer's last.
   */
  end: number;
  /**
   * The film's frame rate.
   */
  fps: Fps;
  /**
   * The frame, at the film's frame rate.
   */
  frame: number;
  /**
   * The layer's parameters at this frame; a keyframed one carries its interpolated value.
   */
  props: {
    [k: string]: Prop | undefined;
  };
  /**
   * The contract's seed parameter; absent when the contract has no randomness.
   */
  seed?: number;
  /**
   * The layer's motions at this frame, by slot.
   */
  slots: {
    [k: string]: SlotState | undefined;
  };
  /**
   * The layer's first frame.
   */
  start: number;
}
/**
 * The design canvas in design pixels; each side 16–16 384.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Canvas".
 */
export interface Canvas {
  /**
   * Height.
   */
  height_px: number;
  /**
   * Width.
   */
  width_px: number;
}
/**
 * A frame rate `num/den`, in lowest terms; `den` is 1 or 1001.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Fps".
 */
export interface Fps {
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
 * Milliseconds.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Ms".
 */
export interface Ms {
  /**
   * Milliseconds.
   */
  ms: number;
}
/**
 * A musical duration: `beats/div` beats.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Beats".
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
 * One motion at this frame.
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "SlotState".
 */
export interface SlotState {
  /**
   * The frame its curve reaches its end.
   */
  end: number;
  /**
   * The curve's progress: 0 before the motion, 1 after it; a spring may overshoot.
   */
  progress: number;
  /**
   * The motion's own parameters.
   */
  props: {
    [k: string]: Prop | undefined;
  };
  /**
   * Its role.
   */
  role: Role;
  /**
   * The motion's first frame.
   */
  start: number;
}
/**
 * Vector content the engine draws in its own vector node: filled paths in the layer's
 * coordinates, one ink.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Drawing".
 */
export interface Drawing {
  /**
   * The name of the layer's color-token parameter that fills the paths.
   */
  ink: Id;
  /**
   * The paths; their coverage is united.
   */
  paths: Path[];
}
/**
 * One filled path.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "Path".
 */
export interface Path {
  /**
   * How its inside is decided.
   */
  rule: FillRule;
  /**
   * Its segments; a contour starts with `move`.
   */
  segs: Seg[];
}
/**
 * What a logic module returns: a value for some of the properties its contract declares (the
 * slots' `animates` and `ambient`), each in its channel's form. A property left out does not
 * move.
 *
 * This interface was referenced by `LogicInput`'s JSON-Schema
 * via the `definition` "LogicOutput".
 */
export interface LogicOutput {
  [k: string]: ChannelValue | undefined;
}
