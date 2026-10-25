// What a key press in the panels does, by where the focus is (tasarim-sistemi.md §8: every
// action from the keyboard). The transport keys belong to playback wherever the focus does not
// need them itself: a field types them, a slider or a segmented control moves with ←→, a
// button presses with ␣. esc gives the keyboard to the surface. Pure, so it is tested without
// a page.
import type { Command } from "@atelier/types/desktop";

/** Where the focus is, as far as keys go. */
export type Focused =
  /** Nothing that takes keys: the page, the surface's stop in the order. */
  | "none"
  /** A control that presses with ␣ and ↵ and leaves ←→ alone: a button, a list's option. */
  | "control"
  /** A control that moves with ←→ itself: a slider, a radio or segmented control, a menu. */
  | "arrows"
  /** A field that types: every plain key is its own. */
  | "text";

/** The part of an element the rule reads. */
export interface FocusTarget {
  readonly tagName: string;
  readonly isContentEditable?: boolean;
  getAttribute(name: string): string | null;
}

const TEXT_ROLES = new Set(["textbox", "searchbox", "spinbutton", "combobox"]);
const ARROW_ROLES = new Set([
  "slider",
  "radio",
  "tab",
  "menu",
  "menuitem",
  "menuitemradio",
  "menuitemcheckbox",
  "scrollbar",
]);
const CONTROL_ROLES = new Set([
  "button",
  "link",
  "checkbox",
  "switch",
  "option",
  "row",
  "gridcell",
]);
const PRESSING_INPUTS = new Set(["button", "submit", "reset", "checkbox", "image"]);

/** The kind of focus `el` holds; `null` and the page's body are `none`. */
export function focusedKind(el: FocusTarget | null): Focused {
  if (!el || el.getAttribute("data-surface-stop") !== null) return "none";
  const tag = el.tagName.toLowerCase();
  const role = el.getAttribute("role") ?? "";
  if (el.isContentEditable || tag === "textarea" || tag === "select" || TEXT_ROLES.has(role)) {
    return "text";
  }
  if (tag === "input") {
    const type = (el.getAttribute("type") ?? "text").toLowerCase();
    if (type === "radio" || type === "range") return "arrows";
    return PRESSING_INPUTS.has(type) ? "control" : "text";
  }
  if (ARROW_ROLES.has(role)) return "arrows";
  if (tag === "button" || tag === "a" || CONTROL_ROLES.has(role)) return "control";
  return "none";
}

/** A key press, as the rule reads it. */
export interface KeyPress {
  readonly key: string;
  /** The key's place (`KeyboardEvent.code`): ⇧1 types a different character per layout. */
  readonly code?: string;
  readonly shift: boolean;
  readonly meta: boolean;
}

/** The command a key press sends from where the focus is, or nothing (the focus keeps it). */
export function command(press: KeyPress, focused: Focused): Command | undefined {
  const key = press.key.toLowerCase();
  if (press.meta && key === "k") return { kind: "open_palette" };
  if (focused === "text") return undefined;
  if (press.meta) {
    if (key === "o") return { kind: "open_dialog" };
    if (key === "z") return { kind: press.shift ? "redo" : "undo" };
    // ⌘+ (⌘= on a US layout): the web view keeps it from the menu, which ⌘− and ⌘0 reach
    // (measured, A7.3 report §5).
    if (key === "=" || key === "+") return { kind: "zoom", by: 1 };
    return undefined;
  }
  if (press.key === "Escape") return { kind: "focus_surface" };
  // ⇧1 fits the sheet; ⌘− and ⌘0 are the menu's.
  if (press.code === "Digit1" && press.shift) return { kind: "zoom", by: 0 };
  if (focused === "arrows") return undefined;
  const step = press.shift ? 10 : 1;
  if (press.key === "ArrowLeft") return { kind: "step", frames: -step };
  if (press.key === "ArrowRight") return { kind: "step", frames: step };
  if (press.key === "Home") return { kind: "home" };
  if (press.key === "End") return { kind: "end" };
  // ␣ presses a focused control; with nothing focused it plays.
  if (press.key === " " && focused === "none") return { kind: "toggle_play" };
  return undefined;
}

/**
 * The control to focus when the keyboard comes back from the surface: the one after the
 * surface's stop in the order, or the one before it (`back`), wrapping. `null` when the stop is
 * not in `order` or nothing else is.
 */
export function around<T>(order: readonly T[], stop: T, back: boolean): T | null {
  const at = order.indexOf(stop);
  if (at < 0 || order.length < 2) return null;
  const next = (at + (back ? order.length - 1 : 1)) % order.length;
  return order[next] ?? null;
}

/**
 * A limit of `count` events per `window` milliseconds: true while under it. The panel's error
 * reports go through one, so an error that repeats every frame cannot flood the log.
 */
export function limiter(count: number, window: number): (now: number) => boolean {
  const times: number[] = [];
  return (now) => {
    while (times.length > 0 && now - (times[0] ?? now) >= window) times.shift();
    if (times.length >= count) return false;
    times.push(now);
    return true;
  };
}

/** The part of an element the drag rule reads. */
export interface DragTarget {
  readonly tagName: string;
  getAttribute(name: string): string | null;
}

const CLICKABLE_TAGS = new Set(["A", "BUTTON", "INPUT", "SELECT", "TEXTAREA", "LABEL", "SUMMARY"]);
const CLICKABLE_ROLES = new Set([
  "button",
  "link",
  "menuitem",
  "tab",
  "checkbox",
  "radio",
  "switch",
  "option",
]);

/**
 * Whether a press along `path` (the event's composed path, the target first) is on a part of
 * a drag region that moves the window: Tauri's own rule (`drag.js`, 2.12), so a double click
 * the shell answers is one Tauri would have answered.
 */
export function inDragRegion(path: readonly DragTarget[]): boolean {
  for (const el of path) {
    const attr = el.getAttribute("data-tauri-drag-region");
    const editable = el.getAttribute("contenteditable");
    const tabindex = el.getAttribute("tabindex");
    const clickable =
      CLICKABLE_TAGS.has(el.tagName) ||
      (editable !== null && editable !== "false") ||
      (tabindex !== null && tabindex !== "-1") ||
      CLICKABLE_ROLES.has(el.getAttribute("role") ?? "");
    if (clickable && attr === null) return false;
    if (attr === null) continue;
    if (attr === "false") return false;
    if (attr === "deep") return true;
    return el === path[0];
  }
  return false;
}
