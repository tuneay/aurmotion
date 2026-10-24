// A brief to a film with a scripted model (A4.2): routes, shot list, the swap gate, the look and
// the motion designer's four returns run on the real engine core and sandbox; the run leaves a
// document, an animatic and a provenance record. No network; needs `build:engine`.

import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { loadSet } from "@atelier/directives/ci";
import { Core } from "../../src/engine/core.ts";
import { Model } from "../../src/model/client.ts";
import { makeFilm } from "../../src/pipeline.ts";
import { message, scripted, text, toolUse } from "../unit/fake.ts";

const root = new URL("../../../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
const fixture = <T>(name: string, key: string): T =>
  (JSON.parse(read(`crates/atelier-perception/tests/agent/${name}`)) as Record<string, T>)[
    key
  ] as T;

test("a scripted brief becomes a document, an animatic and a provenance record", async (t) => {
  const route = (id: string, typicality: string) => ({
    id,
    premise: "Bir kural yazılır",
    metaphor: "Kural kendini çözer",
    narrative_contract: "Kullanıcı bir kural yazar, aurmotion çözer, film kurulur.",
    typicality,
    why: "Brief'in vaadi",
  });
  const script = read("packages/sdk/examples/02-kart-basliktan-sonra.ts");
  const api = scripted([
    message([
      text(
        JSON.stringify({ routes: [route("rules", "mid"), route("b", "high"), route("c", "low")] }),
      ),
    ]),
    message([text(JSON.stringify(fixture("shot-list.json", "shot_list")))]),
    message([
      text(
        JSON.stringify({ still_true: false, because: "Bir defter tutma uygulaması kısıt çözmez" }),
      ),
    ]),
    message([
      text(
        JSON.stringify({ still_true: false, because: "Bir not uygulaması filmi yeniden çözmez" }),
      ),
    ]),
    message([text(JSON.stringify(fixture("look.json", "look")))]),
    message(
      [
        toolUse("t1", "compile", { script, claims: [] }),
        toolUse("t2", "apply", {}),
        toolUse("t3", "lint", {}),
        toolUse("t4", "telemetry", {}),
      ],
      "tool_use",
    ),
    message([text("Kabul edildi.")]),
  ]);
  const runs = fileURLToPath(new URL("../../runs/", import.meta.url));
  await mkdir(runs, { recursive: true });
  const dir = mkdtempSync(join(runs, "pipeline-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const set = await loadSet(new URL("directives/", root));
  const model = new Model(api);
  const provenance = await makeFilm({
    model,
    core: Core.load(),
    set,
    brief: { text: "Marka filmi, 120 BPM.", language: "tr", product: "aurmotion" },
    brandKit: "font_display: Fraunces, OFL",
    dir,
  });
  assert.equal(provenance.done, true);
  assert.equal(provenance.chosen, "rules");
  assert.equal(
    provenance.document,
    "fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e",
  );
  assert.deepEqual(provenance.directives.actors, {
    director: "director@1",
    art_director: "art-director@1",
    motion_designer: "motion-designer@1",
  });
  assert.equal(provenance.directives.set, set.hash);
  assert.equal(model.ledger.calls.length, 7);
  assert.match(readFileSync(join(dir, "animatic.svg"), "utf8"), /^<svg /);
  assert.ok(readFileSync(join(dir, "document.json"), "utf8").startsWith('{"assets"'));
  // The birth record's actor is the motion designer's agent.
  const routes = JSON.parse(readFileSync(join(dir, "routes.json"), "utf8")) as { brief: string };
  assert.match(routes.brief, /^[0-9a-f]{64}$/);
  // The swap reader saw neither the product nor the brief.
  const swaps = api.requests.filter((r) =>
    JSON.stringify(r.system).includes("You judge one claim"),
  );
  assert.equal(swaps.length, 2);
  assert.ok(swaps.every((r) => !JSON.stringify(r.messages).includes("aurmotion")));
});
