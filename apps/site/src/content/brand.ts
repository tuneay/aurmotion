import { dark } from "@atelier/tokens";

/**
 * Brand colors that do not change with the theme (ADR 0023): the brand black, the mark on it, and
 * Kutup, the aurora. Kutup's two stops are the dark theme's AI pair in `@atelier/tokens`.
 */
export const brand = {
  black: "#020202",
  markOnBlack: "#fafafa",
  kutup: [dark.aiStart, dark.aiEnd],
} as const;
