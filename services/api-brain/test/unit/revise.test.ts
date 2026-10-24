// How a revision addresses the script (ADR 0076's second measurement): the text as given, or,
// when that does not occur once, the text with its `\uXXXX` escapes read as letters.

import assert from "node:assert/strict";
import { test } from "node:test";
import { addressed } from "../../src/tools/session.ts";

const script = 'kart.enter({ because: "Ad, değişen tek kareden doğar" });\nconst değişen = 1;\n';

test("the text as given addresses the script when it occurs once", () => {
  const edit = { find: "doğar", replace: "büyür" };
  assert.deepEqual(addressed(script, edit), edit);
});

test("an escaped letter is read as the letter, in find and replace alike", () => {
  const edit = { find: "kareden do\\u011far", replace: "kareden b\\u00fcy\\u00fcr" };
  assert.deepEqual(addressed(script, edit), { find: "kareden doğar", replace: "kareden büyür" });
});

test("a text that occurs twice, or not at all, addresses nothing", () => {
  assert.equal(addressed(script, { find: "de\\u011fi\\u015fen", replace: "x" }), undefined);
  assert.equal(addressed(script, { find: "yok", replace: "x" }), undefined);
  assert.equal(addressed(script, { find: "", replace: "x" }), undefined);
});
