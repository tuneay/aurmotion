// Generated from the Rust types in crates/atelier-doc (ADR 0016). Do not edit;
// run scripts/check.sh types.

/**
 * A BLAKE3 content hash in lowercase hex.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "ContentHash".
 */
export type ContentHash = string;
/**
 * An asset kind.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "AssetKind".
 */
export type AssetKind = "font" | "image" | "video" | "audio" | "vector" | "table";
/**
 * A reason or description (`cause`, `intent`, `note`…): 1–500 scalar values, one line.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Description".
 */
export type Description = string;
/**
 * An explicit constraint (`spec/03` §3).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Constraint".
 */
export type Constraint =
  | {
      /**
       * Why.
       */
      cause: Description;
      /**
       * The earlier anchor.
       */
      from: Anchor;
      kind: "order";
      /**
       * The least gap; may be negative (an upper bound).
       */
      min_gap: Time;
      /**
       * The later anchor.
       */
      to: Anchor;
    }
  | {
      /**
       * Why.
       */
      cause: Description;
      /**
       * The fixed difference; negative is an overlap.
       */
      delta: Time;
      /**
       * The reference anchor.
       */
      from: Anchor;
      kind: "offset";
      /**
       * The placed anchor.
       */
      to: Anchor;
    }
  | {
      /**
       * The anchor that snaps.
       */
      anchor: Anchor;
      /**
       * Why.
       */
      cause: Description;
      /**
       * Beats or bars.
       */
      grid: Grid;
      kind: "snap";
      /**
       * Added to the grid point; negative cuts just before the beat.
       */
      shift: Time;
    }
  | {
      /**
       * The pinned anchor.
       */
      anchor: Anchor;
      /**
       * Milliseconds from the film's start, 0–3 600 000.
       */
      at_ms: number;
      /**
       * Why.
       */
      cause: Description;
      kind: "pin";
    }
  | {
      /**
       * Why.
       */
      cause: Description;
      /**
       * The fixed difference in design pixels, |n| ≤ 65 536.
       */
      delta_px: number;
      /**
       * The reference: a canvas line or a position.
       */
      from: SpaceAnchor;
      kind: "align";
      /**
       * The placed position; its parameter no longer counts.
       */
      to: SpaceAnchor;
    }
  | {
      /**
       * Why.
       */
      cause: Description;
      /**
       * The earlier position or line.
       */
      from: SpaceAnchor;
      kind: "gap";
      /**
       * The least difference in design pixels, |n| ≤ 65 536; negative is an upper bound.
       */
      min_px: number;
      /**
       * The later position or line.
       */
      to: SpaceAnchor;
    };
/**
 * An instant the solver computes: `title.enter.end`, `film.start` (`spec/03` §1).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Anchor".
 */
export type Anchor = string;
/**
 * A time or time difference (`spec/01` §6.2): milliseconds or beats, never both.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Time".
 */
export type Time = Ms | Beats;
/**
 * A snap grid.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Grid".
 */
export type Grid = "beat" | "bar";
/**
 * A position or a canvas line on one axis: `title.x`, `film.safe_left` (`spec/03` §10.1).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "SpaceAnchor".
 */
export type SpaceAnchor = string;
/**
 * A place in the state: 1–6 `/`-separated `TokenId` parts (`spec/04` §3).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Path".
 */
export type Path = string;
/**
 * A node of the tree (`spec/02` §1).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Node".
 */
export type Node =
  | {
      /**
       * How the children are laid out in time.
       */
      arrange: Arrange;
      /**
       * The canvas ground: a color token.
       */
      background: TokenId;
      /**
       * The film's camera (schema 3); without it, the frame is the canvas.
       */
      camera?: Camera;
      /**
       * The design canvas.
       */
      canvas: Canvas;
      /**
       * The master frame rate.
       */
      fps: Fps;
      /**
       * Feature film or brand film.
       */
      genre: Genre;
      /**
       * Film-wide grain (schema 2); without it, no grain.
       */
      grain?: Grain;
      kind: "film";
      /**
       * The language the film's text is set in (`spec/02` §1.1).
       */
      language: Language;
      /**
       * "The user does X, the product changes Y, Z happens."
       */
      narrative_contract: Description;
      /**
       * The shutter (schema 2); without it, the shutter is closed: no motion blur.
       */
      shutter?: Shutter;
      /**
       * The beat grid; without it, beat durations and `snap` are not allowed.
       */
      tempo?: Tempo;
      /**
       * `hug` or `fixed`.
       */
      timing: Timing;
    }
  | {
      /**
       * How the children are laid out in time.
       */
      arrange: Arrange;
      /**
       * Why the shot exists.
       */
      intent: Description;
      kind: "scene";
      /**
       * Sibling order.
       */
      order: Order;
      /**
       * `film` or a group; no ancestor is a scene.
       */
      parent: Id;
      /**
       * The product truth the shot shows.
       */
      product_truth: Description;
      /**
       * The time size.
       */
      timing: Timing;
      /**
       * The transition from the previous sibling.
       */
      transition_in?: Transition;
      /**
       * The interface source asset of a shot that shows an interface.
       */
      ui_source?: Id;
    }
  | {
      /**
       * How the children are laid out in time.
       */
      arrange: Arrange;
      kind: "group";
      /**
       * Sibling order.
       */
      order: Order;
      /**
       * `film`, a scene or a group.
       */
      parent: Id;
      /**
       * The time size.
       */
      timing: Timing;
    }
  | {
      /**
       * How far behind the design plane it sits, in thousandths of the camera's distance at
       * rest (schema 3); without it, on the design plane. Only the film's camera reads it.
       */
      depth_milli?: number;
      /**
       * Hand-pinned keyframes.
       */
      keyframes: {
        [k: string]: Keyframe | undefined;
      };
      kind: "layer";
      /**
       * Motion intents, keyed by the primitive's motion slot.
       */
      motions: {
        [k: string]: Motion | undefined;
      };
      /**
       * Sibling order.
       */
      order: Order;
      /**
       * `film`, a scene or a group.
       */
      parent: Id;
      /**
       * The primitive's parameters.
       */
      props: {
        [k: string]: PropValue | undefined;
      };
      /**
       * Whether the text is read, texture, or there is none.
       */
      text_role: TextRole;
      /**
       * The time size.
       */
      timing: Timing;
      /**
       * The primitive at an immutable version.
       */
      use: PrimitiveRef;
    };
/**
 * How a container lays out its children in time.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Arrange".
 */
export type Arrange = "sequence" | "parallel";
/**
 * `Id` parts joined by dots: `spring.smooth`.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "TokenId".
 */
export type TokenId = string;
/**
 * A node, constraint, motion, keyframe, asset, lock or property name; an enum value.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Id".
 */
export type Id = string;
/**
 * What a camera keyframe frames.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "CameraProperty".
 */
export type CameraProperty = "x" | "y" | "zoom";
/**
 * The values a keyframe may hold (`spec/02` §6).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "KeyframeValue".
 */
export type KeyframeValue =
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
      token: TokenId;
    };
/**
 * Feature films show the real interface; brand films show its metaphor.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Genre".
 */
export type Genre = "feature" | "brand";
/**
 * The language text is set in: BCP 47 language, optional script and region (`tr`,
 * `en-US`). Shaping reads it (`locl`); so will casing and line breaking.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Language".
 */
export type Language = string;
/**
 * The time size: "Auto Layout for time" (`spec/02` §2).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Timing".
 */
export type Timing =
  | {
      mode: "hug";
    }
  | {
      mode: "fill";
    }
  | {
      /**
       * The duration, ≥ 0.
       */
      duration: Time;
      mode: "fixed";
    };
/**
 * A fractional index; siblings sort by its bytes.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Order".
 */
export type Order = string;
/**
 * What ties two shots together (FELSEFE principle 5).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Bond".
 */
export type Bond = "persistent_element" | "match_cut" | "camera_move" | "none";
/**
 * A self-describing value: one key, the key names the type (`spec/02` §4).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "PropValue".
 */
export type PropValue =
  | {
      text: Text;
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
      list: PropValue[];
    };
/**
 * User-visible text (`{"text": …}`): 1–500 scalar values, line breaks allowed.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Text".
 */
export type Text = string;
/**
 * A motion's role.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Role".
 */
export type Role = "enter" | "exit" | "standard";
/**
 * What a layer's text is for (TYP-01).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "TextRole".
 */
export type TextRole = "read" | "texture" | "none";
/**
 * A primitive at an immutable version: `text@1`.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "PrimitiveRef".
 */
export type PrimitiveRef = string;
/**
 * A token's value, copied into the document (`spec/02` §7).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^(?=.{1,64}$)[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Token".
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
 * Where a token came from (`atelier.motion@1`, `document`); also an actor id.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Source".
 */
export type Source = string;
/**
 * An sRGB color: `#rrggbb`, lowercase.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Srgb".
 */
export type Srgb = string;
/**
 * The kinds of actor (`spec/04` §1).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "ActorKind".
 */
export type ActorKind = "user" | "agent" | "system";
/**
 * One structural change (`spec/04` §2).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Op".
 */
export type Op =
  | {
      payload: InsertNode;
      type: "insert_node";
    }
  | {
      payload: RemoveNode;
      type: "remove_node";
    }
  | {
      payload: MoveNode;
      type: "move_node";
    }
  | {
      payload: Set;
      type: "set";
    }
  | {
      payload: Unset;
      type: "unset";
    }
  | {
      payload: Batch;
      type: "batch";
    }
  | {
      payload: MigrateSchema;
      type: "migrate_schema";
    };
/**
 * Any value of the document model: no null, integers only.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "JsonValue".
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
 * One cell: text in a text column, an integer in a number column.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Cell".
 */
export type Cell = Text | number;
/**
 * The kinds of change a remedy proposes.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Change".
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
 * Every rejection code of the specification. The serialized name is the spec's name.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Code".
 */
export type Code =
  | "syntax"
  | "wrong_type"
  | "duplicate_key"
  | "unknown_field"
  | "missing_field"
  | "null"
  | "not_integer"
  | "int_range"
  | "not_nfc"
  | "forbidden_char"
  | "syntax_id"
  | "not_reduced"
  | "not_canonical"
  | "schema_version"
  | "root"
  | "tree_cycle"
  | "kind_parent"
  | "duplicate_order"
  | "fill_not_allowed"
  | "transition_position"
  | "via_scope"
  | "dangling_reference"
  | "unknown_primitive"
  | "unknown_slot"
  | "prop_schema"
  | "role_duplicate"
  | "duration_rule"
  | "duration_range"
  | "keyframe_curve"
  | "tempo_missing"
  | "range"
  | "reading_window"
  | "space_axis"
  | "space_keyframed"
  | "space_placement"
  | "locked"
  | "actor_not_allowed"
  | "duplicate_id"
  | "not_found"
  | "root_immutable"
  | "unwritable_path"
  | "required_field"
  | "batch_shape"
  | "infeasible"
  | "snap_blocked"
  | "keyframe_collision"
  | "keyframe_outside_span"
  | "keyframe_order"
  | "time_range"
  | "space_infeasible"
  | "space_range";
/**
 * A column: its name and the kind of its cells.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Column".
 */
export type Column =
  | {
      /**
       * The name primitives refer to.
       */
      id: Id;
      kind: "text";
    }
  | {
      /**
       * The name primitives refer to.
       */
      id: Id;
      kind: "number";
      /**
       * Decimal places, 0–9: with `scale` 1, the cell `125` is 12.5.
       */
      scale: number;
    };
/**
 * Why the constraints cannot all hold.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "ConflictCode".
 */
export type ConflictCode = "infeasible" | "snap_blocked";
/**
 * A record as a client sends it: the envelope without `seq` (`spec/04` §1).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Proposal".
 */
export type Proposal =
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: InsertNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "insert_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: RemoveNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "remove_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: MoveNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "move_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Set;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "set";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Unset;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "unset";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Batch;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "batch";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: MigrateSchema;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      type: "migrate_schema";
    };
/**
 * A UUID, lowercase 8-4-4-4-12.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Uuid".
 */
export type Uuid = string;
/**
 * A row of the log: a proposal the server accepted, with its `seq`.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Record".
 */
export type Record =
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: InsertNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "insert_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: RemoveNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "remove_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: MoveNode;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "move_node";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Set;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "set";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Unset;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "unset";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: Batch;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "batch";
    }
  | {
      /**
       * Who.
       */
      actor: Actor;
      /**
       * Which branch.
       */
      branch_id: Uuid;
      /**
       * Which document.
       */
      document_id: Uuid;
      /**
       * When, for ordering offline records.
       */
      hlc: Hlc;
      /**
       * Client-made; makes a second delivery a no-op.
       */
      op_id: Uuid;
      /**
       * The last `seq` the client had seen.
       */
      parent_seq: number;
      payload: MigrateSchema;
      /**
       * The schema version the record was written in.
       */
      schema_ver: number;
      /**
       * The server's order, from 1, without gaps.
       */
      seq: number;
      type: "migrate_schema";
    };
/**
 * The format marker; one value today.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "TableFormat".
 */
export type TableFormat = "atelier.table@1";

/**
 * The root record (`spec/02` §0).
 */
export interface Document {
  /**
   * Asset slots and content hashes.
   */
  assets: {
    [k: string]: Asset | undefined;
  };
  /**
   * Explicit constraints.
   */
  constraints: {
    [k: string]: Constraint | undefined;
  };
  /**
   * "Do not touch" locks.
   */
  locks: {
    [k: string]: Lock | undefined;
  };
  /**
   * Nodes, flat; the tree is built by `parent`.
   */
  nodes: {
    [k: string]: Node | undefined;
  };
  /**
   * Schema version: `1`, `2` or `3`.
   */
  schema: number;
  /**
   * The values of every token the document uses.
   */
  tokens: {
    [k: string]: Token | undefined;
  };
}
/**
 * An asset slot (`spec/02` §8).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Asset".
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
 * Milliseconds.
 *
 * This interface was referenced by `Document`'s JSON-Schema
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
 * This interface was referenced by `Document`'s JSON-Schema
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
 * "Do not touch", for agents (`spec/02` §9, `spec/04` §5).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Lock".
 */
export interface Lock {
  /**
   * Why it is locked.
   */
  cause: Description;
  /**
   * The locked path or path prefix.
   */
  path: Path;
}
/**
 * The film's camera (`spec/02` §1.1, schema 3): its framing over the film, hand-pinned like a
 * layer's properties. A property without keyframes rests: the frame's center on the canvas's,
 * zoom 1.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Camera".
 */
export interface Camera {
  /**
   * Keyframes on `x`, `y` and `zoom`; a cut is one without `from` after another on its
   * property.
   */
  keyframes: {
    [k: string]: CameraKeyframe | undefined;
  };
}
/**
 * A keyframe of the film's camera (`spec/02` §1.1): a layer keyframe's fields on one of the
 * camera's three properties.
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "CameraKeyframe".
 */
export interface CameraKeyframe {
  /**
   * The instant: an anchor plus an offset.
   */
  at: KeyframeAt;
  /**
   * The curve from `from`; required with `from`, forbidden without; never a spring.
   */
  curve?: TokenId;
  /**
   * The previous keyframe of the same property, if the framing travels from it.
   */
  from?: Id;
  /**
   * What it frames.
   */
  property: CameraProperty;
  /**
   * `px` for `x` and `y`, `milli` for `zoom`.
   */
  value: KeyframeValue;
}
/**
 * A keyframe's instant.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "KeyframeAt".
 */
export interface KeyframeAt {
  /**
   * The anchor it rides on.
   */
  anchor: Anchor;
  /**
   * The offset from the anchor.
   */
  offset: Time;
}
/**
 * The design canvas in design pixels; each side 16–16 384.
 *
 * This interface was referenced by `Document`'s JSON-Schema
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
 * This interface was referenced by `Document`'s JSON-Schema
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
 * Film-wide grain (`spec/02` §1.1, schema 2). The grain model's measured constants are the
 * engine's (ADR 0049); the document holds the film's strength and seed.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Grain".
 */
export interface Grain {
  /**
   * The seed, 0–4 294 967 295; with the frame number, the grain's only randomness.
   */
  seed: number;
  /**
   * σ at mid grey in thousandths of an 8-bit code, 1–3 800.
   */
  sigma_milli: number;
}
/**
 * The shutter (`spec/02` §1.1, schema 2): open for `angle / 360°` of a frame, centered on the
 * frame's instant (ADR 0070).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Shutter".
 */
export interface Shutter {
  /**
   * The angle in thousandths of a degree, 1–360 000; 180° is 180 000.
   */
  angle_mdeg: number;
}
/**
 * The beat grid (`spec/02` §1.1, `spec/03` §5).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Tempo".
 */
export interface Tempo {
  /**
   * Beats in a bar, 1–16.
   */
  beats_per_bar: number;
  /**
   * Thousandths of a BPM, 20 000–400 000.
   */
  bpm_milli: number;
  /**
   * The film time of a downbeat, |n| ≤ 3 600 000.
   */
  origin_ms: number;
}
/**
 * The transition into a scene from its previous sibling (`spec/02` §3).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Transition".
 */
export interface Transition {
  /**
   * The kind of bond.
   */
  bond: Bond;
  /**
   * Why this transition.
   */
  cause: Description;
  /**
   * Overlap with the previous sibling, ≥ 0; `{"ms": 0}` is a hard cut.
   */
  overlap: Time;
  /**
   * The element that carries the bond, a descendant of this scene; absent iff `none`.
   */
  via?: Id;
}
/**
 * A hand-pinned keyframe (`spec/02` §6).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Keyframe".
 */
export interface Keyframe {
  /**
   * The instant: an anchor plus an offset.
   */
  at: KeyframeAt;
  /**
   * The curve from `from`; required with `from`, forbidden without; never a spring.
   */
  curve?: TokenId;
  /**
   * The previous keyframe of the same property, if the value travels from it.
   */
  from?: Id;
  /**
   * An animatable parameter of the primitive.
   */
  property: Id;
  /**
   * The value.
   */
  value: KeyframeValue;
}
/**
 * A motion intent (`spec/02` §5).
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^[a-z][a-z0-9_]{0,63}$".
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Motion".
 */
export interface Motion {
  /**
   * Why this motion.
   */
  cause: Description;
  /**
   * The motion's only curve source: a spring, bezier, `exp_in` or linear token.
   */
  curve: TokenId;
  /**
   * Forbidden for a spring (its duration is T); required otherwise.
   */
  duration?: Time;
  /**
   * The primitive's parameters for this slot.
   */
  props: {
    [k: string]: PropValue | undefined;
  };
  /**
   * Enter, exit or in place.
   */
  role: Role;
}
/**
 * Who wrote a record.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Actor".
 */
export interface Actor {
  /**
   * A user id, or `role@directive_version` for an agent.
   */
  id: Source;
  /**
   * User, agent or system.
   */
  kind: ActorKind;
}
/**
 * `batch` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Batch".
 */
export interface Batch {
  /**
   * Two or more operations; no batch and no `migrate_schema` inside.
   */
  ops: Op[];
}
/**
 * `insert_node` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "InsertNode".
 */
export interface InsertNode {
  /**
   * The new node's id.
   */
  id: Id;
  /**
   * The complete node, `parent` and `order` included.
   */
  node: Node;
}
/**
 * `remove_node` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "RemoveNode".
 */
export interface RemoveNode {
  /**
   * The node to remove; absent is a no-op.
   */
  id: Id;
}
/**
 * `move_node` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "MoveNode".
 */
export interface MoveNode {
  /**
   * The node to move.
   */
  id: Id;
  /**
   * The new sibling order.
   */
  order: Order;
  /**
   * The new parent.
   */
  parent: Id;
}
/**
 * `set` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Set".
 */
export interface Set {
  /**
   * A writable path.
   */
  path: Path;
  /**
   * The value, written whole.
   */
  value: JsonValue;
}
/**
 * `unset` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Unset".
 */
export interface Unset {
  /**
   * An optional field or a map entry.
   */
  path: Path;
}
/**
 * `migrate_schema` payload.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "MigrateSchema".
 */
export interface MigrateSchema {
  /**
   * The current version.
   */
  from: number;
  /**
   * `from + 1`.
   */
  to: number;
}
/**
 * How much shorter a text must be.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Shorten".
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
 * The smallest positive cycle and what would break it (`spec/03` §7.4).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Conflict".
 */
export interface Conflict {
  /**
   * `infeasible` or `snap_blocked`.
   */
  code: ConflictCode;
  /**
   * The cycle, from its byte-order smallest anchor, in edge direction.
   */
  cycle: CycleEdge[];
  /**
   * The missing time: the cycle's total weight, > 0.
   */
  excess_ms: Rational;
  /**
   * Single changes that break this cycle, by edge (`spec/03` §7.5).
   */
  remedies: Remedy[];
  /**
   * The snap that could not be placed; only for `snap_blocked`.
   */
  snap?: SnapAttempt;
}
/**
 * One edge of the cycle: `to ≥ from + bound_ms`.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "CycleEdge".
 */
export interface CycleEdge {
  /**
   * The bound.
   */
  bound_ms: Rational;
  /**
   * The anchor the bound starts from.
   */
  from: string;
  /**
   * Every rule or constraint that gives this bound, by priority, then label bytes
   * (`spec/03` §7.2): `constraint:<id>`, `timing:<node>`, `reading:<node>`…
   */
  sources: string[];
  /**
   * The bounded anchor.
   */
  to: string;
}
/**
 * An exact time in milliseconds, in lowest terms; `den ≥ 1` (`spec/01` §6.3).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Rational".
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
 * What would break the cycle at one edge. Any one option is enough for this cycle; solving
 * again may show another.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Remedy".
 */
export interface Remedy {
  /**
   * The edge, an index into `cycle`.
   */
  edge: number;
  /**
   * Alternatives, each a single change.
   */
  options: Fix[];
  /**
   * The edge's only source.
   */
  source: string;
}
/**
 * One change to the document.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Fix".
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
 * The snap a `snap_blocked` report is about.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "SnapAttempt".
 */
export interface SnapAttempt {
  /**
   * The grid point it was tried at.
   */
  candidate_ms: Rational;
  /**
   * The `snap` constraint.
   */
  constraint: Id;
  /**
   * The anchor's value before snapping.
   */
  natural_ms: Rational;
}
/**
 * A hybrid logical clock reading, two fields so each stays a safe integer.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Hlc".
 */
export interface Hlc {
  /**
   * 0–65 535.
   */
  counter: number;
  /**
   * Unix milliseconds, 0 ≤ ms < 2⁴⁸.
   */
  ms: number;
}
/**
 * One finding: what is wrong and where.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Issue".
 */
export interface Issue {
  /**
   * The rejection code.
   */
  code: Code;
  /**
   * What, for people and agents. Deterministic text; never part of a hash.
   */
  detail: string;
  /**
   * Where: a `/`-separated path into the document or record; empty for the root.
   */
  path: string;
}
/**
 * What the sender of a rejected record gets back (`spec/04` §4).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Rejection".
 */
export interface Rejection {
  /**
   * The rejection code: the first issue's code.
   */
  code: Code;
  /**
   * The conflict report, for `infeasible` and `snap_blocked` (`spec/03` §7.4).
   */
  conflict?: Conflict;
  /**
   * Every issue found, ordered by path, then code.
   */
  issues: Issue[];
  /**
   * The rejected record.
   */
  op_id: Uuid;
  /**
   * The spatial conflict report, for `space_infeasible` (`spec/03` §10.6).
   */
  space_conflict?: SpaceConflict;
}
/**
 * The smallest positive cycle among the spatial constraints of one axis and what would
 * break it (`spec/03` §10.6): the time report's language, in pixels.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "SpaceConflict".
 */
export interface SpaceConflict {
  /**
   * The cycle, from its byte-order smallest anchor, in edge direction.
   */
  cycle: SpaceEdge[];
  /**
   * The missing room: the cycle's total weight, > 0.
   */
  excess_px: Rational;
  /**
   * Single changes that break this cycle, by edge.
   */
  remedies: Remedy[];
}
/**
 * One edge of a spatial cycle: `to ≥ from + bound_px`.
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "SpaceEdge".
 */
export interface SpaceEdge {
  /**
   * The bound, in design pixels.
   */
  bound_px: Rational;
  /**
   * The anchor the bound starts from.
   */
  from: string;
  /**
   * Every rule or constraint that gives this bound, by priority, then label bytes:
   * `constraint:<id>`, `position:<layer>.<x|y>`, `canvas:<line>`.
   */
  sources: string[];
  /**
   * The bounded anchor.
   */
  to: string;
}
/**
 * A table in `atelier.table@1`: as its bytes hold it, and as a logic module receives it
 * (ADR 0089).
 *
 * This interface was referenced by `Document`'s JSON-Schema
 * via the `definition` "Table".
 */
export interface Table {
  /**
   * The columns, in order; 1–64, ids unique.
   */
  columns: Column[];
  /**
   * Always `atelier.table@1`.
   */
  format: TableFormat;
  /**
   * The rows, in order; 1–65 536, each with one cell per column.
   */
  rows: Cell[][];
}
