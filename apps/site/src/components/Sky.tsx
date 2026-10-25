"use client";

import { motion, useReducedMotion } from "motion/react";
import { t } from "../motion/tokens.ts";
import styles from "./Sky.module.css";

/** How bright the sky rests while nobody writes, as a share of its listening glow. */
const AFTERGLOW = 0.6;

/**
 * Kutup's light over the top of the page (ADR 0023). It rises once when the page opens, and
 * brightens and reaches further down while the reader writes a brief, the director listening;
 * then it settles back to an afterglow. Under reduced motion it only fades.
 */
export function Sky({ bright }: { bright: boolean }) {
  const reduce = useReducedMotion() ?? false;
  const reach = reduce ? 1 : bright ? 1.08 : 1;
  return (
    <div className={styles.sky} aria-hidden="true">
      <motion.div
        className={styles.body}
        initial={reduce ? { opacity: 0 } : { opacity: 0, scaleY: 0.86 }}
        animate={{ opacity: bright ? 1 : AFTERGLOW, scaleY: reach }}
        transition={reduce ? t.fade : bright ? t.think : t.calm}
      >
        <div className={styles.halo} />
        <div className={styles.core} />
        <div className={styles.grain} />
      </motion.div>
    </div>
  );
}
