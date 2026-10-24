// What `tsc` refuses (ADR 0051 §4: no defaults, no sourceless number, `because` required). Each
// `@ts-expect-error` line is a case; `tsc` fails if any of them stops being an error. Nothing
// here runs; the one runtime test keeps the file in the suite.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  type Draft,
  hug,
  type Layer,
  ms,
  px,
  type TextSlots,
  type TokenRef,
  text,
} from "@atelier/sdk";

export function refused(
  f: Draft,
  display: TokenRef<"type">,
  ink: TokenRef<"color">,
  smooth: TokenRef<"spring">,
  glide: TokenRef<"bezier">,
  layer: Layer<TextSlots, "x" | "y">,
): void {
  const canvas = { width_px: 1920, height_px: 1080 };
  const fps = { num: 60, den: 1 };
  // @ts-expect-error the film needs its narrative contract
  f.film({
    genre: "brand",
    language: "tr",
    canvas,
    fps,
    background: ink,
    timing: hug,
    arrange: "sequence",
  });
  const name = "color.ink";
  // biome-ignore format: one line, so the directive below covers the whole case
  // @ts-expect-error the background is a color token, not a name
  f.film({ genre: "brand", narrative_contract: "n", language: "tr", canvas, fps, background: name, timing: hug, arrange: "sequence" });
  // @ts-expect-error a curve is a token declared on the draft, not a name
  layer.enter({ style: "reveal", curve: "spring.smooth", because: "b" });
  // @ts-expect-error because is required (HRK-20)
  layer.enter({ style: "reveal", curve: smooth });
  // @ts-expect-error a spring's duration is its T
  layer.enter({ style: "reveal", curve: smooth, duration: ms(300), because: "b" });
  // @ts-expect-error an eased curve needs its duration
  layer.exit({ style: "accelerate_out", curve: glide, because: "b" });
  // @ts-expect-error bridge_from needs its source layer
  layer.enter({ style: "bridge_from", curve: smooth, because: "b" });
  // @ts-expect-error a position is a px value, not a bare number
  text({ text: "t", style: display, color: ink, align: "center", x: 960, y: px(540) });
  // @ts-expect-error align is one of the contract's symbols
  text({ text: "t", style: display, color: ink, align: "middle", x: px(960), y: px(540) });
  // @ts-expect-error a color token is not a type token
  text({ text: "t", style: ink, color: ink, align: "center", x: px(960), y: px(540) });
  // @ts-expect-error every parameter is required: no `y`
  text({ text: "t", style: display, color: ink, align: "center", x: px(960) });
  // @ts-expect-error text@1 has no `close` slot
  layer.motion("close", "exit", { curve: glide, duration: ms(270), because: "b" });
  const at = layer.start.plus(ms(0));
  const from = { id: "j" };
  // biome-ignore format: one line, so the directive below covers the whole case
  // @ts-expect-error a keyframe travels on an eased curve, never a spring
  layer.keyframe("k", { property: "x", at, value: px(1), from, curve: smooth });
  // @ts-expect-error text@1 animates x and y, not scale
  layer.keyframe("k", { property: "scale", at: layer.start.plus(ms(0)), value: px(1) });
  // @ts-expect-error a constraint needs its cause
  f.constraint("c", layer.start.pin(0));
  // @ts-expect-error a name the library does not publish
  f.lib("spring.default");
}

test("the type-level cases above are checked by tsc, not here", () => {
  assert.equal(typeof refused, "function");
});
