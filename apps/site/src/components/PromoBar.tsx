"use client";

import { motion, useReducedMotion } from "motion/react";
import { useSyncExternalStore } from "react";
import { daysLeft, endsLabel, OFFER_BADGE, PROMO_BAR_PX, promo } from "../content/promo.ts";
import { t } from "../motion/tokens.ts";
import styles from "./PromoBar.module.css";

const MINUTE_MS = 60_000;
const noop = () => () => {};

/**
 * The time, to the minute, once the page runs in a browser; null while it is being built. The
 * static HTML names the end date; the browser can count the days.
 */
function useNow(): number | null {
  return useSyncExternalStore(
    noop,
    () => Math.floor(Date.now() / MINUTE_MS) * MINUTE_MS,
    () => null,
  );
}

/** Whether the offer runs: turned on, and not past its end in the reader's clock. */
export function usePromoLive(): boolean {
  const now = useNow();
  return promo.enabled && (now === null || daysLeft(promo.endsOn, now) > 0);
}

/**
 * One line over the navbar while an offer runs (src/content/promo.ts). The whole bar is the link.
 * It is neutral like every other control: the offer is news, not the director (ADR 0025).
 * Once the page scrolls, the bar folds away and its badge flies onto the navbar's pricing link
 * (`layoutId` "offer", motion.move); scrolling back home, it flies back.
 */
export function PromoBar({ folded }: { folded: boolean }) {
  const now = useNow();
  const live = usePromoLive();
  const reduce = useReducedMotion() ?? false;
  if (!live) return null;
  return (
    <motion.aside
      className={styles.bar}
      aria-label="Offer"
      aria-hidden={folded}
      initial={false}
      animate={{ height: folded ? 0 : PROMO_BAR_PX }}
      transition={reduce ? { duration: 0 } : t.smooth}
    >
      <motion.a
        href={promo.href}
        className={styles.link}
        tabIndex={folded ? -1 : undefined}
        initial={false}
        animate={{ opacity: folded ? 0 : 1 }}
        transition={folded ? t.exit : t.quick}
      >
        {folded ? (
          <span className={`${styles.badge} ${styles.held}`} aria-hidden="true">
            {OFFER_BADGE}
          </span>
        ) : (
          <motion.span
            layoutId="offer"
            className={styles.badge}
            transition={reduce ? { duration: 0 } : t.move}
          >
            {OFFER_BADGE}
          </motion.span>
        )}
        <span className={styles.long}>{promo.text}</span>
        <span className={styles.short}>{promo.short}</span>
        <span className={styles.ends}>{endsLabel(promo.endsOn, now)}</span>
        <span className={styles.action}>
          {promo.action}
          <svg viewBox="0 0 16 16" className={styles.chevron} aria-hidden="true">
            <path d="M6.5 4L10.5 8L6.5 12" />
          </svg>
        </span>
      </motion.a>
    </motion.aside>
  );
}
