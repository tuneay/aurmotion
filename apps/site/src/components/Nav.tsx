"use client";

import {
  motion,
  useMotionValueEvent,
  useReducedMotion,
  useScroll,
  useTransform,
} from "motion/react";
import { useEffect, useState } from "react";
import { site } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import { Button } from "./Button.tsx";
import { Lockup } from "./Logo.tsx";
import styles from "./Nav.module.css";

const sections = [
  { id: "how", label: "How it works" },
  { id: "proof", label: "Proof" },
  { id: "principles", label: "Principles" },
] as const;

type SectionId = (typeof sections)[number]["id"];

/** Past this many pixels the bar condenses into the floating pill. */
const SCROLLED_AT = 24;

/**
 * Open: the bar spans the page's width (--site-max) and sits on the page. Condensed: a pill just
 * wide enough for the logo, three links and both actions, raised over the content (ADR 0025).
 */
const SHAPE = {
  open: { maxWidth: 1120, height: 64 },
  condensed: { maxWidth: 880, height: 52 },
} as const;

/** The section in the middle band of the viewport, if any. */
function useActiveSection(): SectionId | null {
  const [active, setActive] = useState<SectionId | null>(null);
  useEffect(() => {
    const seen = new Map<string, boolean>();
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) seen.set(entry.target.id, entry.isIntersecting);
        setActive(sections.find((s) => seen.get(s.id))?.id ?? null);
      },
      { rootMargin: "-45% 0px -50% 0px" },
    );
    for (const s of sections) {
      const el = document.getElementById(s.id);
      if (el) observer.observe(el);
    }
    return () => observer.disconnect();
  }, []);
  return active;
}

/** Where each section starts along the page's scroll range, from 0 to 1. */
function useSectionMarks(): number[] {
  const [marks, setMarks] = useState<number[]>([]);
  useEffect(() => {
    const place = () => {
      const range = document.documentElement.scrollHeight - window.innerHeight;
      if (range <= 0) return;
      setMarks(
        sections.flatMap((s) => {
          const el = document.getElementById(s.id);
          return el ? [Math.min(1, el.offsetTop / range)] : [];
        }),
      );
    };
    place();
    window.addEventListener("resize", place);
    return () => window.removeEventListener("resize", place);
  }, []);
  return marks;
}

export function Nav() {
  const reduce = useReducedMotion() ?? false;
  const { scrollY, scrollYProgress } = useScroll();
  // Scroll is the reader's own hand, so the playhead follows it directly, without a spring.
  const progress = useTransform(scrollYProgress, (v) => `${v * 100}%`);
  const marks = useSectionMarks();
  const [condensed, setCondensed] = useState(false);
  useMotionValueEvent(scrollY, "change", (y) => setCondensed(y > SCROLLED_AT));
  useEffect(() => setCondensed(window.scrollY > SCROLLED_AT), []);
  const active = useActiveSection();

  return (
    <header className={styles.bar}>
      <motion.nav
        className={styles.pill}
        aria-label="Main"
        initial={false}
        animate={condensed ? SHAPE.condensed : SHAPE.open}
        transition={reduce ? { duration: 0 } : t.move}
      >
        {/* The raised surface fades in as the bar lifts off the page. */}
        <motion.span
          className={styles.surface}
          aria-hidden="true"
          initial={false}
          animate={{ opacity: condensed ? 1 : 0 }}
          transition={condensed ? t.quick : t.exit}
        />
        {/* The page read as a film: a timeline on the pill's lower edge, sections as cuts. */}
        <motion.span
          className={styles.timeline}
          aria-hidden="true"
          initial={false}
          animate={{ opacity: condensed ? 1 : 0 }}
          transition={condensed ? t.quick : t.exit}
        >
          <motion.span className={styles.played} style={{ width: progress }} />
          {marks.map((m) => (
            <span key={m} className={styles.cut} style={{ left: `${m * 100}%` }} />
          ))}
          <motion.span className={styles.head} style={{ left: progress }} />
        </motion.span>
        {/* Pointing at the logo replays its build (ADR 0023). */}
        <motion.a
          href="/"
          className={styles.brand}
          aria-label={`${site.name} home`}
          initial="rest"
          animate="rest"
          whileHover="hover"
          whileFocus="hover"
        >
          <Lockup size={20} />
        </motion.a>
        <ul className={styles.links}>
          {sections.map((s) => (
            <li key={s.id}>
              <a
                href={`#${s.id}`}
                className={styles.link}
                aria-current={active === s.id ? "location" : undefined}
              >
                {active === s.id && (
                  <motion.span
                    layoutId="nav-active"
                    className={styles.indicator}
                    transition={reduce ? { duration: 0 } : t.move}
                  />
                )}
                <span className={styles.label}>{s.label}</span>
              </a>
            </li>
          ))}
        </ul>
        <div className={styles.actions}>
          <span className={styles.web}>
            <Button href={site.links.web} kind="quiet" size="s" icon="browser">
              Open in browser
            </Button>
          </span>
          <Button href={site.links.download} kind="primary" size="s" icon="mac">
            Download for Mac
          </Button>
        </div>
      </motion.nav>
    </header>
  );
}
