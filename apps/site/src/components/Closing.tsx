"use client";

import { useInView } from "motion/react";
import { useRef } from "react";
import { site } from "../content/site.ts";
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
        <AppIcon px={128} play={inView} />
        <h2 className={section.title}>Make your first film.</h2>
        <p className={section.lead}>Make it on the Mac, review it anywhere in the browser.</p>
        <div className={styles.actions}>
          <Button href={site.links.download} kind="primary" size="m">
            Download for Mac
          </Button>
          <Button href={site.links.web} kind="secondary" size="m">
            Open in browser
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
          <a href={site.links.download}>Download for Mac</a>
          <a href={site.links.web}>Web app</a>
        </nav>
        <p className={styles.legal}>© 2026 {site.name}</p>
      </div>
    </footer>
  );
}
