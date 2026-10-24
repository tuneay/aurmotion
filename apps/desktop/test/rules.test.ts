// The panels' own layout styles follow ui.css's rule (ADR 0042): every value a token; no raw
// length, duration or color; nothing uppercased.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const source = readFileSync(new URL("../src/app.css", import.meta.url), "utf8");
const css = source.replace(/\/\*[\s\S]*?\*\//g, "");
const declarations = [...css.matchAll(/([a-z-]+)\s*:\s*([^;{}]+);/g)].map(([, prop, value]) => ({
  prop: prop ?? "",
  value: value ?? "",
}));

test("app.css has no raw lengths, durations or colors", () => {
  const raw = declarations.filter(
    (d) =>
      /(?<![\w-])\d*\.?\d+(px|ms|s|vh|vw|em|rem|ch)\b/.test(d.value) ||
      /#[0-9a-f]{3,8}\b|\b(rgb|rgba|hsl|oklch|oklab)\(/i.test(d.value),
  );
  assert.deepEqual(raw, []);
  assert.ok(declarations.length > 20);
});

test("app.css animates only with motion tokens", () => {
  for (const d of declarations.filter((x) => /^(transition|animation)(-|$)/.test(x.prop))) {
    assert.match(d.value, /var\(--(motion|ui)-/, `${d.prop}: ${d.value}`);
  }
});

test("app.css never uppercases text", () => {
  assert.doesNotMatch(css, /text-transform\s*:\s*(uppercase|capitalize)/);
  assert.doesNotMatch(css, /font-variant(-caps)?\s*:\s*[^;]*(small-caps|all-caps)/);
});

test("the title bar moves the window from every part that is not a control", () => {
  const app = readFileSync(new URL("../src/app.tsx", import.meta.url), "utf8");
  const bar = app.match(/<header className="d-titlebar"[^>]*>/)?.[0] ?? "";
  assert.match(bar, /data-tauri-drag-region="deep"/);
});
