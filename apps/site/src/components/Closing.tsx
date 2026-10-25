"use client";

import { motion, useInView } from "motion/react";
import { useRef } from "react";
import { site } from "../content/site.ts";
import { springs, t } from "../motion/tokens.ts";
import { Button } from "./Button.tsx";
import styles from "./Closing.module.css";
import { AppIcon, Lockup } from "./Logo.tsx";
import section from "./Section.module.css";

/** The last call to action: the app icon builds itself the way the logo does (ADR 0023). */
export function Closing() {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.8 });
  return (
    <section className={`${section.section} ${styles.closing}`}>
      <div ref={ref} className={styles.inner}>
        <div className={styles.icon}>
          {/* The icon's corner light spills onto the page once the mark has settled (ADR 0023). */}
          <motion.div
            className={styles.glow}
            aria-hidden="true"
            initial={false}
            animate={inView ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0.6 }}
            transition={{ ...t.calm, delay: inView ? springs.snappy.response : 0 }}
          />
          <AppIcon px={128} play={inView} />
        </div>
        <h2 className={section.title}>Make your first film.</h2>
        <p className={section.lead}>
          Start with free credits. Make it on the Mac, review it anywhere in the browser.
        </p>
        <div className={styles.actions}>
          <Button href={site.links.signup} kind="primary" size="m">
            Start free
          </Button>
          <Button href={site.links.download} kind="secondary" size="m" icon="mac">
            Download for Mac
          </Button>
        </div>
      </div>
    </section>
  );
}

export function Footer() {
  return (
    <footer className={styles.footer}>
      <div className={styles.footerInner}>
        <Lockup size={16} />
        <nav className={styles.footerLinks} aria-label="Footer">
          <a href="#pricing">Pricing</a>
          <a href="#faq">FAQ</a>
          <a href={site.links.download}>Download for Mac</a>
          <a href={site.links.web}>Web app</a>
          <a href={site.links.signin}>Sign in</a>
        </nav>
        <p className={styles.legal}>© 2026 {site.name}</p>
      </div>
    </footer>
  );
}
