// The draft a script writes on: tokens, assets, the film, its shots and layers, constraints and
// locks. Every call records what the document gets and where in the script it was said; `compile`
// turns the draft into one birth batch (`spec/04` §2) and the source map (ADR 0058).
//
// The SDK adds no meaning: each field here is a document field under its own name, except
// `because`, which is the document's `cause` (ADR 0051 §4, HRK-20). Order keys are the one thing
// the draft derives: siblings get `a`, `b`, … in the order the script creates them.

import type {
  Asset,
  Constraint,
  Id,
  JsonValue,
  Keyframe,
  KeyframeAt,
  Lock,
  Motion,
  Node,
  Op,
  Order,
  Path,
  PropValue,
  Role,
  Srgb,
  TextRole,
  Time,
  Timing,
  Token,
  TokenId,
  Transition,
} from "@atelier/types";
import { SdkError } from "./errors.ts";
import { type Host, here, withHost } from "./host.ts";
import { LIBRARY_SOURCE, type LibraryKind, type LibraryName, libraryToken } from "./library.ts";
import { type SlotMap, type SlotType, type Use, wrapProps } from "./primitives.ts";
import {
  type AnchorRef,
  type AssetRef,
  anchor,
  type ConstraintSpec,
  type CurveKind,
  type EasedKind,
  isTokenRef,
  type KeyframeRef,
  type LayerRef,
  type MotionRef,
  type TokenRef,
} from "./refs.ts";
import type { Loc, SourceEntry, SourceMap } from "./source-map.ts";
import type { Mdeg, Milli, Px } from "./units.ts";

type FilmNode = Extract<Node, { kind: "film" }>;
type SceneNode = Extract<Node, { kind: "scene" }>;
type LayerNode = Extract<Node, { kind: "layer" }>;
type TypeToken = Extract<Token, { kind: "type" }>;

/** The film's fields (`spec/02` §1.1); the background is a color token the draft declared. */
export type FilmFields = Omit<FilmNode, "kind" | "background"> & {
  readonly background: TokenRef<"color">;
};

/** A shot's fields (`spec/02` §1.2); the transition is added with `Shot.transition`. */
export type ShotFields = Omit<
  SceneNode,
  "kind" | "parent" | "order" | "transition_in" | "ui_source"
> & { readonly ui_source?: AssetRef };

/** A layer's own fields (`spec/02` §1.4); the primitive and its parameters come separately. */
export interface LayerFields {
  readonly text_role: TextRole;
  readonly timing: Timing;
}

/** A `type` token's fields (`spec/02` §7); the font is an asset the draft declared. */
export type TypeFields = Omit<TypeToken, "kind" | "source" | "font"> & { readonly font: AssetRef };

/**
 * What every motion says (`spec/02` §5); `because` is the document's `cause`. A spring's
 * duration is its T, so `duration` goes only with the other curves (`duration_rule`).
 */
export type MotionFields = { readonly because: string } & (
  | { readonly curve: TokenRef<"spring">; readonly duration?: undefined }
  | { readonly curve: TokenRef<EasedKind>; readonly duration: Time }
);

/** A transition's fields (`spec/02` §3); `via` goes with every bond but `none`. */
export type TransitionFields = { readonly overlap: Time; readonly because: string } & (
  | { readonly bond: Exclude<Transition["bond"], "none">; readonly via: LayerRef }
  | { readonly bond: "none" }
);

/** A keyframe's fields (`spec/02` §6): `from` and `curve` come together or not at all. */
export type KeyframeFields<A extends string> = {
  readonly property: A;
  readonly at: KeyframeAt;
  readonly value: Px | Milli | Mdeg | TokenRef<"color">;
} & (
  | { readonly from?: undefined; readonly curve?: undefined }
  | { readonly from: KeyframeRef; readonly curve: TokenRef<EasedKind> }
);

/** The refs `Draft.lib` returns: one per name, each with its token's kind. */
export type LibraryRefs<N extends readonly LibraryName[]> = {
  [I in keyof N]: N[I] extends LibraryName ? TokenRef<LibraryKind<N[I]>> : never;
};

type SlotOpts<S extends SlotMap, K extends keyof S> = S[K]["props"] & MotionFields;
type EnterOpts<S> = S extends { enter: SlotType<"enter", infer P> } ? P & MotionFields : never;
type ExitOpts<S> = S extends { exit: SlotType<"exit", infer P> } ? P & MotionFields : never;

/** The compiled script: one birth batch and where each path of it was written. */
export interface Compiled {
  readonly op: Op;
  readonly map: SourceMap;
}

/** The sibling order key for the `index`th child: `a`…`z`, then `za`…`zz`, `zza`… (`spec/02` §1). */
export function orderKey(index: number): Order {
  const letters = "abcdefghijklmnopqrstuvwxyz";
  return `${"z".repeat(Math.floor(index / 26))}${letters[index % 26]}`;
}

interface Builds {
  readonly id: Id;
  node(): Node;
}

/** A layer under construction and, to other layers, its reference. */
export class Layer<S extends SlotMap, A extends string> implements LayerRef {
  readonly id: Id;
  readonly start: AnchorRef;
  readonly end: AnchorRef;
  private readonly draft: Draft;
  private readonly parent: Id;
  private readonly order: Order;
  private readonly use: Use<S, A>;
  private readonly fields: LayerFields;
  private readonly motions = new Map<string, Motion>();
  private readonly keyframes = new Map<string, Keyframe>();

  constructor(draft: Draft, id: Id, parent: Id, order: Order, use: Use<S, A>, fields: LayerFields) {
    this.draft = draft;
    this.id = id;
    this.parent = parent;
    this.order = order;
    this.use = use;
    this.fields = fields;
    this.start = anchor(`${id}.start`);
    this.end = anchor(`${id}.end`);
  }

  /** A motion in `slot` with `role` (`spec/02` §5). */
  motion<K extends keyof S & string>(slot: K, role: S[K]["role"], opts: SlotOpts<S, K>): MotionRef {
    return this.addMotion(slot, role, opts);
  }

  /** The `enter` slot with the `enter` role. */
  enter(opts: EnterOpts<S>): MotionRef {
    return this.addMotion("enter", "enter", opts);
  }

  /** The `exit` slot with the `exit` role. */
  exit(opts: ExitOpts<S>): MotionRef {
    return this.addMotion("exit", "exit", opts);
  }

  /** A hand-pinned keyframe of an animatable parameter (`spec/02` §6). */
  keyframe(id: Id, fields: KeyframeFields<A>): KeyframeRef {
    const loc = here();
    const path = `nodes/${this.id}/keyframes/${id}`;
    if (this.keyframes.has(id)) {
      throw new SdkError(path, "the keyframe id is already used on this layer", loc);
    }
    const value = isTokenRef(fields.value) ? { token: fields.value.token } : fields.value;
    const keyframe: Keyframe = {
      property: fields.property,
      at: fields.at,
      value,
      ...(fields.from === undefined ? {} : { from: fields.from.id, curve: fields.curve.token }),
    };
    this.keyframes.set(id, keyframe);
    this.draft.note(path, loc);
    return { id };
  }

  /** The writable path of a parameter, for locks (`spec/04` §3). */
  propPath(name: string): Path {
    return `nodes/${this.id}/props/${name}`;
  }

  /** The node as the document holds it. */
  node(): LayerNode {
    return {
      kind: "layer",
      parent: this.parent,
      order: this.order,
      use: this.use.table.use,
      text_role: this.fields.text_role,
      timing: this.fields.timing,
      props: this.use.props,
      motions: Object.fromEntries(this.motions),
      keyframes: Object.fromEntries(this.keyframes),
    };
  }

  private addMotion(slot: string, role: Role, opts: object): MotionRef {
    const loc = here();
    const path = `nodes/${this.id}/motions/${slot}`;
    if (this.motions.has(slot)) {
      throw new SdkError(path, "the slot already has a motion", loc);
    }
    const table = this.use.table.slots[slot];
    if (table === undefined) {
      throw new SdkError(path, `${this.use.table.use} has no slot \`${slot}\``, loc);
    }
    const { curve, duration, because, ...props } = opts as {
      curve: unknown;
      duration?: Time;
      because: string;
    } & Record<string, unknown>;
    if (!isTokenRef(curve)) {
      throw new SdkError(`${path}/curve`, "the curve is a token declared on the draft", loc);
    }
    const motion: Motion = {
      role,
      curve: curve.token,
      cause: because,
      props: wrapProps(table.props, props, `${path}/props`, loc),
      ...(duration === undefined ? {} : { duration }),
    };
    this.motions.set(slot, motion);
    this.draft.note(path, loc);
    return {
      slot,
      start: anchor(`${this.id}.${slot}.start`),
      end: anchor(`${this.id}.${slot}.end`),
    };
  }
}

/** A shot (`scene`) under construction. */
export class Shot implements Builds {
  readonly id: Id;
  readonly start: AnchorRef;
  readonly end: AnchorRef;
  private readonly draft: Draft;
  private readonly parent: Id;
  private readonly order: Order;
  private readonly fields: ShotFields;
  private transitionIn: Transition | undefined;
  private children = 0;

  constructor(draft: Draft, id: Id, parent: Id, order: Order, fields: ShotFields) {
    this.draft = draft;
    this.id = id;
    this.parent = parent;
    this.order = order;
    this.fields = fields;
    this.start = anchor(`${id}.start`);
    this.end = anchor(`${id}.end`);
  }

  /** A layer of this shot, after the layers created before it. */
  layer<S extends SlotMap, A extends string>(
    id: Id,
    use: Use<S, A>,
    fields: LayerFields,
  ): Layer<S, A> {
    const loc = here();
    const layer = new Layer(this.draft, id, this.id, orderKey(this.children), use, fields);
    this.children += 1;
    this.draft.addNode(layer, loc);
    this.draft.note(`nodes/${id}/props`, use.loc);
    return layer;
  }

  /** The transition from the previous shot into this one (`spec/02` §3). */
  transition(fields: TransitionFields): void {
    const loc = here();
    const path = `nodes/${this.id}/transition_in`;
    if (this.transitionIn !== undefined) {
      throw new SdkError(path, "the shot already has a transition", loc);
    }
    this.transitionIn = {
      bond: fields.bond,
      overlap: fields.overlap,
      cause: fields.because,
      ...(fields.bond === "none" ? {} : { via: fields.via.id }),
    };
    this.draft.note(path, loc);
  }

  /** The node as the document holds it. */
  node(): SceneNode {
    const { ui_source, ...rest } = this.fields;
    return {
      kind: "scene",
      parent: this.parent,
      order: this.order,
      ...rest,
      ...(ui_source === undefined ? {} : { ui_source: ui_source.asset }),
      ...(this.transitionIn === undefined ? {} : { transition_in: this.transitionIn }),
    };
  }
}

/** The film, the root node (`spec/02` §1.1). */
export class Film implements Builds {
  readonly id: Id = "film";
  readonly start: AnchorRef = anchor("film.start");
  readonly end: AnchorRef = anchor("film.end");
  private readonly draft: Draft;
  private readonly fields: FilmFields;
  private children = 0;

  constructor(draft: Draft, fields: FilmFields) {
    this.draft = draft;
    this.fields = fields;
  }

  /** A shot of the film, after the shots created before it. */
  shot(id: Id, fields: ShotFields): Shot {
    const loc = here();
    const shot = new Shot(this.draft, id, this.id, orderKey(this.children), fields);
    this.children += 1;
    this.draft.addNode(shot, loc);
    return shot;
  }

  /** The node as the document holds it. */
  node(): FilmNode {
    const { background, ...rest } = this.fields;
    return { kind: "film", ...rest, background: background.token };
  }
}

/** The document a script writes, one call at a time. */
export class Draft {
  private readonly tokens = new Map<TokenId, Token>();
  private readonly assets = new Map<Id, Asset>();
  private readonly constraints = new Map<Id, Constraint>();
  private readonly locks = new Map<Id, Lock>();
  private readonly nodes: Builds[] = [];
  private root: Film | undefined;
  private readonly entries: SourceEntry[] = [];

  /** Records that `path` was written at `loc`, when the host knew where. */
  note(path: string, loc: Loc | undefined): void {
    if (loc !== undefined) {
      this.entries.push({ path, loc });
    }
  }

  /** Adds a node; node ids are unique across the whole document (`spec/02` §1). */
  addNode(node: Builds, loc: Loc | undefined): void {
    const path = `nodes/${node.id}`;
    if (this.nodes.some((n) => n.id === node.id)) {
      throw new SdkError(path, "the node id is already used", loc);
    }
    this.nodes.push(node);
    this.note(path, loc);
  }

  /** A color token of this document (`spec/02` §7). */
  color(id: TokenId, srgb: Srgb): TokenRef<"color"> {
    return this.declareToken(id, { kind: "color", srgb, source: "document" }, "color");
  }

  /** A palette token of this document: 1–16 colors in order (`spec/02` §7). */
  palette(id: TokenId, srgb: readonly Srgb[]): TokenRef<"palette"> {
    return this.declareToken(
      id,
      { kind: "palette", srgb: [...srgb], source: "document" },
      "palette",
    );
  }

  /** A type token of this document (`spec/02` §7). */
  type(id: TokenId, fields: TypeFields): TokenRef<"type"> {
    const { font, ...rest } = fields;
    return this.declareToken(
      id,
      { kind: "type", ...rest, font: font.asset, source: "document" },
      "type",
    );
  }

  /** Tokens copied from the engine's motion library, in the order named (`spec/02` §7). */
  lib<const N extends readonly LibraryName[]>(...names: N): LibraryRefs<N> {
    const refs = names.map((name) => {
      const token = libraryToken(name);
      if (token.source !== LIBRARY_SOURCE) {
        throw new SdkError(`tokens/${name}`, "the library file names another source", here());
      }
      return this.declareToken(name, token, token.kind as CurveKind);
    });
    return refs as LibraryRefs<N>;
  }

  /** An asset slot (`spec/02` §8): what is asked for, with its hash once provided. */
  asset(id: Id, asset: Asset): AssetRef {
    const loc = here();
    const path = `assets/${id}`;
    if (this.assets.has(id)) {
      throw new SdkError(path, "the asset id is already used", loc);
    }
    this.assets.set(id, asset);
    this.note(path, loc);
    return { asset: id };
  }

  /** The film, once. */
  film(fields: FilmFields): Film {
    const loc = here();
    if (this.root !== undefined) {
      throw new SdkError("nodes/film", "the script already declared the film", loc);
    }
    this.root = new Film(this, fields);
    this.addNode(this.root, loc);
    return this.root;
  }

  /** An explicit constraint (`spec/03` §3) from anchor arithmetic, with its cause. */
  constraint(id: Id, spec: ConstraintSpec, because: string): void {
    const loc = here();
    const path = `constraints/${id}`;
    if (this.constraints.has(id)) {
      throw new SdkError(path, "the constraint id is already used", loc);
    }
    this.constraints.set(id, { ...spec, cause: because });
    this.note(path, loc);
  }

  /** A lock (`spec/02` §9): agents cannot write under `path`. */
  lock(id: Id, path: Path, because: string): void {
    const loc = here();
    const at = `locks/${id}`;
    if (this.locks.has(id)) {
      throw new SdkError(at, "the lock id is already used", loc);
    }
    this.locks.set(id, { path, cause: because });
    this.note(at, loc);
  }

  /** The birth batch and the source map. */
  compile(): Compiled {
    if (this.root === undefined) {
      throw new SdkError("nodes/film", "the script declares no film", undefined);
    }
    const ops: Op[] = this.nodes.map((n) => ({
      type: "insert_node",
      payload: { id: n.id, node: n.node() },
    }));
    // The map entries are plain JSON by construction (`spec/01` §1); the generated interfaces
    // only lack the index signature `JsonValue` asks for.
    const set = (map: string, id: string, value: Constraint | Token | Asset | Lock): Op => ({
      type: "set",
      payload: { path: `${map}/${id}`, value: value as unknown as JsonValue },
    });
    for (const [id, c] of this.constraints) {
      ops.push(set("constraints", id, c));
    }
    for (const [id, t] of this.tokens) {
      ops.push(set("tokens", id, t));
    }
    for (const [id, a] of this.assets) {
      ops.push(set("assets", id, a));
    }
    for (const [id, l] of this.locks) {
      ops.push(set("locks", id, l));
    }
    const entries = [...this.entries].sort((a, b) =>
      a.path < b.path ? -1 : a.path > b.path ? 1 : 0,
    );
    return { op: { type: "batch", payload: { ops } }, map: { entries } };
  }

  private declareToken<K extends Token["kind"]>(id: TokenId, token: Token, kind: K): TokenRef<K> {
    const loc = here();
    const path = `tokens/${id}`;
    if (this.tokens.has(id)) {
      throw new SdkError(path, "the token id is already declared", loc);
    }
    this.tokens.set(id, token);
    this.note(path, loc);
    return { token: id, kind };
  }
}

/** A film script: what it does to a draft. The host runs it (`compileScript`). */
export interface Script {
  readonly build: (draft: Draft) => void;
}

/** Declares a film script; a script module default-exports it. */
export function script(build: (draft: Draft) => void): Script {
  return { build };
}

/** Runs `script` on a fresh draft under `host` and compiles it. */
export function compileScript(s: Script, host: Host): Compiled {
  const draft = new Draft();
  withHost(host, () => s.build(draft));
  return draft.compile();
}

/** Whether `value` is a script as `script()` makes one. */
export function isScript(value: unknown): value is Script {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as { build?: unknown }).build === "function"
  );
}

/** The self-describing values a script may pass straight through, for tests and tools. */
export type { PropValue };
