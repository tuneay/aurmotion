// The product-swap hard gate (ADR 0054 §2): the truth is read with another product's name by a
// blind reader that sees nothing else; "still true" refuses the shot, "not true" passes it.

import assert from "node:assert/strict";
import { test } from "node:test";
import type { ShotList } from "@atelier/types/agent";
import { draw, OTHERS, swapGate, swapName } from "../../src/agents/swap.ts";
import { Model } from "../../src/model/client.ts";
import { message, permissiveCore, scripted, text } from "./fake.ts";

const plan = (shot: string) => ({
  kind: "plan" as const,
  shot,
  by: "director@1",
  events: [],
  relations: [],
  critiques: [],
});

const list: ShotList = {
  route: "proof",
  narrative_contract: "Kullanıcı bir noktayı düzeltir, aurmotion yalnızca o noktayı değiştirir.",
  genre: "brand",
  shots: [
    {
      id: "s1",
      intent: "Vaadi söyle",
      product_truth: "aurmotion kapsam dışı karelerin hash eşitliğini raporlar",
      focus: "title",
      duration: { beats: 4, div: 1 },
      copy: ["Dokunulmayan piksel değişmez"],
      plan: plan("s1"),
    },
    {
      id: "s2",
      intent: "Zamanı göster",
      product_truth: "Ürün size zaman kazandırır",
      focus: "card",
      duration: { beats: 4, div: 1 },
      copy: ["Daha hızlı"],
      bond_in: "Kartın satırı aynı yerde kalır",
      plan: plan("s2"),
    },
  ],
};

test("the product's name is replaced in any case and before any suffix", () => {
  assert.equal(
    swapName("aurmotion'ın hash raporu", "aurmotion", "Ledgerly"),
    "Ledgerly'ın hash raporu",
  );
  assert.equal(
    swapName("Aurmotion ölçer; aurmotion kanıtlar", "aurmotion", "X"),
    "X ölçer; X kanıtlar",
  );
  assert.equal(
    swapName("Ürün size zaman kazandırır", "aurmotion", "X"),
    "X: Ürün size zaman kazandırır",
  );
});

test("the other product is drawn from the shot's hash, the same on every run", () => {
  const core = permissiveCore("0000000a".padEnd(64, "f"));
  assert.equal(draw(core, "s1", "t"), OTHERS[10 % OTHERS.length]);
  assert.deepEqual(draw(core, "s1", "t"), draw(core, "s1", "t"));
});

test("a yes from the blind reader refuses the shot; a no passes it", async () => {
  const api = scripted([
    message([text(JSON.stringify({ still_true: false, because: "Faturalama aracı kare ölçmez" }))]),
    message([text(JSON.stringify({ still_true: true, because: "Her ürün zaman kazandırır" }))]),
  ]);
  const model = new Model(api);
  const gate = await swapGate(model, permissiveCore(), list, "aurmotion");
  assert.deepEqual(
    gate.refused.map((v) => v.shot),
    ["s2"],
  );
  assert.equal(gate.verdicts.length, 2);
  // One blind call per shot, on the reader's role and effort.
  assert.equal(model.ledger.calls.length, 2);
  assert.deepEqual(
    model.ledger.calls.map((c) => [c.role, c.effort]),
    [
      ["swap-reader", "low"],
      ["swap-reader", "low"],
    ],
  );
});

test("the blind reader sees the swapped sentence and the other product, nothing else", async () => {
  const api = scripted([
    message([text(JSON.stringify({ still_true: false, because: "b" }))]),
    message([text(JSON.stringify({ still_true: false, because: "b" }))]),
  ]);
  await swapGate(new Model(api), permissiveCore(), list, "aurmotion");
  for (const request of api.requests) {
    const all = JSON.stringify([request.system, request.messages]);
    assert.ok(!all.includes("aurmotion"), "our product's name never reaches the reader");
    assert.ok(!all.includes("narrative_contract") && !all.includes("Vaadi"), "no brief, no plan");
    assert.ok(!all.includes("<directive"), "no directives");
    assert.equal(request.messages.length, 1);
    assert.equal(request.output_config?.format?.type, "json_schema");
  }
});

test("a field the brain fills, refused, stops the agent instead of asking the model again", async () => {
  const { ask } = await import("../../src/agents/structured.ts");
  const api = scripted([message([text(JSON.stringify({ routes: [] }))])]);
  const core = {
    hash: () => "0".repeat(64),
    check: () => ({
      invalid: [{ code: "missing_field", path: "routes", detail: "`brief` is required" }],
    }),
  } as unknown as Parameters<typeof ask>[0]["core"];
  await assert.rejects(
    ask({
      model: new Model(api),
      core,
      role: "director",
      purpose: "routes",
      system: [],
      messages: [{ role: "user", content: "x" }],
      variant: "routes",
      root: "Routes",
      omit: ["brief"],
      fill: (raw) => raw,
    }),
    /the brain filled/,
  );
  assert.equal(api.requests.length, 1, "no second call");
});
