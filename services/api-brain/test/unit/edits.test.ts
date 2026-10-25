// The experiment's two readings of an edit's scope (ADR 0076): every changed path at the deepest
// level the documents differ, and the ones outside the paths the edit may change.

import assert from "node:assert/strict";
import { test } from "node:test";
import { changedPaths, outside } from "../../src/experiment/edits.ts";

const before = {
  nodes: {
    title: { props: { text: { text: "Bir" }, x: { px: 960 } }, motions: { enter: { curve: "a" } } },
    card: { props: { text: { text: "İki" } } },
  },
  constraints: { c: { delta: { ms: -120 } } },
};

test("a changed value is its deepest path; an added or removed key is its own", () => {
  const after = structuredClone(before) as typeof before & {
    constraints: Record<string, unknown>;
  };
  after.nodes.title.props.text.text = "Üç";
  after.constraints.c = { delta: { ms: -200 } };
  (after.constraints as Record<string, unknown>)["d"] = { delta: { ms: 0 } };
  delete (after.nodes as Record<string, unknown>)["card"];
  assert.deepEqual(changedPaths(before, after), [
    "constraints/c/delta/ms",
    "constraints/d",
    "nodes/card",
    "nodes/title/props/text/text",
  ]);
  assert.deepEqual(changedPaths(before, structuredClone(before)), []);
});

test("a scope is exact paths and prefixes; the rest is outside", () => {
  const changed = [
    "nodes/title/props/text/text",
    "constraints/c/delta/ms",
    "nodes/card/props/x/px",
  ];
  assert.deepEqual(outside(changed, ["nodes/title/props/text/", "constraints/"]), [
    "nodes/card/props/x/px",
  ]);
  assert.deepEqual(outside(["nodes/card"], ["nodes/card/"]), [], "a removed node is in its scope");
  assert.deepEqual(outside(changed, ["nodes/title/props/text/text"]), [
    "constraints/c/delta/ms",
    "nodes/card/props/x/px",
  ]);
});
