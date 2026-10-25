// The model line (ADR 0075): Opus 5.5 for every role, the role's effort, the cache layout of the
// directive layers, strict schemas cut from the generated agent schema, the tool loop.

import assert from "node:assert/strict";
import { test } from "node:test";
import { loadSet } from "@atelier/directives/ci";
import { NO_INPUT, toolLoop } from "../../src/agents/loop.ts";
import { EFFORT, Ledger, MODEL, Model, PRICE, StopError } from "../../src/model/client.ts";
import { opening, system } from "../../src/model/prompt.ts";
import { strictSchema } from "../../src/model/schema.ts";
import { message, scripted, text, toolUse } from "./fake.ts";

const set = await loadSet(new URL("../../../../directives/", import.meta.url));

test("every call is Opus 5.5 at its role's effort, streamed to a ceiling", async () => {
  const api = scripted([message([text("{}")]), message([text("{}")])]);
  const model = new Model(api);
  await model.call("director", "a", { messages: [{ role: "user", content: "x" }] });
  await model.call("motion-designer", "b", { messages: [{ role: "user", content: "x" }] });
  assert.deepEqual(
    api.requests.map((r) => [r.model, r.output_config?.effort]),
    [
      [MODEL, "high"],
      [MODEL, "medium"],
    ],
  );
  assert.equal(MODEL, "claude-opus-5-5");
  assert.deepEqual(EFFORT, {
    director: "high",
    "art-director": "high",
    "motion-designer": "medium",
    editor: "medium",
    "swap-reader": "low",
  });
  assert.ok(
    api.requests.every((r) => r.tool_choice === undefined || r.tool_choice.type === "auto"),
  );
});

test("a refusal or the token ceiling stops the agent; nothing reads a cut answer", async () => {
  const api = scripted([message([], "refusal"), message([text("{")], "max_tokens")]);
  const model = new Model(api);
  await assert.rejects(model.call("director", "a", { messages: [] }), StopError);
  await assert.rejects(model.call("director", "b", { messages: [] }), StopError);
  assert.equal(model.ledger.calls.length, 2, "a stopped call is still counted and paid");
});

test("the ledger prices tokens at Opus 5.5's list prices", () => {
  const ledger = new Ledger();
  const call = ledger.record("director", "p", "high", message([]), 10);
  // 100 input, 50 output, 1000 cache read.
  const expected = (100 * PRICE.input + 50 * PRICE.output + 1000 * PRICE.cacheRead) / 1_000_000;
  assert.equal(call.usd, expected);
  assert.equal(call.thinking, 20);
});

test("layers 1–2 are the same bytes for every role and every layer closes a cache breakpoint", () => {
  const director = system(set, "director");
  const designer = system(set, "motion-designer");
  assert.equal(director.length, 2);
  assert.equal(director[0]?.text, designer[0]?.text, "the shared prefix is one cache entry");
  assert.notEqual(director[1]?.text, designer[1]?.text);
  for (const block of [...director, ...designer]) {
    assert.deepEqual(block.cache_control, { type: "ephemeral", ttl: "1h" });
  }
  assert.ok(director[0]?.text.startsWith('<directive id="constitution"'));
  assert.ok(director[1]?.text.includes('id="director" version="1"'));
  const first = opening("context", "task");
  assert.ok(Array.isArray(first.content));
  const [context, task] = first.content as Array<{ text: string; cache_control?: unknown }>;
  assert.deepEqual(context?.cache_control, { type: "ephemeral", ttl: "1h" });
  assert.equal(task?.cache_control, undefined, "the task is never cached alone");
});

test("strict schemas keep the generated types and drop only what strict mode cannot say", () => {
  for (const [root, omit] of [
    ["Routes", ["brief"]],
    ["ShotList", []],
    ["Look", []],
    ["SwapAnswer", []],
    ["Submission", []],
  ] as const) {
    const schema = strictSchema(root, omit);
    const textual = JSON.stringify(schema);
    for (const word of ["pattern", "minLength", "maxLength", "oneOf", '"format":"int64"']) {
      assert.ok(!textual.includes(word), `${root}: ${word}`);
    }
    interface Node {
      type?: unknown;
      properties?: unknown;
      additionalProperties?: unknown;
    }
    const objects: Node[] = [];
    (function walk(node: unknown): void {
      if (typeof node === "object" && node !== null) {
        const n = node as Node;
        if (n.type === "object" && n.properties !== undefined) {
          objects.push(n);
        }
        for (const v of Object.values(n)) {
          walk(v);
        }
      }
    })(schema);
    assert.ok(objects.length > 0);
    assert.ok(
      objects.every((o) => o.additionalProperties === false),
      root,
    );
  }
  const routes = strictSchema("Routes", ["brief"]) as { properties: object; required: string[] };
  assert.ok(!("brief" in routes.properties));
  assert.deepEqual(routes.required, ["routes"]);
  // JsonValue recurses; its leaf ends the recursion.
  const list = JSON.stringify(strictSchema("ShotList"));
  assert.ok(list.includes("JsonValue__leaf"));
  // A plan without the fields the brain fills: the critiques and their recursion are gone.
  const plan = strictSchema("ShotList", [], { MotionSpec: ["by", "critiques", "events"] }) as {
    $defs: Record<string, { properties?: object }>;
  };
  assert.deepEqual(Object.keys(plan.$defs["MotionSpec"]?.properties ?? {}).sort(), [
    "kind",
    "relations",
    "shot",
  ]);
  assert.ok(!JSON.stringify(plan).includes("JsonValue"));
  // A look's tokens narrowed to the kinds its gate allows.
  const look = JSON.stringify(
    strictSchema("Look", [], {}, { Token: ["color", "palette", "type"] }),
  );
  assert.ok(look.includes('"const":"palette"') && !look.includes('"const":"spring"'));
});

test("the tool loop runs every call in order, answers in one message, and nudges an early stop", async () => {
  const api = scripted([
    message([toolUse("t1", "first", {}), toolUse("t2", "second", {})], "tool_use"),
    message([text("done")]),
    message([text("done now")]),
  ]);
  const order: string[] = [];
  let finished = false;
  const end = await toolLoop({
    model: new Model(api),
    role: "motion-designer",
    purpose: "test",
    system: [],
    messages: [{ role: "user", content: "go" }],
    tools: [
      {
        name: "first",
        description: "",
        schema: NO_INPUT,
        run: () => {
          order.push("first");
          return "1";
        },
      },
      {
        name: "second",
        description: "",
        schema: NO_INPUT,
        run: () => {
          order.push("second");
          if (api.requests.length === 2) {
            finished = false;
          }
          return "2";
        },
      },
    ],
    pending: () => {
      if (!finished) {
        finished = true;
        return "not accepted";
      }
      return undefined;
    },
    maxTurns: 5,
  });
  assert.deepEqual(order, ["first", "second"]);
  assert.ok(end.done);
  assert.equal(end.turns, 3);
  // Turn 2's request carries both results in one user message after the assistant's calls.
  const second = api.requests[1];
  const last = second?.messages.at(-1);
  assert.ok(Array.isArray(last?.content) && last.content.length === 2);
  // Turn 3's request carries the nudge.
  assert.deepEqual(api.requests[2]?.messages.at(-1), {
    role: "user",
    content: "Not done yet: not accepted",
  });
  assert.ok(api.requests.every((r) => r.tools?.every((t) => "strict" in t && t.strict === true)));
});

test("a turn cut at the ceiling is asked again once, unchanged, and counted", async () => {
  const api = scripted([message([text("{")], "max_tokens"), message([text("done")])]);
  const end = await toolLoop({
    model: new Model(api),
    role: "motion-designer",
    purpose: "cut",
    system: [],
    messages: [{ role: "user", content: "go" }],
    tools: [],
    pending: () => undefined,
    maxTurns: 3,
  });
  assert.equal(end.cuts, 1);
  assert.ok(end.done);
  assert.deepEqual(api.requests[0]?.messages, api.requests[1]?.messages, "the same messages");
  const twice = scripted([message([], "max_tokens"), message([], "max_tokens")]);
  await assert.rejects(
    toolLoop({
      model: new Model(twice),
      role: "motion-designer",
      purpose: "cut",
      system: [],
      messages: [{ role: "user", content: "go" }],
      tools: [],
      pending: () => undefined,
      maxTurns: 3,
    }),
    StopError,
  );
});
