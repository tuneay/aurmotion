import "@atelier/tokens/tokens.css";
import "./globals.css";
import type { Metadata, Viewport } from "next";
import { Hanken_Grotesk } from "next/font/google";
import type { CSSProperties, ReactNode } from "react";
import { brand } from "../content/brand.ts";
import { PROMO_BAR_PX, promo } from "../content/promo.ts";
import { site } from "../content/site.ts";

// The wordmark's face (ADR 0023). Fetched and self-hosted at build time; no font file enters the
// repository (ADR 0020). `block` keeps the wordmark from flashing a fallback face (TYP-08).
const wordmark = Hanken_Grotesk({
  weight: "700",
  subsets: ["latin"],
  display: "block",
  variable: "--font-wordmark",
});

export const metadata: Metadata = {
  metadataBase: new URL(site.origin),
  title: site.title,
  description: site.description,
  openGraph: {
    title: site.title,
    description: site.description,
    siteName: site.name,
    type: "website",
  },
};

export const viewport: Viewport = {
  colorScheme: "light dark",
};

/**
 * Theme-independent brand colors as CSS variables, from one source (ADR 0023), and the room the
 * announcement bar takes while an offer runs.
 */
const rootVars = {
  "--brand-black": brand.black,
  "--brand-mark": brand.markOnBlack,
  "--kutup-1": brand.kutup[0],
  "--kutup-2": brand.kutup[1],
  "--promo-h": `${promo.enabled ? PROMO_BAR_PX : 0}px`,
} as CSSProperties;

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" className={wordmark.variable} style={rootVars}>
      <body>{children}</body>
    </html>
  );
}
