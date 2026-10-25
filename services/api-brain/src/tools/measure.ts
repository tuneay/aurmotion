// The timing part of a shot's measurement, from the solved timeline (ADR 0075): until telemetry
// (A3.2) reads the evaluated curves, the solver already knows when every motion starts and ends.
// Each motion becomes an event of its layer named by its slot, with an unclassified curve and no
// values; every layer is also seen from its entrance's start (or its own start) to its exit's end
// (or its own end), an event named `visible`.
// Element edges (a relation without a property) are therefore measured exactly, and a relation
// that names a property waits for telemetry and reads as unmeasured.

import type { Rational } from "@atelier/types";
import type { MotionEvent, MotionSpec } from "@atelier/types/agent";
import type { Timeline } from "../engine/core.ts";

interface Node {
  readonly kind: string;
  readonly parent?: string;
  readonly motions?: Record<string, { readonly role?: string }>;
}

/** The measurement of `shot`: one event per motion of every layer under it, in id order. */
export function measuredFromTimeline(
  canonical: string,
  timeline: Extract<Timeline, { timeline: unknown }>,
  shot: string,
): MotionSpec {
  const doc = JSON.parse(canonical) as { nodes: Record<string, Node> };
  const anchors = timeline.timeline.anchors;
  const under = (id: string): boolean => {
    let node = doc.nodes[id];
    while (node?.parent !== undefined) {
      if (node.parent === shot) {
        return true;
      }
      node = doc.nodes[node.parent];
    }
    return false;
  };
  const events: MotionEvent[] = [];
  for (const id of Object.keys(doc.nodes).sort()) {
    const node = doc.nodes[id];
    if (node?.kind !== "layer" || !under(id)) {
      continue;
    }
    const motions = node.motions ?? {};
    const slots = Object.keys(motions).sort();
    const enter = slots.find((k) => motions[k]?.role === "enter");
    const exit = slots.find((k) => motions[k]?.role === "exit");
    const seenFrom = anchors[enter === undefined ? `${id}.start` : `${id}.${enter}.start`];
    const seenTo = anchors[exit === undefined ? `${id}.end` : `${id}.${exit}.end`];
    if (seenFrom !== undefined && seenTo !== undefined) {
      events.push(event(id, "visible", seenFrom, seenTo));
    }
    for (const slot of slots) {
      const start = anchors[`${id}.${slot}.start`];
      const end = anchors[`${id}.${slot}.end`];
      if (start === undefined || end === undefined) {
        continue;
      }
      events.push(event(id, slot, start, end));
    }
  }
  events.sort((a, b) => compare(a.start_ms, b.start_ms) || a.element.localeCompare(b.element));
  return {
    kind: "measurement",
    shot,
    by: "atelier-solver@0",
    events,
    relations: [],
    critiques: [],
  };
}

function event(element: string, slot: string, start: Rational, end: Rational): MotionEvent {
  return {
    element,
    property: slot,
    start_ms: start,
    end_ms: end,
    from: 0,
    to: 0,
    unit: "permille",
    curve: "unclassified",
  };
}

function compare(a: Rational, b: Rational): number {
  return a.num * b.den - b.num * a.den;
}
