"use client";

import { motion, useMotionValueEvent, useReducedMotion, useScroll } from "motion/react";
import { useEffect, useState, useSyncExternalStore } from "react";
import { OFFER_BADGE } from "../content/promo.ts";
import { site } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import { Button } from "./Button.tsx";
import { Lockup } from "./Logo.tsx";
import styles from "./Nav.module.css";
import { PromoBar, usePromoLive } from "./PromoBar.tsx";

const sections = [
  { id: "films", label: "Films" },
  { id: "how", label: "How it works" },
  { id: "pricing", label: "Pricing" },
  { id: "faq", label: "FAQ" },
] as const;

type SectionId = (typeof sections)[number]["id"];

/** Past this many pixels the offer bar folds and the header takes its surface. */
const FOLD_AT = 64;

/** A section counts as the one being read once its top passes this share of the viewport. */
const READING_LINE = 0.4;

/** The links fit from this width; below it the navbar keeps one pricing link. */
const WIDE = "(min-width: 900px)";

function useWide(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const query = window.matchMedia(WIDE);
      query.addEventListener("change", onChange);
      return () => query.removeEventListener("change", onChange);
    },
    () => window.matchMedia(WIDE).matches,
    () => true,
  );
}

/**
 * The chapter being read: the last linked section whose top has passed the reading line. Sections
 * between two links (the proof and the principles) belong to the chapter before them, so the
 * marker never drops out between links; it only moves when the chapter changes.
 */
function useChapter(): SectionId | null {
  const { scrollY } = useScroll();
  const [chapter, setChapter] = useState<SectionId | null>(null);
  const [tops, setTops] = useState<readonly number[]>([]);

  useEffect(() => {
    const measure = () =>
      setTops(
        sections.map((s) => {
          const el = document.getElementById(s.id);
          return el ? el.getBoundingClientRect().top + window.scrollY : Number.POSITIVE_INFINITY;
        }),
      );
    measure();
    // Films and fonts change the page's height after load; the chapters follow.
    const observer = new ResizeObserver(measure);
    observer.observe(document.body);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const pick = (y: number) => {
      const line = y + window.innerHeight * READING_LINE;
      let found: SectionId | null = null;
      sections.forEach((s, i) => {
        if ((tops[i] ?? Number.POSITIVE_INFINITY) <= line) found = s.id;
      });
      setChapter(found);
    };
    pick(window.scrollY);
    return scrollY.on("change", pick);
  }, [tops, scrollY]);
  return chapter;
}

/**
 * One header across the page's width: the offer on top, the navigation under it. On the hero it is
 * clear, so the sky runs behind it. Once the page scrolls, the offer bar folds away, its badge flies
 * onto the pricing link, and the header takes a solid surface whose lower edge fades into the page
 * instead of drawing a line.
 */
export function Nav() {
  const reduce = useReducedMotion() ?? false;
  const { scrollY } = useScroll();
  const [folded, setFolded] = useState(false);
  useMotionValueEvent(scrollY, "change", (y) => setFolded(y > FOLD_AT));
  useEffect(() => setFolded(window.scrollY > FOLD_AT), []);
  const chapter = useChapter();
  const promoLive = usePromoLive();
  const wide = useWide();
  const badge = folded && promoLive && (
    <motion.span
      layoutId="offer"
      className={styles.offer}
      transition={reduce ? { duration: 0 } : t.move}
    >
      {OFFER_BADGE}
    </motion.span>
  );
  // The links make room for the landing badge by gliding aside, together with it (motion.move).
  const glide = reduce ? { duration: 0 } : t.move;

  return (
    <header className={styles.header}>
      <motion.span
        className={styles.surface}
        aria-hidden="true"
        initial={false}
        animate={{ opacity: folded ? 1 : 0 }}
        transition={folded ? t.quick : t.exit}
      />
      <PromoBar folded={folded} />
      <nav className={styles.nav} aria-label="Main">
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
            <motion.li key={s.id} layout="position" transition={glide}>
              <a
                href={`#${s.id}`}
                className={styles.link}
                aria-current={chapter === s.id ? "location" : undefined}
              >
                {s.label}
                {s.id === "pricing" && wide && badge}
                {/* Slides to the chapter being read (motion.move): it moved because that changed. */}
                {chapter === s.id && (
                  <motion.span
                    layoutId="nav-chapter"
                    className={styles.marker}
                    transition={reduce ? { duration: 0 } : t.move}
                  />
                )}
              </a>
            </motion.li>
          ))}
        </ul>
        <div className={styles.actions}>
          {/* Narrow screens keep one link: the one that sells. */}
          <motion.a
            href="#pricing"
            className={`${styles.link} ${styles.compact}`}
            layout="position"
            transition={glide}
          >
            Pricing
            {!wide && badge}
          </motion.a>
          <span className={styles.signin}>
            <Button href={site.links.signin} kind="quiet" size="s">
              Sign in
            </Button>
          </span>
          <Button href={site.links.signup} kind="primary" size="s">
            Start free
          </Button>
        </div>
      </nav>
    </header>
  );
}
