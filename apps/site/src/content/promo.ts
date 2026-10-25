/**
 * The announcement bar over the page. The founder turns it on for an offer and off after it; while
 * it runs, the pricing section takes `yearlyOff` from yearly plans for the first year.
 *
 * DRAFT (2026-10-25): the offer, its size and its end date are proposals, not decisions.
 */
export const promo = {
  enabled: true,
  /** What the bar says after its badge; `short` replaces it on narrow screens. */
  text: "Launch offer: your first year on yearly plans",
  short: "Launch offer",
  action: "See plans",
  href: "#pricing",
  /** Share taken off a yearly plan's first year, while the offer runs. */
  yearlyOff: 0.3,
  /** The last day of the offer, inclusive, in UTC. */
  endsOn: "2026-12-01",
} as const;

/** The offer as a badge: on the bar, then on the navbar's pricing link once the bar folds away. */
export const OFFER_BADGE = `−${Math.round(promo.yearlyOff * 100)}%`;

/** The bar's height in px: the layout sets it as --promo-h, the header's top line. */
export const PROMO_BAR_PX = 36;

const DAY_MS = 86_400_000;

/** Whole days left until the offer ends, counting the end day; 0 once it has ended. */
export function daysLeft(endsOn: string, now: number): number {
  const end = Date.parse(`${endsOn}T00:00:00Z`) + DAY_MS;
  return Math.max(0, Math.ceil((end - now) / DAY_MS));
}

/** How the bar names the end: the date while it is far, the days once it is near. */
export function endsLabel(endsOn: string, now: number | null): string {
  const days = now === null ? Number.POSITIVE_INFINITY : daysLeft(endsOn, now);
  if (days <= 1) return "Ends today";
  if (days <= 7) return `Ends in ${days} days`;
  const date = new Date(`${endsOn}T00:00:00Z`).toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  });
  return `Ends ${date}`;
}
