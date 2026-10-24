import assert from "node:assert/strict";
import { test } from "node:test";
import { ICON_PATHS } from "../src/content/icons.ts";
import { morphLetters } from "../src/content/morph.ts";

/** A path's commands with every number replaced, so two shapes can be compared for morphing. */
const structure = (d: string) => d.replace(/-?\d*\.?\d+/g, "#");

test("icon shapes share their commands, so hover morphs instead of jumping", () => {
  for (const [name, paths] of Object.entries(ICON_PATHS)) {
    for (const p of paths) {
      assert.equal(structure(p.rest), structure(p.hover), `${name}: ${p.rest} → ${p.hover}`);
    }
  }
});

test("the headline carries r and s from keyframes into words", () => {
  const { from, to } = morphLetters("keyframes", "words");
  const sharedFrom = from.filter((l) => l.key.startsWith("shared-")).map((l) => l.ch);
  const sharedTo = to.filter((l) => l.key.startsWith("shared-")).map((l) => l.ch);
  assert.deepEqual(sharedFrom, ["r", "s"]);
  assert.deepEqual(sharedTo, ["r", "s"]);
  assert.equal(new Set(from.map((l) => l.key)).size, from.length, "keys are unique");
  assert.equal(new Set(to.map((l) => l.key)).size, to.length, "keys are unique");
  assert.deepEqual([from[0]?.at, from.at(-1)?.at], [0, 1]);
});
