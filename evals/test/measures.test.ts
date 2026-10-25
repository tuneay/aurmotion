// The ratchet's diff, the portfolio's guard and counter, the secondary measures and the plan's
// reading, on the golden films and the recorded fixtures.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import {
  type AbPlan,
  type BrandKit,
  countDefaults,
  detectable,
  type Entry,
  earthMover,
  features,
  filmAt,
  REPO_ROOT,
  type ReferenceMeasures,
  ratchetDiff,
  readPlan,
  secondary,
  signature,
  similarity,
  totalVariation,
} from "./helpers.ts";

const json = <T>(path: string) =>
  JSON.parse(readFileSync(join(REPO_ROOT, "evals", path), "utf8")) as T;

test("a golden film diffed against its own pair is the same everywhere", () => {
  const film = filmAt("golden/0007-launch-titles");
  const own = features(film);
  const diff = ratchetDiff(
    "0007",
    own,
    json<ReferenceMeasures>("golden/0007-launch-titles/reference.json"),
    own,
    film.frame_ms,
  );
  assert.equal(diff.summary.closer + diff.summary.farther + diff.summary.differs, 0);
  assert.equal(diff.summary.missing, 0);
});

test("the generic challenger stands farther from 0007 than the golden on cuts, entrances and holds", () => {
  const golden = filmAt("golden/0007-launch-titles");
  const challenger = filmAt("fixtures/challenger-0007");
  const diff = ratchetDiff(
    "0007",
    features(golden),
    json<ReferenceMeasures>("golden/0007-launch-titles/reference.json"),
    features(challenger),
    challenger.frame_ms,
  );
  const at = (key: string) => diff.lines.find((l) => l.key === key)?.standing;
  assert.equal(at("s1.cut"), "farther");
  assert.equal(at("s1.e1.hold"), "farther");
  assert.equal(at("s2.e2.after_first"), "farther");
  assert.equal(at("s1.e1.enter.x"), "missing", "no momentum entrance");
  assert.equal(at("s1.e1.exit.x"), "same");
  assert.equal(diff.summary.closer, 0);
});

test("a standing is read against the golden's own distance from the reference", () => {
  const f = (value: number) => ({ value, unit: "ms" as const });
  const reference: ReferenceMeasures = {
    source: "t",
    fps: 30,
    measures: { cut: { value: 1000, unit: "ms", source: "t" } },
    unmatched: [],
  };
  const read = (c: number) =>
    ratchetDiff("t", { cut: f(1100) }, reference, { cut: f(c) }, 1000 / 30).lines[0]?.standing;
  assert.equal(read(1000), "closer");
  assert.equal(read(1080), "same");
  assert.equal(read(900), "same");
  assert.equal(read(1200), "farther");
  assert.equal(
    ratchetDiff("t", { a: f(10) }, undefined, { a: f(40) }, 33).lines[0]?.standing,
    "matches",
  );
  assert.equal(
    ratchetDiff("t", { a: f(10) }, undefined, { a: f(50) }, 33).lines[0]?.standing,
    "differs",
  );
});

test("distances are shares: identical films are 1 alike, the bounds hold", () => {
  assert.equal(totalVariation({ a: 1 }, { b: 1 }), 1);
  assert.equal(totalVariation({ a: 0.5, b: 0.5 }, { a: 0.5, b: 0.5 }), 0);
  assert.equal(earthMover([0.5], [0.5]), 0);
  assert.ok(Math.abs(earthMover([0], [1]) - 1) < 1e-12);
  const entry = (dir: string): Entry => ({
    id: dir,
    brand: "aurmotion",
    film: filmAt(dir),
    document: json(`${dir}/document.json`),
  });
  const s = signature(entry("golden/0007-launch-titles"));
  assert.equal(similarity(s, s).overall, 1);
  assert.equal(s.motion.typography_only, 1, "0007's titles are type and nothing else (GRS-09)");
  const film1 = signature(entry("fixtures/film-1"));
  assert.ok(film1.motion.typography_only > 0.9, "film-1 is codes on a gradient (brain review §1)");
});

test("the counter flags a choice above 30 % of the last 20 projects, unless the brand owns it", () => {
  const entry: Entry = {
    id: "x",
    brand: "aurmotion",
    film: filmAt("golden/0007-launch-titles"),
    document: json("golden/0007-launch-titles/document.json"),
  };
  const kit: BrandKit = {
    brand: "aurmotion",
    fonts: ["cd9f2c1750ab4ce6ec421198723606eab73756a193766bffd7dfd9fb5b5faad8"],
    colors: [],
    signatures: [],
  };
  const projects = Array.from({ length: 25 }, (_, i) => ({
    entry,
    kit: i % 2 === 0 ? kit : undefined,
  }));
  const reading = countDefaults(projects);
  assert.equal(reading.window, 20);
  const font = reading.counted.find((c) => c.choice.startsWith("font:"));
  assert.equal(font?.share, 1);
  assert.equal(font?.exempt, false, "not every project's kit owns it");
  assert.equal(font?.default, true);
  const owned = countDefaults(projects.map((p) => ({ ...p, kit })));
  assert.equal(owned.counted.find((c) => c.choice.startsWith("font:"))?.default, false);
  assert.equal(owned.coefficient, null);
});

test("the secondary measures read the golden films and film-1's record", () => {
  const challenger = secondary("c", filmAt("fixtures/challenger-0007"), undefined, undefined);
  assert.equal(challenger.entrance_bundle_share, 1, "every card enters the same way: HRK-21");
  assert.equal(challenger.declared_bond_share, 0);
  assert.equal(challenger.fabricated_data, null, "not counted is not zero");
  const lockup = secondary("l", filmAt("golden/0008-closing-lockup"), undefined, undefined);
  assert.ok(lockup.object_layer_share !== null && lockup.object_layer_share > 0);
  assert.equal(lockup.l1.warning["HRK-16"], 3);
  assert.equal(lockup.focus_height_share, "unmeasured");
});

test("the lean plan makes 7 films, reuses film-1 and cannot decide alone", () => {
  const plan = json<AbPlan>("plans/ab-v1-v2.json");
  const r = readPlan(plan);
  assert.deepEqual(r.films, { make: 7, reused: 1 });
  assert.equal(r.comparisons, 4);
  assert.equal(r.anchor_comparisons, 3);
  assert.equal(r.asks_per_judge, 14);
  assert.equal(r.judges.deciding, 1);
  assert.equal(r.independent_judge, true, "the founder is outside the author's family");
  assert.equal(r.power.required, 194, "ADR 0053 §7");
  assert.equal(r.power.decisive, false);
  assert.equal(r.power.detectable, 1, "four judgments detect no preference below certainty");
  assert.equal(detectable(194), 0.6);
  assert.deepEqual(r.blocked, []);
  // Films: A for three briefs (film-1 reused for the fourth), B for four.
  assert.ok(Math.abs((r.cost_usd.films[0] ?? 0) - (3 * 2.068482 + 4 * 4)) < 1e-9);
  assert.ok((r.cost_usd.total[1] ?? 0) < 31);
  assert.equal(r.cost_usd.calibration, 0, "no model judge decides, none is calibrated");
  const onlyClaude = {
    ...plan,
    judges: [{ id: "opus", kind: "model" as const, model: "claude-opus-5-5", decides: true }],
  };
  assert.equal(readPlan(onlyClaude).independent_judge, false);
});
