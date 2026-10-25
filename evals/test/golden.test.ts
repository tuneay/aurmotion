// The golden set pins itself: BLAKE3 against the specification's vectors and the engine's own
// hashes, every rendered document against its state hash, the reference measurements against the
// features they are compared on, and every derived file against two fresh builds.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import {
  blake3,
  buildReportsForTest,
  canonical,
  type FrameHashes,
  features,
  GOLDEN_DIR,
  loadPair,
  pairIds,
  q6,
  REPO_ROOT,
  type ReferenceMeasures,
  readFilm,
  stateHash,
} from "./helpers.ts";

test("BLAKE3 gives the specification's vectors and the engine's asset hashes", () => {
  assert.equal(blake3(""), "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262");
  assert.equal(blake3("abc"), "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85");
  // The specification's test input: bytes i mod 251, here 3073 of them (three chunks and a byte).
  const input = Uint8Array.from({ length: 3073 }, (_, i) => i % 251);
  assert.equal(blake3(input), "7124b49501012f81cc7f11ca069ec9226cecb8a2c850cfe644e327d22d3e1cd3");
  // The engine's hash of the brand's mark (docs/altin-ornekler/_tools/render.sh pins it).
  assert.equal(
    blake3(readFileSync(join(REPO_ROOT, "docs/marka/simge.svg"))),
    "b87178c5ac1fef413e8e24be4a44dfe151589129de75c2252676db390e3ebeb7",
  );
});

test("each rendered document's state hash is its pair's, and its frames cover its range", () => {
  let ready = 0;
  for (const id of pairIds()) {
    const pair = loadPair(id);
    if (pair.status !== "ready" || pair.ours === undefined) {
      assert.equal(pair.ours, undefined, `${id}: a reserved entry has no film`);
      continue;
    }
    ready += 1;
    const document = readFileSync(join(GOLDEN_DIR, id, "document.json"));
    assert.equal(stateHash(document), pair.ours.render_document, id);
    const frames = JSON.parse(
      readFileSync(join(GOLDEN_DIR, id, "frames.json"), "utf8"),
    ) as FrameHashes;
    assert.equal(frames.hashes.length, frames.frames[1] - frames.frames[0], id);
    assert.equal(frames.context, "atelier 2026-10-24 frame hash v1");
    assert.equal(pair.reference === undefined, pair.anchor === "no_reference", id);
  }
  assert.equal(ready, 3, "three pairs: 0007's titles, 0008's lock-up, the designer's film");
});

test("every reference measurement is a feature of the golden film it is compared with", () => {
  for (const id of ["0007-launch-titles", "0008-closing-lockup"]) {
    const dir = join(GOLDEN_DIR, id);
    const film = readFilm(
      JSON.parse(readFileSync(join(dir, "document.json"), "utf8")),
      JSON.parse(readFileSync(join(dir, "telemetry.json"), "utf8")),
    );
    const own = features(film);
    const reference = JSON.parse(
      readFileSync(join(dir, "reference.json"), "utf8"),
    ) as ReferenceMeasures;
    for (const [key, m] of Object.entries(reference.measures)) {
      assert.ok(key in own, `${id}: ${key} is not a feature`);
      assert.equal(own[key]?.unit, m.unit, `${id}: ${key}'s unit`);
      assert.ok(m.source.length > 0, `${id}: ${key} has a source`);
    }
  }
});

test("canonical files round six decimals and reject what is not a number", () => {
  assert.equal(q6(1 / 3), 0.333333);
  assert.equal(q6(-0), 0);
  assert.equal(
    canonical({ b: 1, a: [2.0000004, { d: 1, c: 0 }] }),
    '{\n  "a": [\n    2,\n    {\n      "c": 0,\n      "d": 1\n    }\n  ],\n  "b": 1\n}\n',
  );
  assert.throws(() => q6(Number.NaN), /not a finite number/);
});

test("every derived file is the same on two builds and equal to the committed one", () => {
  const first = buildReportsForTest();
  const second = buildReportsForTest();
  for (const [path, text] of Object.entries(first)) {
    assert.equal(second[path], text, `${path}: two builds differ`);
    assert.equal(
      readFileSync(join(REPO_ROOT, "evals", path), "utf8"),
      text,
      `${path}: stale; run \`node evals/scripts/verify.ts --write\``,
    );
  }
});
