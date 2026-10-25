// The director's answer to the desktop (ADR 0099), without the core: the request in the editor's
// words (click and say, the feel sliders), the document as one birth batch.

import assert from "node:assert/strict";
import { test } from "node:test";
import type { BrainRequest } from "@atelier/types/desktop";
import { requestWords } from "../../src/agents/suggest.ts";
import { birthOf } from "../../src/tools/patch.ts";

const base: Omit<BrainRequest, "ask"> = {
  id: "r1",
  document: {},
  state: "0".repeat(64),
  place: { frame: 36, ms: 1200, layer: "kart", scene: "sh02" },
};

test("click and say: the user's words where they pointed", () => {
  const words = requestWords({ ...base, ask: { kind: "say", words: "kart biraz geç girsin" } });
  assert.equal(
    words,
    "The user points at frame 36 (1200 ms), layer `kart` selected, in scene `sh02` and asks: «kart biraz geç girsin»",
  );
});

test("the feel sliders: which feels and how far, two readings until the lexicon exists", () => {
  const words = requestWords({
    ...base,
    place: { frame: 0, ms: 0, scene: "film" },
    ask: {
      kind: "feel",
      feels: [
        { feel: "calm", steps: 1 },
        { feel: "premium", steps: 3 },
      ],
      scope: "film",
    },
  });
  assert.match(
    words,
    /^The user moves the feel sliders for the whole film: calmer \(a little\), more premium \(much\)\./,
  );
  assert.match(words, /two concrete readings/);
  assert.match(words, /no layer selected, no scene/);
});

test("a document is one batch: every node inserted, every root entry set", () => {
  const birth = birthOf({
    schema: 2,
    nodes: { film: { kind: "film" }, mark: { kind: "layer", parent: "film" } },
    constraints: { c: { kind: "order" } },
    tokens: { "color.ink": { kind: "color" } },
    assets: {},
    locks: {},
  }) as unknown as { type: string; payload: { ops: Array<{ type: string; payload: unknown }> } };
  assert.equal(birth.type, "batch");
  assert.deepEqual(
    birth.payload.ops.map((o) => o.type),
    ["insert_node", "insert_node", "set", "set"],
  );
  assert.deepEqual(birth.payload.ops[2]?.payload, {
    path: "tokens/color.ink",
    value: { kind: "color" },
  });
});
