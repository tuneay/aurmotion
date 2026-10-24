// Every rule code a directive cites is a row of the research report's tables.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  citedCodes,
  loadSet,
  researchCodes,
  unknownCodes,
  unsourcedNumbers,
} from "@atelier/directives/ci";

const fixtures = new URL("../fixtures/", import.meta.url);
const report = new URL("../../docs/arastirma/01-motion-design-ve-ai-slop.md", import.meta.url);

test("the report defines the six families' codes", async () => {
  const known = await researchCodes(report);
  for (const code of [
    "HRK-01",
    "HRK-24",
    "TYP-01",
    "TYP-18",
    "GRS-18",
    "SRK-08",
    "SES-21",
    "MRK-09",
  ]) {
    assert.ok(known.has(code), code);
  }
  assert.equal(known.has("HRK-25"), false);
  assert.equal(known.size, 24 + 18 + 18 + 8 + 21 + 9);
});

test("cited codes are collected per file and unknown ones named", async () => {
  const known = await researchCodes(report);
  const ok = citedCodes(await loadSet(new URL("set-ok/", fixtures)));
  assert.deepEqual([...ok.entries()].sort(), [
    ["HRK-08", ["craft/motion.md"]],
    ["HRK-10", ["constitution.md", "craft/motion.md"]],
    ["TYP-01", ["constitution.md"]],
    ["TYP-14", ["roles/director.md"]],
  ]);
  assert.deepEqual(unknownCodes(ok, known), []);
  const stale = citedCodes(await loadSet(new URL("set-stale/", fixtures)));
  assert.deepEqual(unknownCodes(stale, known), ["HRK-99 (roles/director.md)"]);
});

test("a craft number without a source is named by its line", async () => {
  assert.deepEqual(unsourcedNumbers(await loadSet(new URL("../fixtures/set-ok/", fixtures))), []);
  assert.deepEqual(unsourcedNumbers(await loadSet(new URL("../fixtures/set-stale/", fixtures))), [
    "craft/motion.md:2: A hold of 300 ms with no source.",
  ]);
});
