// The six primitives the examples use (`crates/atelier-motion/primitives/`), as typed
// constructors: each parameter's value kind comes from the contract, so a script writes
// `align: "center"` and the document gets `{"enum": "center"}`. The kind tables below are checked
// against the contract files by `test/contracts.test.ts`; the option types follow them.

import type { PrimitiveRef, PropValue, Role, Time } from "@atelier/types";
import { SdkError } from "./errors.ts";
import { here } from "./host.ts";
import {
  type AssetRef,
  isAssetRef,
  isLayerRef,
  isTokenRef,
  type LayerRef,
  type TokenRef,
} from "./refs.ts";
import type { Loc } from "./source-map.ts";
import type { Milli, Px } from "./units.ts";

/** The value kinds a parameter takes (`spec/02` §4), named as the contract names them. */
export type Kind =
  | "text"
  | "enum"
  | "px"
  | "milli"
  | "mdeg"
  | "int"
  | "time"
  | "token"
  | "asset"
  | "node";

/** A scalar kind, or a list of one. */
export type ParamKind = Kind | { readonly list: Kind };

/** A motion slot: the roles it allows and the kinds of its own parameters. */
export interface SlotTable {
  readonly roles: readonly Role[];
  readonly props: Readonly<Record<string, Kind>>;
}

/** What the SDK knows of a primitive: the contract's names and kinds, nothing more. */
export interface Table {
  readonly use: PrimitiveRef;
  readonly props: Readonly<Record<string, ParamKind>>;
  readonly slots: Readonly<Record<string, SlotTable>>;
  readonly animatable: readonly string[];
}

/** The type of one slot's options: its allowed role and its own parameters. */
export interface SlotType<R extends Role, P> {
  readonly role: R;
  readonly props: P;
}

/** A primitive's slots, by name. */
export type SlotMap = Record<string, SlotType<Role, object>>;

/** A slot without parameters of its own. */
export type NoProps = Record<never, never>;

/** The keys of every member of a union. */
type Keys<T> = T extends unknown ? keyof T : never;

/** A primitive with its parameters, ready to become a layer. */
export interface Use<S extends SlotMap, A extends string> {
  readonly table: Table;
  readonly props: Readonly<Record<string, PropValue>>;
  /** Where the constructor was called, if the host knew. */
  readonly loc: Loc | undefined;
  /** Phantom: the slot option types. */
  readonly slotTypes?: S;
  /** Phantom: the animatable parameter names. */
  readonly animatableNames?: A;
}

/** Wraps a script value as the self-describing value its kind names (`spec/02` §4). */
export function wrapValue(
  kind: ParamKind,
  value: unknown,
  path: string,
  loc: Loc | undefined,
): PropValue {
  const expected = (what: string): SdkError => new SdkError(path, `expected ${what}`, loc);
  if (typeof kind === "object") {
    if (!Array.isArray(value)) {
      throw expected("a list");
    }
    return { list: value.map((item, i) => wrapValue(kind.list, item, `${path}/${i}`, loc)) };
  }
  switch (kind) {
    case "text":
    case "enum": {
      if (typeof value !== "string") {
        throw expected(kind === "text" ? "a text" : "an enum symbol");
      }
      return kind === "text" ? { text: value } : { enum: value };
    }
    case "int": {
      if (typeof value !== "number") {
        throw expected("a whole number");
      }
      return { int: value };
    }
    case "px":
    case "milli":
    case "mdeg": {
      if (!hasNumber(value, kind)) {
        throw expected(`a ${kind} value (use ${kind === "milli" ? "permille" : kind}(…))`);
      }
      return value;
    }
    case "time": {
      if (!isTime(value)) {
        throw expected("a time (use ms(…) or beats(…))");
      }
      return { time: value };
    }
    case "token": {
      if (!isTokenRef(value)) {
        throw expected("a token declared on the draft");
      }
      return { token: value.token };
    }
    case "asset": {
      if (!isAssetRef(value)) {
        throw expected("an asset declared on the draft");
      }
      return { asset: value.asset };
    }
    case "node": {
      if (!isLayerRef(value)) {
        throw expected("a layer");
      }
      return { node: value.id };
    }
    default: {
      const never: never = kind;
      throw new SdkError(path, `unknown kind ${String(never)}`, loc);
    }
  }
}

function hasNumber<K extends "px" | "milli" | "mdeg">(
  value: unknown,
  key: K,
): value is Extract<PropValue, Record<K, number>> {
  return (
    typeof value === "object" &&
    value !== null &&
    Object.keys(value).length === 1 &&
    typeof (value as { [k in K]?: unknown })[key] === "number"
  );
}

function isTime(value: unknown): value is Time {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const v = value as { ms?: unknown; beats?: unknown; div?: unknown };
  return typeof v.ms === "number" || (typeof v.beats === "number" && typeof v.div === "number");
}

/** Wraps every given parameter by the table's kind; a parameter the table lacks is an error. */
export function wrapProps(
  table: Readonly<Record<string, ParamKind>>,
  values: object,
  base: string,
  loc: Loc | undefined,
): Record<string, PropValue> {
  const out: Record<string, PropValue> = {};
  for (const [name, value] of Object.entries(values)) {
    const kind = table[name];
    if (kind === undefined) {
      throw new SdkError(`${base}/${name}`, "not a parameter of this primitive or slot", loc);
    }
    out[name] = wrapValue(kind, value, `${base}/${name}`, loc);
  }
  return out;
}

function use<S extends SlotMap, A extends string>(table: Table, props: object): Use<S, A> {
  const loc = here();
  return { table, props: wrapProps(table.props, props, `nodes/?/props`, loc), loc };
}

/** Horizontal alignment of set type. */
export type Align = "start" | "center" | "end";

/** `text@1`: one line or block of set type. */
export interface TextProps {
  readonly text: string;
  readonly style: TokenRef<"type">;
  readonly color: TokenRef<"color">;
  readonly align: Align;
  readonly x: Px;
  readonly y: Px;
}
/** `text@1`'s `enter` slot: `reveal`, or `bridge_from` a source layer (T01). */
export type TextEnter =
  | { readonly style: "reveal" }
  | { readonly style: "bridge_from"; readonly source: LayerRef };
/** `text@1`'s `exit` slot: `accelerate_out` (T69), or `collapse_edges` into a layer (T17). */
export type TextExit =
  | { readonly style: "accelerate_out" }
  | { readonly style: "collapse_edges"; readonly into: LayerRef };
export type TextSlots = {
  enter: SlotType<"enter", TextEnter>;
  exit: SlotType<"exit", TextExit>;
};

const TEXT: Table = {
  use: "text@1",
  props: {
    text: "text",
    style: "token",
    color: "token",
    align: "enum",
    x: "px",
    y: "px",
  } satisfies Record<keyof TextProps, ParamKind>,
  slots: {
    enter: {
      roles: ["enter"],
      props: { style: "enum", source: "node" } satisfies Record<Keys<TextEnter>, Kind>,
    },
    exit: {
      roles: ["exit"],
      props: { style: "enum", into: "node" } satisfies Record<Keys<TextExit>, Kind>,
    },
  },
  animatable: ["x", "y"],
};

/** A `text@1` layer's parameters. */
export function text(props: TextProps): Use<TextSlots, "x" | "y"> {
  return use(TEXT, props);
}

/** `word_swap@1`: one slot of a sentence whose word changes on a fixed beat (T13). */
export interface WordSwapProps {
  readonly words: readonly string[];
  readonly every: Time;
  readonly palettes: readonly TokenRef<"palette">[];
  readonly bg_sync: LayerRef;
  readonly style: TokenRef<"type">;
  readonly color: TokenRef<"color">;
  readonly align: Align;
  readonly x: Px;
  readonly y: Px;
}
export type WordSwapSlots = {
  swap_out: SlotType<"standard", NoProps>;
  swap_in: SlotType<"standard", NoProps>;
};

const WORD_SWAP: Table = {
  use: "word_swap@1",
  props: {
    words: { list: "text" },
    every: "time",
    palettes: { list: "token" },
    bg_sync: "node",
    style: "token",
    color: "token",
    align: "enum",
    x: "px",
    y: "px",
  } satisfies Record<keyof WordSwapProps, ParamKind>,
  slots: {
    swap_out: { roles: ["standard"], props: {} },
    swap_in: { roles: ["standard"], props: {} },
  },
  animatable: ["x", "y"],
};

/** A `word_swap@1` layer's parameters. */
export function wordSwap(props: WordSwapProps): Use<WordSwapSlots, "x" | "y"> {
  return use(WORD_SWAP, props);
}

/** `grain_gradient@1`: a palette gradient field with film grain that slowly flows. */
export interface GrainGradientProps {
  readonly palette: TokenRef<"palette">;
  readonly grain: Milli;
  readonly flow: Milli;
}

const GRAIN_GRADIENT: Table = {
  use: "grain_gradient@1",
  props: { palette: "token", grain: "milli", flow: "milli" } satisfies Record<
    keyof GrainGradientProps,
    ParamKind
  >,
  slots: {},
  animatable: [],
};

/** A `grain_gradient@1` layer's parameters. */
export function grainGradient(props: GrainGradientProps): Use<Record<never, never>, never> {
  return use(GRAIN_GRADIENT, props);
}

/** `iris@1`: a circular mask that closes onto a point (T14). */
export interface IrisProps {
  readonly x: Px;
  readonly y: Px;
  readonly end_size: Px;
}
export type IrisSlots = { close: SlotType<"exit", NoProps> };

const IRIS: Table = {
  use: "iris@1",
  props: { x: "px", y: "px", end_size: "px" } satisfies Record<keyof IrisProps, ParamKind>,
  slots: { close: { roles: ["exit"], props: {} } },
  animatable: [],
};

/** An `iris@1` layer's parameters. */
export function iris(props: IrisProps): Use<IrisSlots, never> {
  return use(IRIS, props);
}

/** `mark@1`: the brand's mark as a shape that acts in the scene. */
export interface MarkProps {
  readonly shape: AssetRef;
  readonly color: TokenRef<"color">;
  readonly size: Px;
  readonly scale: Milli;
  readonly x: Px;
  readonly y: Px;
}
/** `mark@1`'s `push` slot: the mark grows inside a sentence and pushes its words apart (T15). */
export interface MarkPush {
  readonly target: LayerRef;
  readonly split_after_word: number;
  readonly to_size: Px;
}
/** `mark@1`'s `cover` slot: the mark grows until it covers the frame. */
export interface MarkCover {
  readonly to_size: Px;
}
export type MarkSlots = {
  push: SlotType<"standard", MarkPush>;
  cover: SlotType<"standard", MarkCover>;
};

const MARK: Table = {
  use: "mark@1",
  props: {
    shape: "asset",
    color: "token",
    size: "px",
    scale: "milli",
    x: "px",
    y: "px",
  } satisfies Record<keyof MarkProps, ParamKind>,
  slots: {
    push: {
      roles: ["standard"],
      props: { target: "node", split_after_word: "int", to_size: "px" } satisfies Record<
        keyof MarkPush,
        Kind
      >,
    },
    cover: {
      roles: ["standard"],
      props: { to_size: "px" } satisfies Record<keyof MarkCover, Kind>,
    },
  },
  animatable: ["scale", "x", "y"],
};

/** A `mark@1` layer's parameters. */
export function mark(props: MarkProps): Use<MarkSlots, "scale" | "x" | "y"> {
  return use(MARK, props);
}

/** `solid@1`: the whole frame in one color. */
export interface SolidProps {
  readonly color: TokenRef<"color">;
}
export type SolidSlots = {
  enter: SlotType<"enter", NoProps>;
  exit: SlotType<"exit", NoProps>;
};

const SOLID: Table = {
  use: "solid@1",
  props: { color: "token" } satisfies Record<keyof SolidProps, ParamKind>,
  slots: {
    enter: { roles: ["enter"], props: {} },
    exit: { roles: ["exit"], props: {} },
  },
  animatable: [],
};

/** A `solid@1` layer's parameters. */
export function solid(props: SolidProps): Use<SolidSlots, never> {
  return use(SOLID, props);
}

/** Every table, for the test that compares them with the contract files. */
export const tables: readonly Table[] = [TEXT, WORD_SWAP, GRAIN_GRADIENT, IRIS, MARK, SOLID];
