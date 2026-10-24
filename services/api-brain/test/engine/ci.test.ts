// The directive CI with the model author and a scripted model (ADR 0075 §11): the director's shot
// list and the motion designer's script per brief, run by the harness through tsc, the sandbox and
// the engine core with the agent as actor, counted as acceptances. The scripted author answers with
// the example scripts: 03 locks the product's name, which an agent's birth may not carry. No network;
// needs `build:engine`.

import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { BRIEFS, evaluate, loadSet } from "@atelier/directives/ci";
import { type Authored, coreApplier, modelAuthor, sandboxCompiler } from "../../src/ci-author.ts";
import { Core } from "../../src/engine/core.ts";
import { Model } from "../../src/model/client.ts";
import { envelopeFor } from "../../src/pipeline.ts";
import { message, scripted, text } from "../unit/fake.ts";

const root = new URL("../../../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");

test("the model author's scripts run through the harness and count as acceptances", async (t) => {
  const list = (
    JSON.parse(read("crates/atelier-perception/tests/agent/shot-list.json")) as {
      shot_list: unknown;
    }
  ).shot_list;
  const replies = BRIEFS.flatMap((b) => [
    message([text(JSON.stringify(list))]),
    message([
      text(JSON.stringify({ script: read(`packages/sdk/examples/${b.example}.ts`), claims: [] })),
    ]),
  ]);
  const api = scripted(replies);
  const model = new Model(api);
  const core = Core.load();
  const runs = fileURLToPath(new URL("../../runs/", import.meta.url));
  await mkdir(runs, { recursive: true });
  const dir = mkdtempSync(join(runs, "ci-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const authored: Authored[] = [];
  const set = await loadSet(new URL("directives/", root));
  const report = await evaluate(
    set,
    BRIEFS,
    modelAuthor(model, core, dir, authored),
    coreApplier(core),
    {
      envelope: envelopeFor(core.hash(set.hash), "motion-designer@1"),
      compile: sandboxCompiler,
      match: "accepted",
    },
  );
  assert.equal(report.match, "accepted");
  assert.deepEqual(
    report.results.map((r) => [r.example, r.met]),
    [
      ["01-tek-baslik", true],
      ["02-kart-basliktan-sonra", true],
      ["03-m2-0001-54-67", false],
      ["04-celiski", true],
      ["05-elle-sabitleme", true],
    ],
  );
  assert.match(report.results[2]?.detail ?? "", /locked/);
  assert.equal(authored.length, 5);
  assert.equal(model.ledger.calls.length, 10);
  assert.deepEqual(
    [...new Set(model.ledger.calls.map((c) => `${c.role}:${c.effort}`))],
    ["director:high", "motion-designer:medium"],
  );
});
