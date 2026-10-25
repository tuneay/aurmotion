// The dry run: recording the fake judges again gives the committed bytes, and a fake judge sees
// only the view it is given.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fakeVerdict } from "../src/fake.ts";
import { recordDryRun } from "../src/reports.ts";
import { type AbPlan, canonical, REPO_ROOT, sha256 } from "./helpers.ts";

const plan = JSON.parse(
  readFileSync(join(REPO_ROOT, "evals/plans/ab-v1-v2.json"), "utf8"),
) as AbPlan;

test("recording the dry run again gives the committed file, byte for byte", () => {
  assert.equal(
    canonical(recordDryRun(plan)),
    readFileSync(join(REPO_ROOT, "evals/fixtures/judging/dry-run.json"), "utf8"),
  );
});

test("a fake judge answers from the view alone, and the same ask the same way", () => {
  const spec = {
    kind: "measurement" as const,
    shot: "s1",
    by: "atelier-perception@0",
    events: [],
    relations: [],
    critiques: [],
  };
  const good = { clip: sha256("good"), contact_sheet: sha256("g"), telemetry: spec };
  const bad = { clip: sha256("bad"), contact_sheet: sha256("b"), telemetry: spec };
  const quality = (c: { clip: string }) => (c.clip === good.clip ? 50 : -50);
  const judge = { model: "fake", sharpness: 1, position: 0 };
  const ab = fakeVerdict(judge, quality, {
    pair: "p",
    order: "ab",
    brief: "",
    first: good,
    second: bad,
  });
  const ba = fakeVerdict(judge, quality, {
    pair: "p",
    order: "ba",
    brief: "",
    first: bad,
    second: good,
  });
  assert.equal(ab.preferred, "a");
  assert.equal(ba.preferred, "a");
  assert.deepEqual(
    fakeVerdict(judge, quality, { pair: "p", order: "ab", brief: "", first: good, second: bad }),
    ab,
  );
});
