// The panels' latency probe (tasarim-sistemi.md §14.4, the "ui" method): from an input's own
// timestamp to the first task after the paint that shows its answer. The answer is the
// projection in which the probe's key changed (a selection, a new record, the play state), or
// the next paint for an input the panel answers itself (a tab). Every measurement goes to the
// shell's log as a `latency` command; nothing synthetic is counted.
import type { Projection } from "@atelier/types/desktop";
import { send } from "./bridge";

/** What a probe waits for: the part of the projection its answer changes, or none. */
const KEYS: Readonly<Record<string, ((p: Projection) => unknown) | null>> = {
  "katman-sec": (p) => p.edit.selected,
  deger: (p) => p.edit.seq,
  "geri-al": (p) => p.edit.seq,
  oynat: (p) => p.playback.playing,
  "sahne-sec": (p) => p.playback.frame,
  sekme: null,
};

interface Pending {
  readonly what: string;
  readonly t0: number;
  readonly key: ((p: Projection) => unknown) | null;
  readonly before: unknown;
}

let pending: Pending | null = null;
let current: Projection | null = null;

function report(p: Pending) {
  requestAnimationFrame(() => {
    setTimeout(() => {
      send({ kind: "latency", what: p.what, ms: performance.now() - p.t0 });
    }, 0);
  });
}

function onInput(e: Event) {
  const target = e.target instanceof Element ? e.target.closest("[data-probe]") : null;
  const what = target?.getAttribute("data-probe");
  if (!what || !(what in KEYS) || !current) return;
  if (e instanceof KeyboardEvent && !["Enter", " ", "ArrowUp", "ArrowDown"].includes(e.key)) {
    return;
  }
  const key = KEYS[what] ?? null;
  const p: Pending = { what, t0: e.timeStamp, key, before: key ? key(current) : null };
  if (key) pending = p;
  else report(p);
}

/** Starts listening to the inputs that carry a `data-probe`. */
export function startProbe(): void {
  document.addEventListener("pointerdown", onInput, { capture: true });
  document.addEventListener("keydown", onInput, { capture: true });
}

/** Called after every render with the projection it showed. */
export function rendered(projection: Projection): void {
  current = projection;
  const p = pending;
  if (p?.key && p.key(projection) !== p.before) {
    pending = null;
    report(p);
  }
}
