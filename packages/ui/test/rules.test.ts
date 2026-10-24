// @vitest-environment node
// The component styles take every value from @atelier/tokens (tasarim-sistemi.md §10) and every
// motion from a motion token (§3): no raw length, duration, easing or color in ui.css.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import icons from "../icons.json";

function parse(path: string) {
  const source = readFileSync(new URL(path, import.meta.url), "utf8");
  const css = source.replace(/\/\*[\s\S]*?\*\//g, "");
  const declarations = [...css.matchAll(/([a-z-]+)\s*:\s*([^;{}]+);/g)].map(([, prop, value]) => ({
    prop: prop ?? "",
    value: value ?? "",
  }));
  return { css, declarations };
}

const { css, declarations } = parse("../src/ui.css");

// The screens page's own layout styles follow the same rule: tokens only (the window's size
// and scale arrive as --stage-* variables from main.tsx).
describe("gallery/screens/screens.css", () => {
  const screens = parse("../gallery/screens/screens.css");

  it("has no raw lengths, durations or colors", () => {
    const raw = screens.declarations.filter(
      (d) =>
        /(?<![\w-])\d*\.?\d+(px|ms|s|vh|vw|em|rem|ch)\b/.test(d.value) ||
        /#[0-9a-f]{3,8}\b|\b(rgb|rgba|hsl|oklch|oklab)\(/i.test(d.value),
    );
    expect(raw).toEqual([]);
  });

  it("animates only with motion tokens", () => {
    for (const d of screens.declarations.filter((x) =>
      /^(transition|animation)(-|$)/.test(x.prop),
    )) {
      expect(d.value, `${d.prop}: ${d.value}`).toMatch(/var\(--(motion|ui)-/);
    }
  });

  it("never uppercases text", () => {
    expect(screens.css).not.toMatch(/text-transform\s*:\s*(uppercase|capitalize)/);
  });
});

describe("ui.css", () => {
  it("has no raw lengths or durations", () => {
    const raw = declarations.filter((d) =>
      /(?<![\w-])\d*\.?\d+(px|ms|s|vh|vw|em|rem|ch)\b/.test(d.value),
    );
    expect(raw).toEqual([]);
  });

  it("has no raw colors", () => {
    const raw = declarations.filter((d) =>
      /#[0-9a-f]{3,8}\b|\b(rgb|rgba|hsl|oklch|oklab)\(/i.test(d.value),
    );
    expect(raw).toEqual([]);
  });

  it("animates only with motion tokens, never a framework easing", () => {
    const motion = declarations.filter((d) => /^(transition|animation)(-|$)/.test(d.prop));
    expect(motion.length).toBeGreaterThan(0);
    for (const d of motion.filter((m) => m.value !== "none")) {
      expect(d.value, `${d.prop}: ${d.value}`).toMatch(/var\(--(motion|ui)-/);
      expect(d.value).not.toMatch(
        /\b(ease|ease-in|ease-out|ease-in-out|cubic-bezier|steps)\b|\blinear\b(?!-)/,
      );
    }
  });

  it("never uppercases text", () => {
    expect(css).not.toMatch(/text-transform\s*:\s*(uppercase|capitalize)/);
    expect(css).not.toMatch(/font-variant(-caps)?\s*:\s*[^;]*(small-caps|all-caps)/);
  });

  it("gives every focusable component a visible focus ring", () => {
    expect(css).toMatch(
      /\)\[data-focus-visible\]\s*\{\s*outline: var\(--size-ring\) solid var\(--color-ring\);/,
    );
  });

  it("swaps entries for a fade under reduced motion, both from the system and the root", () => {
    expect(css).toMatch(/@media \(prefers-reduced-motion: reduce\)/);
    expect(css).toMatch(/:root\[data-motion="reduced"\][^{]*\{[^}]*--ui-enter-scale: 1;/);
  });
});

describe("icons.json", () => {
  it("documents every icon and draws it with path data only", () => {
    for (const [name, icon] of Object.entries(icons)) {
      if (name === "$comment") continue;
      const i = icon as { doc?: string; d?: string[] };
      expect(i.doc, name).toBeTruthy();
      expect(i.d?.length, name).toBeGreaterThan(0);
      for (const d of i.d ?? []) expect(d, name).toMatch(/^M[\d\s.,MmLlHhVvCcSsQqTtAaZz-]+$/);
    }
  });
});
