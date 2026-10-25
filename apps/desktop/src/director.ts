// The director panel's words (ADR 0098–0099): what a suggestion's frames, cost and status say,
// which feel request the sliders make, and which changes are taken. Pure, so the tests read
// them without the panel.
import type {
  CostView,
  FeelStep,
  FramesView,
  PlaceView,
  SuggestionView,
} from "@atelier/types/desktop";

const whole = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 0 });
const usd = new Intl.NumberFormat("tr-TR", {
  style: "currency",
  currency: "USD",
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

/** What a change does to the current state's frames, measured; `null` when not tried. */
export function framesWords(frames: FramesView): { text: string; error: boolean } | null {
  switch (frames.state) {
    case "unmeasured":
      return null;
    case "computing":
      return {
        text: `kareler hash'leniyor · ${whole.format(frames.done)} / ${whole.format(frames.total)}`,
        error: false,
      };
    case "ready": {
      const base =
        frames.changed === 0
          ? `hiçbir kare değişmez · ${whole.format(frames.unchanged)} kare aynı`
          : `${whole.format(frames.changed)} kare değişir · kalan ${whole.format(frames.unchanged)} kare aynı, hash eşit`;
      return frames.outside > 0
        ? {
            text: `${base} · kapsam dışında ${whole.format(frames.outside)} kare değişiyor`,
            error: true,
          }
        : { text: base, error: false };
    }
    case "refused":
      return { text: `şimdiki durumda uygulanamıyor: ${frames.text}`, error: true };
  }
}

/** A request's cost as a measurement: list price, the brain's time and its calls. */
export function costWords(cost: CostView): string {
  return `${usd.format(cost.usd)} · ${whole.format(cost.seconds)} sn · ${whole.format(cost.calls)} çağrı`;
}

/** A suggestion's state in words. */
export function statusWords(status: string): string {
  switch (status) {
    case "open":
      return "açık";
    case "accepted":
      return "alındı";
    case "partial":
      return "kısmen alındı";
    case "rejected":
      return "reddedildi";
    default:
      return status;
  }
}

/** Where a request points, in words: `kare 36 · mark · sh02`. */
export function placeWords(place: PlaceView): string {
  const parts = [`kare ${whole.format(place.frame)}`];
  if (place.layer) parts.push(place.layer);
  parts.push(place.scene === "film" ? "bütün film" : place.scene);
  return parts.join(" · ");
}

/** The feels the sliders ask for, in the shell's terms; energetic and calm at once is none. */
export function feelRequest(levels: {
  readonly premium: number;
  readonly energetic: number;
  readonly calm: number;
}): { feels: FeelStep[]; problem: string | null } {
  const feels: FeelStep[] = [];
  if (levels.premium > 0) feels.push({ feel: "premium", steps: levels.premium });
  if (levels.energetic > 0) feels.push({ feel: "energetic", steps: levels.energetic });
  if (levels.calm > 0) feels.push({ feel: "calm", steps: levels.calm });
  if (levels.energetic > 0 && levels.calm > 0) {
    return { feels: [], problem: "Daha enerjik ve daha sakin birbirinin tersi; birini seç." };
  }
  return { feels, problem: null };
}

/** How far a slider goes, in words. */
export function stepWords(steps: number): string {
  return ["hiç", "biraz", "belirgin", "çok"][Math.max(0, Math.min(3, steps))] ?? "hiç";
}

/** The changes a suggestion offers to take: those the current state does not refuse. */
export function takeable(s: SuggestionView): number[] {
  return s.changes.flatMap((c, i) => (c.frames.state === "refused" ? [] : [i]));
}

/** The primary action's words for the chosen changes. */
export function takeWords(chosen: number, all: number): string {
  return chosen === all
    ? "Hepsini al"
    : `Seçilenleri al (${whole.format(chosen)} / ${whole.format(all)})`;
}
