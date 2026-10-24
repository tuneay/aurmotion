"use client";

import { motion, useInView, useReducedMotion } from "motion/react";
import { useRef, useState } from "react";
import { site } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import styles from "./HowItWorks.module.css";
import section from "./Section.module.css";
import { OkMark, WarnMark } from "./scene/Marks.tsx";

/** The three flows a first film goes through (urun-akisi.md A, B, C and H). */
const STEPS = [
  {
    title: "Bring your brand",
    text: `Paste your site or drop your brand files. ${site.name} reads your colors, type, logo and tone, and asks before it uses a font it can't license.`,
    art: "brand",
  },
  {
    title: "Describe the film",
    text: "Say what the film should do. The director answers with distinct routes you can watch moving, not still mockups.",
    art: "routes",
  },
  {
    title: "Direct, then export",
    text: "Change anything in plain words. Export for the web, for social, or as a 4K ProRes master.",
    art: "export",
  },
] as const;

/** Three routes, each landing the same mark from its own side with its own film spring. */
const ROUTES = [
  { name: "Route A", spring: "smooth", from: { x: -28, y: 0 } },
  { name: "Route B", spring: "snappy", from: { x: 0, y: 24 } },
  { name: "Route C", spring: "calm", from: { x: 28, y: -18 } },
] as const;

/** Output profiles from the export flow (urun-akisi.md H1). */
const PROFILES = ["Web 1080p", "Social pack", "Master 4K ProRes"] as const;

function BrandArt() {
  return (
    <div className={styles.brand}>
      <span className={styles.field}>yourproduct.com</span>
      <span className={styles.chip}>
        <OkMark className={styles.ok} />
        logo
      </span>
      <span className={styles.chip}>
        <OkMark className={styles.ok} />
        colors
      </span>
      <span className={styles.chip}>
        <WarnMark className={styles.warn} />
        font license
      </span>
    </div>
  );
}

function RoutesArt() {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.8 });
  const reduce = useReducedMotion() ?? false;
  // Each hover replays the routes: the person asked to see them move.
  const [replays, setReplays] = useState(0);
  return (
    <div ref={ref} className={styles.routes} onPointerEnter={() => setReplays((n) => n + 1)}>
      {ROUTES.map((route) => (
        <div key={route.name} className={styles.route}>
          <div className={styles.frame}>
            <motion.span
              key={replays}
              className={styles.dotMark}
              initial={reduce ? false : { ...route.from, opacity: 0 }}
              animate={inView ? { x: 0, y: 0, opacity: 1 } : {}}
              transition={{
                x: t[route.spring],
                y: t[route.spring],
                opacity: t.fade,
              }}
            />
          </div>
          <span className={styles.routeName}>
            {route.name}
            <span className={styles.token}>spring.{route.spring}</span>
          </span>
        </div>
      ))}
    </div>
  );
}

function ExportArt() {
  return (
    <div className={styles.export}>
      {PROFILES.map((p) => (
        <span key={p} className={styles.profile}>
          {p}
        </span>
      ))}
    </div>
  );
}

const ART = { brand: BrandArt, routes: RoutesArt, export: ExportArt } as const;

export function HowItWorks() {
  return (
    <section id="how" className={section.section}>
      <div className={section.inner}>
        <header className={section.header}>
          <h2 className={section.title}>You direct. {site.name} makes.</h2>
          <p className={section.lead}>
            There's no timeline to learn first. Start from your brand and a sentence, and take
            control wherever you want it.
          </p>
        </header>
        <ol className={styles.steps}>
          {STEPS.map((step, i) => {
            const Art = ART[step.art];
            return (
              <li key={step.title} className={`${section.card} ${styles.step}`}>
                <div className={styles.art}>
                  <Art />
                </div>
                <div className={styles.copy}>
                  <span className={section.step}>{String(i + 1).padStart(2, "0")}</span>
                  <h3 className={section.cardTitle}>{step.title}</h3>
                  <p className={section.cardText}>{step.text}</p>
                </div>
              </li>
            );
          })}
        </ol>
      </div>
    </section>
  );
}
