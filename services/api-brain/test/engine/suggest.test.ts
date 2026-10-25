// The director's answer to the desktop (ADR 0099) on the engine core, with a scripted model (no
// network): the document rebuilds to the state the desktop sent; the editor reads the request,
// writes each change as its own record by its agent, and the answer carries them; a change the
// pipeline refuses comes back to the editor; a request it cannot write is declined.
// Needs `build:engine`.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { loadSet } from "@atelier/directives/ci";
import type { BrainRequest } from "@atelier/types/desktop";
import { Core } from "../../src/engine/core.ts";
import { Ledger, Model } from "../../src/model/client.ts";
import {
  birthOf,
  type DocumentValue,
  PatchError,
  PatchSession,
  suggest,
} from "../../src/suggest.ts";
import { message, scripted, text, toolUse } from "../unit/fake.ts";

const core = Core.load();
const set = await loadSet(new URL("../../../../directives/", import.meta.url));
const doc = JSON.parse(
  readFileSync(
    new URL("../../../../crates/atelier-engine/tests/frames/first-frame.json", import.meta.url),
    "utf8",
  ),
) as DocumentValue;

/** The state the document rebuilds to in the core: the desktop's state hash of the same value. */
function stateOf(d: DocumentValue): { canonical: string; hash: string } {
  const outcome = core.log([
    {
      op_id: "00000000-0000-7000-8000-000000000001",
      document_id: "00000000-0000-7000-8000-000000000002",
      branch_id: "00000000-0000-7000-8000-000000000003",
      parent_seq: 0,
      actor: { kind: "user", id: "local" },
      hlc: { ms: 0, counter: 0 },
      schema_ver: d.schema,
      ...birthOf(d),
    } as never,
  ]);
  assert.ok("accepted" in outcome, JSON.stringify(outcome));
  return outcome.accepted;
}

test("the document rebuilds byte for byte, and another state is refused", () => {
  const { canonical, hash } = stateOf(doc);
  assert.deepEqual(JSON.parse(canonical), doc, "the same value: the same canonical bytes");
  const s = new PatchSession(core, doc, hash, "editor@1");
  assert.equal(s.base.hash, hash);
  assert.throws(() => new PatchSession(core, doc, "f".repeat(64), "editor@1"), PatchError);
});

const set_ = (path: string, px: number): string =>
  JSON.stringify({ type: "set", payload: { path, value: { px } } });

function request(words: string): BrainRequest {
  return {
    id: "r1",
    document: doc as unknown as BrainRequest["document"],
    state: stateOf(doc).hash,
    ask: { kind: "say", words },
    place: { frame: 12, ms: 400, layer: "mark", scene: "film" },
  };
}

test("each change is its own record by the editor; a refused one goes back to it", async () => {
  const api = scripted([
    message(
      [
        toolUse("t1", "reading", {
          most_likely: "işaret 20 px sağa ve 10 px büyük",
          alternative: "işaret yalnızca 20 px sağa",
        }),
        toolUse("t2", "apply_ops", {
          reading: 1,
          label: "işaret 20 px sağa",
          ops: set_("nodes/mark/props/x", 660),
        }),
        toolUse("t3", "apply_ops", {
          reading: 1,
          label: "yok",
          ops: set_("nodes/nowhere/props/x", 1),
        }),
      ],
      "tool_use",
    ),
    message(
      [
        toolUse("t4", "apply_ops", {
          reading: 1,
          label: "işaret 10 px büyük",
          ops: set_("nodes/mark/props/size", 250),
        }),
        toolUse("t5", "apply_ops", {
          reading: 2,
          label: "işaret 20 px sağa",
          ops: set_("nodes/mark/props/x", 660),
        }),
        toolUse("t6", "lint", { reading: 1 }),
        toolUse("t7", "lint", { reading: 2 }),
      ],
      "tool_use",
    ),
    message([text("iki okuma hazır")]),
  ]);
  const model = new Model(api, new Ledger());
  const { reply, loop } = await suggest({ model, core, set, request: request("işaret sağa") });
  assert.equal(reply.id, "r1");
  assert.equal(reply.answer.kind, "proposed");
  if (reply.answer.kind !== "proposed") return;
  assert.equal(reply.answer.proposals.length, 2);
  const [first, second] = reply.answer.proposals;
  assert.equal(first?.actor, "editor@1");
  assert.deepEqual(
    first?.changes.map((c) => c.label),
    ["işaret 20 px sağa", "işaret 10 px büyük"],
    "the refused change is not in the answer",
  );
  assert.equal(second?.changes.length, 1);
  assert.match(
    loop?.calls.find((c) => c.input && (c.input as { label?: string }).label === "yok")?.result ??
      "",
    /^rejected/,
  );
  assert.equal(reply.cost.calls, 3, "every model call of the request");
  assert.ok(reply.cost.usd > 0);
  // The editor's role and its cache layers: ADR 0075's, unchanged; the operations' grammar is
  // `spec/04` §2–§3, verbatim, in the cached context.
  const first_request = api.requests[0];
  const context = JSON.stringify(first_request?.messages[0]);
  assert.ok(context.includes("## 2. Operasyon türleri") && context.includes("## 3. Yollar"));
  assert.equal(first_request?.model, "claude-opus-5-5");
  assert.equal(first_request?.output_config?.effort, "medium");
});

test("a request the editor cannot write here is declined in words", async () => {
  const api = scripted([
    message([toolUse("t1", "decline", { why: "Belgede ses yok; müzik eklenemez." })], "tool_use"),
    message([text("reddedildi")]),
  ]);
  const { reply } = await suggest({
    model: new Model(api, new Ledger()),
    core,
    set,
    request: request("müziği aç"),
  });
  assert.deepEqual(reply.answer, { kind: "declined", words: "Belgede ses yok; müzik eklenemez." });
});

test("a document that does not rebuild to the state sent fails without a model call", async () => {
  const api = scripted([]);
  const { reply } = await suggest({
    model: new Model(api, new Ledger()),
    core,
    set,
    request: { ...request("x"), state: "f".repeat(64) },
  });
  assert.equal(reply.answer.kind, "failed");
  assert.equal(api.requests.length, 0);
  assert.equal(reply.cost.calls, 0);
});
