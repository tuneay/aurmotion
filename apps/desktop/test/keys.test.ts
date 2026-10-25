// The panels' keyboard rule (keys.ts) by where the focus is: the transport keys reach
// playback from every control that does not need them (findings E2), esc gives the keyboard to
// the surface, and the order wraps around the surface's stop.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  around,
  command,
  type FocusTarget,
  focusedKind,
  inDragRegion,
  limiter,
} from "../src/keys.ts";

function el(tagName: string, attrs: Record<string, string> = {}, editable = false): FocusTarget {
  return { tagName, isContentEditable: editable, getAttribute: (name) => attrs[name] ?? null };
}

const plain = (key: string, shift = false) => ({ key, shift, meta: false });
const meta = (key: string, shift = false) => ({ key, shift, meta: true });

test("focus kinds", () => {
  assert.equal(focusedKind(null), "none");
  assert.equal(focusedKind(el("BODY")), "none");
  assert.equal(focusedKind(el("BUTTON", { "data-surface-stop": "" })), "none");
  assert.equal(focusedKind(el("BUTTON")), "control");
  assert.equal(focusedKind(el("DIV", { role: "option" })), "control");
  assert.equal(focusedKind(el("DIV", { role: "radio" })), "arrows");
  assert.equal(focusedKind(el("DIV", { role: "menuitem" })), "arrows");
  assert.equal(focusedKind(el("INPUT")), "text");
  assert.equal(focusedKind(el("INPUT", { type: "checkbox" })), "control");
  assert.equal(focusedKind(el("INPUT", { role: "spinbutton" })), "text");
  assert.equal(focusedKind(el("DIV", {}, true)), "text");
});

test("the transport keys reach playback from a focused button", () => {
  for (const focused of ["none", "control"] as const) {
    assert.deepEqual(command(plain("ArrowLeft"), focused), { kind: "step", frames: -1 });
    assert.deepEqual(command(plain("ArrowRight", true), focused), { kind: "step", frames: 10 });
    assert.deepEqual(command(plain("Home"), focused), { kind: "home" });
    assert.deepEqual(command(plain("End"), focused), { kind: "end" });
  }
});

test("a control that moves with arrows keeps them; a field keeps every plain key", () => {
  assert.equal(command(plain("ArrowLeft"), "arrows"), undefined);
  assert.equal(command(plain("Home"), "arrows"), undefined);
  for (const key of ["ArrowLeft", "Home", " ", "Escape"]) {
    assert.equal(command(plain(key), "text"), undefined);
  }
});

test("space plays only with nothing focused; a button presses with it", () => {
  assert.deepEqual(command(plain(" "), "none"), { kind: "toggle_play" });
  assert.equal(command(plain(" "), "control"), undefined);
});

test("esc gives the keyboard to the surface; command keys work outside fields", () => {
  assert.deepEqual(command(plain("Escape"), "control"), { kind: "focus_surface" });
  assert.deepEqual(command(plain("Escape"), "arrows"), { kind: "focus_surface" });
  assert.deepEqual(command(meta("z"), "control"), { kind: "undo" });
  assert.deepEqual(command(meta("z", true), "none"), { kind: "redo" });
  assert.equal(command(meta("z"), "text"), undefined);
  assert.deepEqual(command(meta("k"), "text"), { kind: "open_palette" });
});

test("command plus zooms in from the panels, where the web view keeps it from the menu", () => {
  assert.deepEqual(command(meta("="), "none"), { kind: "zoom", by: 1 });
  assert.deepEqual(command(meta("+", true), "control"), { kind: "zoom", by: 1 });
  assert.equal(command(meta("="), "text"), undefined);
  // ⌘− and ⌘0 reach the menu.
  assert.equal(command(meta("-"), "none"), undefined);
  assert.equal(command(meta("0"), "none"), undefined);
});

test("shift and the 1 key fit the sheet, whatever character the layout types", () => {
  const fit = { key: "!", code: "Digit1", shift: true, meta: false };
  assert.deepEqual(command(fit, "control"), { kind: "zoom", by: 0 });
  assert.equal(command(fit, "text"), undefined);
});

test("the order wraps around the surface's stop", () => {
  const order = ["open", "play", "scenes", "stop", "inspector", "status"];
  assert.equal(around(order, "stop", false), "inspector");
  assert.equal(around(order, "stop", true), "scenes");
  assert.equal(around(["stop", "open"], "stop", true), "open");
  assert.equal(around(["open"], "stop", false), null);
});

test("the error limiter lets a burst through once per window", () => {
  const ok = limiter(3, 1000);
  assert.deepEqual(
    [0, 1, 2, 3, 4].map((t) => ok(t)),
    [true, true, true, false, false],
  );
  assert.equal(ok(1000), true);
});

test("the whole title bar but its controls is a drag region", () => {
  const bar = el("HEADER", { "data-tauri-drag-region": "deep" });
  const title = el("SPAN");
  const button = el("BUTTON");
  assert.equal(inDragRegion([title, bar]), true);
  assert.equal(inDragRegion([bar]), true);
  assert.equal(inDragRegion([el("SPAN"), button, bar]), false);
  assert.equal(inDragRegion([el("DIV", { tabindex: "0" }), bar]), false);
  // A bare attribute moves the window only from the element itself (Tauri's rule).
  const bare = el("HEADER", { "data-tauri-drag-region": "" });
  assert.equal(inDragRegion([bare]), true);
  assert.equal(inDragRegion([title, bare]), false);
});
