// The four returns through one film session (ADR 0051 §5, ADR 0075): a script compiles in the
// sandbox, the engine core accepts it, the linter reads it, the plans and claims are read on the
// solved timeline; a rejection comes back on the script's lines; a revision fixes it.
// Needs `build:engine`.

import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import type { MotionSpec } from "@atelier/types/agent";
import { Core } from "../../src/engine/core.ts";
import { envelopeFor } from "../../src/pipeline.ts";
import { FilmSession } from "../../src/tools/session.ts";

const brain = new URL("../../", import.meta.url);
const examples = new URL("../../packages/sdk/examples/", brain);
const core = Core.load();
const read = (name: string): string => readFileSync(new URL(`${name}.ts`, examples), "utf8");

const made: string[] = [];
after(() => {
  for (const dir of made) {
    rmSync(dir, { recursive: true, force: true });
  }
});

function session(): FilmSession {
  // Inside the package, so the script's `@atelier/sdk` import resolves for tsc.
  const runs = fileURLToPath(new URL("runs/", brain));
  mkdirSync(runs, { recursive: true });
  const dir = mkdtempSync(join(runs, "test-"));
  made.push(dir);
  return new FilmSession(core, dir, envelopeFor("a".repeat(64), "motion-designer@1"));
}

test("a script compiles, is accepted, lints clean and its plans are read on the timeline", () => {
  const s = session();
  const compiled = s.compile({ script: read("02-kart-basliktan-sonra"), claims: [] });
  assert.equal(compiled.kind, "compiled", JSON.stringify(compiled));
  const applied = s.apply();
  assert.ok(applied.kind === "accepted", JSON.stringify(applied));
  // The actor is the agent; the state hash is the golden one (the envelope is outside it).
  assert.equal(applied.hash, "fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e");
  const lint = s.lint();
  assert.ok(lint.kind === "findings" && lint.findings.length === 0);

  const plan = (bound: "at_least" | "exactly"): MotionSpec => ({
    kind: "plan",
    shot: "s1",
    by: "director@1",
    events: [],
    critiques: [],
    relations: [
      {
        a: { element: "card", edge: "start" },
        b: { element: "title", edge: "start" },
        bound,
        offset_ms: { num: 0, den: 1 },
      },
    ],
  });
  s.plans = [plan("at_least")];
  const held = s.telemetry();
  assert.ok(held.kind === "timing" && held.critiques === 0, JSON.stringify(held));
  s.plans = [plan("exactly")];
  const missed = s.telemetry();
  assert.ok(missed.kind === "timing" && missed.critiques === 1, JSON.stringify(missed));
});

test("a rejection comes back on the script's lines and a revision fixes it", () => {
  const s = session();
  assert.equal(s.compile({ script: read("04-celiski"), claims: [] }).kind, "compiled");
  const rejected = s.apply();
  assert.ok(rejected.kind === "rejected", JSON.stringify(rejected));
  assert.equal(rejected.rejection.code, "infeasible");
  // The shot's timing is placed on the call that wrote it, as the Node host places it.
  assert.match(rejected.text, /timing:s2 {2}script:92:19/);
  assert.match(rejected.text, /reading:closing {2}script:100:5/);
  // Nothing new compiled: lint and telemetry say so instead of reading an old document.
  assert.equal(s.lint().kind, "nothing");

  const revised = s.revise([{ find: "fixed(beats(4))", replace: "fixed(beats(8))" }], []);
  assert.equal(revised.kind, "compiled", JSON.stringify(revised));
  assert.equal(s.apply().kind, "accepted");
  const missing = s.revise([{ find: "fixed(beats(4))", replace: "x" }], []);
  assert.equal(missing.kind, "invalid");
});

test("tsc's diagnostics come back with their lines and nothing is applied", () => {
  const s = session();
  const broken = read("01-tek-baslik").replace('f.color("color.ink"', 'f.colr("color.ink"');
  const r = s.compile({ script: broken, claims: [] });
  assert.ok(r.kind === "diagnostics", JSON.stringify(r));
  assert.equal(r.diagnostics[0]?.line, 6);
  assert.equal(s.apply().kind, "nothing");
});

test("an unreadable revision leaves the working script as it was", () => {
  const s = session();
  assert.equal(s.compile({ script: read("02-kart-basliktan-sonra"), claims: [] }).kind, "compiled");
  assert.equal(s.apply().kind, "accepted");
  const edit = [{ find: '"Film kendini yeniden çözer"', replace: '"Film yeniden kurulur"' }];
  const badClaim = {
    id: "c",
    shot: "s2",
    origin: "correction" as const,
    because: "",
    relation: {
      a: { element: "closing", edge: "start" as const },
      b: { element: "card", edge: "end" as const },
      bound: "at_least" as const,
      offset_ms: { num: 0, den: 1 },
    },
  };
  // The empty reason breaks the claim's grammar: nothing was submitted.
  assert.equal(s.revise(edit, [badClaim]).kind, "invalid");
  // The same edit with a readable claim still finds its text, and the changed line is shown.
  const ok = s.revise(edit, [{ ...badClaim, because: "Kullanıcı istedi" }]);
  assert.ok(ok.kind === "compiled", JSON.stringify(ok));
  assert.ok(ok.lines?.some((l) => l.includes("Film yeniden kurulur")));
});

test("claims stated apart are read by their type, held, and kept through a revision", () => {
  const s = session();
  assert.equal(s.compile({ script: read("02-kart-basliktan-sonra"), claims: [] }).kind, "compiled");
  assert.equal(s.apply().kind, "accepted");
  const claim = {
    id: "c",
    shot: "s2",
    origin: "correction" as const,
    because: "",
    relation: {
      a: { element: "closing", edge: "start" as const },
      b: { element: "card", edge: "end" as const },
      bound: "at_least" as const,
      offset_ms: { num: 0, den: 1 },
    },
  };
  const refused = s.claim([claim]);
  assert.ok(
    refused.kind === "invalid" && refused.detail.includes("claims/0/"),
    JSON.stringify(refused),
  );
  assert.equal(s.claims.length, 0, "nothing held");
  assert.equal(s.claim([{ ...claim, because: "Kapanış karttan sonra" }]).kind, "held");
  // A revision without claims keeps them; the escaped letter still addresses the script.
  const edit = [
    { find: '"Film kendini yeniden \\u00e7\\u00f6zer"', replace: '"Film yeniden kurulur"' },
  ];
  const revised = s.revise(edit, []);
  assert.ok(revised.kind === "compiled", JSON.stringify(revised));
  assert.equal(s.apply().kind, "accepted");
  const t = s.telemetry();
  assert.ok(t.kind === "timing" && t.claims.some((c) => c.id === "c"), JSON.stringify(t));
});

test("the raw arm holds its claims as the SDK arm does", async () => {
  const { RawSession } = await import("../../src/experiment/raw.ts");
  const raw = new RawSession(core, envelopeFor("c".repeat(64), "editor@1"));
  const op = readFileSync(
    new URL("../../packages/sdk/examples/out/02-kart-basliktan-sonra.batch.json", brain),
    "utf8",
  );
  const claim = {
    id: "c",
    shot: "s2",
    origin: "script" as const,
    because: "",
    relation: {
      a: { element: "closing", edge: "start" as const },
      b: { element: "card", edge: "end" as const },
      bound: "at_least" as const,
      offset_ms: { num: 0, den: 1 },
    },
  };
  const refused = raw.applyOps(op, [claim]);
  assert.equal(refused.kind, "invalid");
  assert.equal(raw.log.length, 0, "nothing applied");
  assert.equal(raw.applyOps(op, [{ ...claim, because: "Kapanış karttan sonra" }]).kind, "accepted");
});

test("the raw arm states claims apart as the SDK arm does", async () => {
  const { RawSession } = await import("../../src/experiment/raw.ts");
  const raw = new RawSession(core, envelopeFor("d".repeat(64), "editor@1"));
  const claim = {
    id: "c",
    shot: "s2",
    origin: "script" as const,
    because: "",
    relation: {
      a: { element: "closing", edge: "start" as const },
      b: { element: "card", edge: "end" as const },
      bound: "at_least" as const,
      offset_ms: { num: 0, den: 1 },
    },
  };
  assert.equal(raw.claim([claim]).kind, "invalid");
  assert.equal(raw.claims.length, 0);
  assert.equal(raw.claim([{ ...claim, because: "Kapanış karttan sonra" }]).kind, "held");
  assert.equal(raw.claims.length, 1);
  assert.equal(raw.attempts.compile, 0, "a claim is not an authoring attempt");
});
