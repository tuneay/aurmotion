/**
 * Plans for the pricing section. Price is credits per film (ADR 0010); a plan is a monthly grant
 * of credits plus what the plan unlocks. Features are named after the S1 release
 * (urun-akisi.md §13).
 *
 * DRAFT (2026-10-25): the prices, the credit grants and which plan unlocks what are proposals,
 * not decisions. The credit's worth is still being measured (veri-mimarisi.md §6), so the
 * founder sets the real numbers.
 */
export type Billing = "monthly" | "yearly";

export interface Plan {
  readonly id: "free" | "pro" | "studio";
  readonly name: string;
  /** Who the plan is for, in one line. */
  readonly pitch: string;
  /** Price per month when billed monthly, in whole US dollars. */
  readonly monthly: number;
  readonly credits: { readonly amount: number; readonly per: "once" | "month" };
  readonly action: string;
  /** The plan the page steers toward; exactly one. */
  readonly recommended?: true;
  /** "Everything in …, plus" names the plan below it. */
  readonly includes?: string;
  readonly features: readonly string[];
}

/** Yearly billing gives two months free: ten months' price for twelve. */
export const YEARLY_MONTHS_PAID = 10;

export const plans: readonly Plan[] = [
  {
    id: "free",
    name: "Free",
    pitch: "Try the director on your own brand.",
    monthly: 0,
    credits: { amount: 60, per: "once" },
    action: "Start free",
    features: [
      "Brand setup from your site or files",
      "Routes you can watch moving",
      "Edit by clicking and saying",
      "Web 1080p export",
    ],
  },
  {
    id: "pro",
    name: "Pro",
    pitch: "For a brand that ships films every month.",
    monthly: 36,
    credits: { amount: 600, per: "month" },
    action: "Get Pro",
    recommended: true,
    includes: "Free",
    features: [
      "Your brand's motion identity and signature transition",
      "Start from a film you like",
      "Variations by aspect, length and language",
      "Every export profile, up to a 4K ProRes master",
      "Version tree with a hash report",
    ],
  },
  {
    id: "studio",
    name: "Studio",
    pitch: "For teams and agencies with several brands.",
    monthly: 96,
    credits: { amount: 2000, per: "month" },
    action: "Get Studio",
    includes: "Pro",
    features: [
      "Several brands, each with its own memory",
      "Shared review with comments and approvals",
      "A/B variations",
      "Several deliveries from one export",
    ],
  },
];

export interface Price {
  /** What a month costs on this billing, in whole dollars. */
  readonly perMonth: number;
  /** The same month before the offer, when an offer applies. */
  readonly before: number | null;
  /** What one charge comes to: a month, or the first year. */
  readonly charge: number;
}

/** A plan's price on a billing period, with the yearly offer's share taken off when it runs. */
export function priceOf(plan: Plan, billing: Billing, yearlyOff: number | null): Price {
  if (billing === "monthly") {
    return { perMonth: plan.monthly, before: null, charge: plan.monthly };
  }
  const year = plan.monthly * YEARLY_MONTHS_PAID;
  const perMonth = year / 12;
  if (yearlyOff === null || plan.monthly === 0) return { perMonth, before: null, charge: year };
  const offer = perMonth * (1 - yearlyOff);
  return { perMonth: Math.round(offer), before: perMonth, charge: Math.round(offer) * 12 };
}

/**
 * The most a paid plan saves on yearly billing against paying monthly, as a whole percent, with
 * the offer's share when one runs. The billing switch names it.
 */
export function bestYearlySaving(yearlyOff: number | null): number {
  const paid = plans.filter((p) => p.monthly > 0);
  const savings = paid.map((p) => 1 - priceOf(p, "yearly", yearlyOff).perMonth / p.monthly);
  return Math.round(Math.max(...savings) * 100);
}

/**
 * What yearly billing saves on a plan against twelve monthly charges, in whole dollars, over the
 * first year (the offer's share included while it runs).
 */
export function yearlySavingOf(plan: Plan, yearlyOff: number | null): number {
  return plan.monthly * 12 - priceOf(plan, "yearly", yearlyOff).charge;
}

/** Dollars as the page prints them: whole when whole, otherwise to the cent. */
export function dollars(amount: number): string {
  const n = Number.isInteger(amount) ? String(amount) : amount.toFixed(2);
  return `$${n.replace(/\B(?=(\d{3})+(?!\d))/g, ",")}`;
}
