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
  },
} as const;
