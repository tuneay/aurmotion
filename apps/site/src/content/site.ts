/**
 * The product's name, its links and every claim the page makes live here, so the copy can be
 * checked against the docs in one place. The product name appears only as content (ADR 0012).
 */
export const site = {
  name: "aurmotion",
  title: "aurmotion · Direct motion with words",
  description:
    "Describe the film. aurmotion builds it in a real motion engine, measures every frame, and changes only what you touch.",
  /** The founder owns aurmotion.com (ADR 0015). */
  origin: "https://aurmotion.com",
  links: {
    /** The macOS app (ADR 0006, 0007). Live once A7 ships. */
    download: "https://aurmotion.com/download/mac",
    /** The web app: share, review and account (teknoloji-yigini.md §5). Live once A9 ships. */
    web: "https://app.aurmotion.com",
    /** Accounts and billing live in the web app (teknoloji-yigini.md §5, ADR 0010). */
    signup: "https://app.aurmotion.com/signup",
    signin: "https://app.aurmotion.com/signin",
  },
} as const;

/**
 * Sign-up that starts the first film from one on the page, the "show a film you like" start
 * (urun-akisi.md §13).
 */
export function startFrom(film: string): string {
  return `${site.links.signup}?from=${film}`;
}

/** A plan's sign-up link: the web app opens checkout on the chosen plan and billing period. */
export function signupFor(plan: string, billing: "monthly" | "yearly"): string {
  return `${site.links.signup}?plan=${plan}&billing=${billing}`;
}
