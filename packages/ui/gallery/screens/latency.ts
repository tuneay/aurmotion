// The latency budget (teknoloji-yigini.md §4.2): a panel answers an input in under 100 ms. Two
// instruments. The browser's own: the Event Timing API reports input to next paint for every
// real pointer and key event (durations are coarsened to 8 ms). Ours: `mark()` at the start of a
// handler, then a frame and a task later (after the paint) the sample is taken. The screens
// page shows both; the report in tasarim-sistemi.md §14 quotes them.
export interface Sample {
  readonly probe: string;
  readonly ms: number;
}

const samples: Sample[] = [];
const listeners = new Set<() => void>();

function push(sample: Sample) {
  samples.push(sample);
  for (const l of listeners) l();
}

/** Starts at the event's own time stamp when given; ends after the next paint. */
export function mark(probe: string, event?: { readonly timeStamp: number }) {
  const t0 = event?.timeStamp ?? performance.now();
  requestAnimationFrame(() => {
    setTimeout(() => push({ probe: `ui · ${probe}`, ms: performance.now() - t0 }), 0);
  });
}

interface EventTimingEntry extends PerformanceEntry {
  readonly processingStart: number;
  readonly processingEnd: number;
  readonly interactionId?: number;
  readonly target?: Node | null;
}

let observing = false;
/** Collects the browser's input-to-paint durations for pointer and key interactions. */
export function observeEventTiming() {
  if (observing || typeof PerformanceObserver === "undefined") return;
  observing = true;
  try {
    const observer = new PerformanceObserver((list) => {
      for (const entry of list.getEntries() as EventTimingEntry[]) {
        if (!["pointerdown", "pointerup", "click", "keydown"].includes(entry.name)) continue;
        const target =
          entry.target instanceof Element ? entry.target.closest("[data-probe]") : null;
        const probe = target?.getAttribute("data-probe") ?? "diğer";
        push({ probe: `tarayıcı · ${entry.name} · ${probe}`, ms: entry.duration });
      }
    });
    observer.observe({
      type: "event",
      durationThreshold: 16,
      buffered: true,
    } as PerformanceObserverInit);
  } catch {
    observing = false;
  }
}

export function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function all(): readonly Sample[] {
  return samples;
}

export function clear() {
  samples.length = 0;
  for (const l of listeners) l();
}

export interface Stat {
  readonly probe: string;
  readonly n: number;
  readonly p50: number;
  readonly p95: number;
  readonly max: number;
}

function quantile(sorted: readonly number[], q: number): number {
  if (sorted.length === 0) return 0;
  const i = Math.min(sorted.length - 1, Math.max(0, Math.ceil(q * sorted.length) - 1));
  return sorted[i] ?? 0;
}

export function stats(): readonly Stat[] {
  const groups = new Map<string, number[]>();
  for (const s of samples) {
    const g = groups.get(s.probe) ?? [];
    g.push(s.ms);
    groups.set(s.probe, g);
  }
  return [...groups.entries()]
    .map(([probe, ms]) => {
      const sorted = [...ms].sort((a, b) => a - b);
      return {
        probe,
        n: sorted.length,
        p50: quantile(sorted, 0.5),
        p95: quantile(sorted, 0.95),
        max: sorted.at(-1) ?? 0,
      };
    })
    .sort((a, b) => a.probe.localeCompare(b.probe, "tr"));
}
