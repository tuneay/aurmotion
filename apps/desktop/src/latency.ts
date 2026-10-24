// The panels' latency probe (tasarim-sistemi.md §14.4, the "ui" method): from the timestamp of
// the input that made the panel act to the first task after the paint that shows the answer.
// A command the panel sends is timed from the event being handled when it is sent (a click, a
// key, the pointer move of a drag) and answered by the projection in which its part changed (a
// selection, a new record, the play state, the frame). An input the panel answers itself (a tab)
// is timed to its own next paint. Every measurement goes to the shell's log; nothing synthetic
// is counted.
import type { Command, Projection } from "@atelier/types/desktop";

/** What a command's answer changes in the projection. */
function answer(command: Command): ((p: Projection) => unknown) | null {
  switch (command.kind) {
    case "select":
      return (p) => p.edit.selected;
    case "set_prop":
    case "set_duration":
    case "set_curve":
    case "undo":
    case "redo":
      return (p) => p.edit.seq;
    case "toggle_play":
    case "play":
    case "pause":
      return (p) => p.playback.playing;
    case "go_to":
    case "step":
      return (p) => p.playback.frame;
    default:
      return null;
  }
}

interface Pending {
  readonly what: string;
  readonly t0: number;
  readonly key: (p: Projection) => unknown;
  readonly before: unknown;
}

let pending: Pending | null = null;
let current: Projection | null = null;
let post: ((what: string, ms: number) => void) | null = null;

function report(what: string, t0: number) {
  requestAnimationFrame(() => {
    setTimeout(() => post?.(what, performance.now() - t0), 0);
  });
}

/** The timestamp of the event being handled, or now when none is (a spring's frame). */
function inputTime(): number {
  const e = (window as { event?: Event }).event;
  return e ? e.timeStamp : performance.now();
}

/** Called as a command goes out: its answer is awaited. */
export function sent(command: Command): void {
  const key = answer(command);
  if (!key || !current) return;
  pending = { what: command.kind, t0: inputTime(), key, before: key(current) };
}

/** An input the panel answers itself, timed to its next paint (`data-probe` on its element). */
function onLocal(e: Event) {
  const target = e.target instanceof Element ? e.target.closest("[data-probe]") : null;
  const what = target?.getAttribute("data-probe");
  if (what) report(what, e.timeStamp);
}

/** Starts the probe; `to` writes a measurement to the shell's log. */
export function startProbe(to: (what: string, ms: number) => void): void {
  post = to;
  document.addEventListener("pointerdown", onLocal, { capture: true });
}

/** Called after every render with the projection it showed. */
export function rendered(projection: Projection): void {
  current = projection;
  const p = pending;
  if (p && p.key(projection) !== p.before) {
    pending = null;
    report(p.what, p.t0);
  }
}
