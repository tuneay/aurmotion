// The timing part of a measurement (ADR 0075): every motion is an event named by its slot, and
// every layer is seen from its entrance's start (or its own start) to its exit's end (or its own
// end), an event named `visible`.

import assert from "node:assert/strict";
import { test } from "node:test";
import { measuredFromTimeline } from "../../src/tools/measure.ts";

const r = (num: number) => ({ num, den: 1 });
const doc = JSON.stringify({
  nodes: {
    film: { kind: "film" },
    s1: { kind: "scene", parent: "film" },
    strip: { kind: "layer", parent: "s1", motions: {} },
    card: {
      kind: "layer",
      parent: "s1",
      motions: { enter: { role: "enter" }, exit: { role: "exit" } },
    },
    code: { kind: "layer", parent: "s1", motions: { swap: { role: "swap" } } },
    other: { kind: "layer", parent: "s2", motions: {} },
  },
});
const timeline = {
  timeline: {
    anchors: {
      "strip.start": r(0),
      "strip.end": r(2400),
      "card.start": r(0),
      "card.end": r(2400),
      "card.enter.start": r(300),
      "card.enter.end": r(800),
      "card.exit.start": r(2000),
      "card.exit.end": r(2300),
      "code.start": r(0),
      "code.end": r(2400),
      "code.swap.start": r(1200),
      "code.swap.end": r(1500),
    },
    snaps: [],
  },
};

test("a shot's measurement: motions by slot, and when each layer is seen", () => {
  const m = measuredFromTimeline(doc, timeline, "s1");
  assert.equal(m.kind, "measurement");
  const seen = (element: string) =>
    m.events.find((e) => e.element === element && e.property === "visible");
  assert.deepEqual([seen("strip")?.start_ms, seen("strip")?.end_ms], [r(0), r(2400)]);
  assert.deepEqual([seen("card")?.start_ms, seen("card")?.end_ms], [r(300), r(2300)]);
  // A layer without an entrance is seen from its start, whatever changes inside it later.
  assert.deepEqual([seen("code")?.start_ms, seen("code")?.end_ms], [r(0), r(2400)]);
  assert.ok(m.events.some((e) => e.element === "code" && e.property === "swap"));
  assert.ok(!m.events.some((e) => e.element === "other"), "only the shot's layers");
});
