// The real directive set: it loads, its pins are fresh, every cited rule code is in the research
// report, every craft number has a source, the constitution covers FELSEFE's zero-tolerance list
// and its thirteen principles, every role has the seven sections of docs/direktif-mimarisi.md
// §3, and the motion designer's example is a script that typechecks and compiles.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import {
  actorId,
  checkSet,
  citedCodes,
  loadSet,
  researchCodes,
  typecheck,
  unknownCodes,
  unsourcedNumbers,
} from "@atelier/directives/ci";
import { runScript } from "@atelier/sdk/node";

const root = new URL("../", import.meta.url);
const repo = new URL("../../", import.meta.url);
const set = await loadSet(root);
const byId = new Map(set.files.map((f) => [f.header.id, f]));
const file = (id: string) => {
  const found = byId.get(id);
  assert.ok(found !== undefined, id);
  return found;
};

test("the set has the constitution, five craft files and six roles, all at version 1", () => {
  assert.deepEqual(
    set.files.map((f) => [f.header.id, f.header.layer, f.header.version]),
    [
      ["constitution", 1, 1],
      ["craft-anti-slop", 2, 1],
      ["craft-composition", 2, 1],
      ["craft-motion", 2, 1],
      ["craft-sound", 2, 1],
      ["craft-typography", 2, 1],
      ["art-director", 3, 1],
      ["critic", 3, 1],
      ["director", 3, 1],
      ["editor", 3, 1],
      ["judge", 3, 1],
      ["motion-designer", 3, 1],
    ],
  );
  assert.deepEqual(checkSet(set), []);
  for (const f of set.files) {
    assert.equal(f.header.owner, "founder", f.path);
    if (f.header.layer === 3) {
      assert.equal(f.header.requires.length, 6, `${f.path} pins every lower directive`);
      assert.match(actorId(f), /^[a-z-]+@1$/);
    }
  }
});

test("every cited rule code is a row of the research report", async () => {
  const known = await researchCodes(new URL("docs/arastirma/01-motion-design-ve-ai-slop.md", repo));
  const cited = citedCodes(set);
  assert.deepEqual(unknownCodes(cited, known), []);
  assert.ok(cited.size >= 90, `${cited.size} codes cited`);
});

test("every number in the craft handbook has a source on its line", () => {
  assert.deepEqual(unsourcedNumbers(set), []);
});

test("the constitution covers FELSEFE's zero-tolerance codes and thirteen principles", async () => {
  const felsefe = await readFile(new URL("FELSEFE.md", repo), "utf8");
  const start = felsefe.indexOf('## "AI slop" tanımı');
  const end = felsefe.indexOf("## Daha iyisi döngüsü");
  assert.ok(start > 0 && end > start);
  const codes = new Set(felsefe.slice(start, end).match(/[A-Z]{3}-[0-9]{2}/g));
  assert.ok(codes.size >= 40);
  const constitution = file("constitution").body;
  for (const code of codes) {
    assert.ok(constitution.includes(code), `${code} is in the constitution`);
  }
  const principles = [...constitution.matchAll(/^### (\d+)\. /gm)].map((m) => Number(m[1]));
  assert.deepEqual(
    principles,
    Array.from({ length: 13 }, (_, i) => i + 1),
  );
  for (const level of ["L0", "L1", "L2", "L3", "L4", "L5"]) {
    assert.ok(constitution.includes(`| ${level} |`), level);
  }
});

test("every role has the seven sections, in order", () => {
  const sections = [
    "## Identity",
    "## Inputs",
    "## Output",
    "## Quality bar",
    "## Principles",
    "## Examples",
    "## Self-check",
  ];
  for (const f of set.files.filter((f) => f.header.layer === 3)) {
    let at = -1;
    for (const section of sections) {
      const next = f.body.indexOf(`\n${section}\n`, at + 1);
      assert.ok(next > at, `${f.path}: ${section} after the previous section`);
      at = next;
    }
    assert.ok(f.body.includes("film's language"), `${f.path} says the film's language is separate`);
  }
});

test("the motion designer teaches the SDK, not raw operations", async () => {
  const body = file("motion-designer").body;
  for (const raw of ["insert_node", "move_node", '"type": "set"', "payload"]) {
    assert.equal(body.includes(raw), false, raw);
  }
  for (const surface of ["script((f)", "f.constraint(", ".enter({", ".snap(", "f.lock("]) {
    assert.ok(body.includes(surface), surface);
  }
  const block = /```ts\n(.*?)```/s.exec(body)?.[1];
  assert.ok(block !== undefined, "the directive has one ts block");
  const fixture = fileURLToPath(new URL("fixtures/motion-designer-example.ts", root));
  const text = await readFile(fixture, "utf8");
  assert.equal(text.split("\n").slice(2).join("\n"), block, "the fixture is the directive's block");
  assert.deepEqual(typecheck(fixture), []);
  const { op } = await runScript(fixture);
  assert.equal(op.type, "batch");
});
