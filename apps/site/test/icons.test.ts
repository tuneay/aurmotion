import assert from "node:assert/strict";
import { test } from "node:test";
import { ICON_PATHS } from "../src/content/icons.ts";

/** A path's commands with every number replaced, so two shapes can be compared for morphing. */
const structure = (d: string) => d.replace(/-?\d*\.?\d+/g, "#");

test("icon shapes share their commands, so hover morphs instead of jumping", () => {
  for (const [name, paths] of Object.entries(ICON_PATHS)) {
    for (const p of paths) {
      assert.equal(structure(p.rest), structure(p.hover), `${name}: ${p.rest} → ${p.hover}`);
    }
  }
});
