// References a script holds while it writes: anchors and the arithmetic that turns them into
// constraints (`spec/03` §1, §3), tokens, assets, layers and keyframes.

import type {
  Anchor,
  Constraint,
  Grid,
  Id,
  KeyframeAt,
  Time,
  Token,
  TokenId,
} from "@atelier/types";

/** `Omit` over each member of a union. */
export type DistributiveOmit<T, K extends PropertyKey> = T extends unknown ? Omit<T, K> : never;

/** A constraint without its cause: what anchor arithmetic yields; `constraint()` adds the cause. */
export type ConstraintSpec = DistributiveOmit<Constraint, "cause">;

/** An instant the solver computes (`spec/03` §1) and what can be said about it. */
export interface AnchorRef {
  readonly anchor: Anchor;
  /** This anchor is at least `minGap` after `from`: an `order` constraint (`spec/03` §3.1). */
  after(from: AnchorRef, minGap: Time): ConstraintSpec;
  /** `to` is at least `minGap` after this anchor: an `order` constraint (`spec/03` §3.1). */
  before(to: AnchorRef, minGap: Time): ConstraintSpec;
  /** This anchor is exactly `delta` after `from`; negative overlaps: an `offset` (`spec/03` §3.2). */
  offset(from: AnchorRef, delta: Time): ConstraintSpec;
  /** This anchor lands on the grid plus `shift`: a `snap` (`spec/03` §3.3). */
  snap(grid: Grid, shift: Time): ConstraintSpec;
  /** This anchor is at `atMs` from the film's start: a `pin` (`spec/03` §3.4). */
  pin(atMs: number): ConstraintSpec;
  /** The instant `offset` after this anchor: where a keyframe rides (`spec/02` §6). */
  plus(offset: Time): KeyframeAt;
}

/** The anchor named `name`. */
export function anchor(name: Anchor): AnchorRef {
  return {
    anchor: name,
    after: (from, min_gap) => ({ kind: "order", from: from.anchor, to: name, min_gap }),
    before: (to, min_gap) => ({ kind: "order", from: name, to: to.anchor, min_gap }),
    offset: (from, delta) => ({ kind: "offset", from: from.anchor, to: name, delta }),
    snap: (grid, shift) => ({ kind: "snap", anchor: name, grid, shift }),
    pin: (at_ms) => ({ kind: "pin", anchor: name, at_ms }),
    plus: (offset) => ({ anchor: name, offset }),
  };
}

/** The kinds a token can have (`spec/02` §7). */
export type TokenKind = Token["kind"];
/** The kinds a motion's curve can have: the tokens with a duration (`spec/02` §5). */
export type CurveKind = Extract<Token, { duration_ms: number } | { min_ms: number }>["kind"];
/** The curve kinds a keyframe may travel on: never a spring (`spec/02` §6). */
export type EasedKind = Exclude<CurveKind, "spring">;

/** A token the film declared; its value is in the document, this is the name. */
export interface TokenRef<K extends TokenKind = TokenKind> {
  readonly token: TokenId;
  readonly kind: K;
}

/** An asset slot the film declared. */
export interface AssetRef {
  readonly asset: Id;
}

/** A layer, as another layer's parameter names it (`{"node": …}`). */
export interface LayerRef {
  readonly id: Id;
}

/** A keyframe, as the next keyframe's `from` names it. */
export interface KeyframeRef {
  readonly id: Id;
}

/** A motion, by its two anchors. */
export interface MotionRef {
  readonly slot: Id;
  readonly start: AnchorRef;
  readonly end: AnchorRef;
}

export function isTokenRef(v: unknown): v is TokenRef {
  return (
    typeof v === "object" && v !== null && typeof (v as { token?: unknown }).token === "string"
  );
}

export function isAssetRef(v: unknown): v is AssetRef {
  return (
    typeof v === "object" && v !== null && typeof (v as { asset?: unknown }).asset === "string"
  );
}

export function isLayerRef(v: unknown): v is LayerRef {
  return typeof v === "object" && v !== null && typeof (v as { id?: unknown }).id === "string";
}

export function isKeyframeRef(v: unknown): v is KeyframeRef {
  return isLayerRef(v);
}
