"use client";

import { motion, useReducedMotion } from "motion/react";
import { springs, t, uiSprings } from "../motion/tokens.ts";
import styles from "./Eyebrow.module.css";
import type { Phase } from "./HeroHeadline.tsx";

/** The sparkle settles first; the Kutup segment opens out of it once it is halfway there. */
const OPEN_DELAY = springs.snappy.response / 2;
/** The words follow the opening segment by half of a quick open. */
const WORDS_DELAY = OPEN_DELAY + uiSprings.quick.response / 2;

const SPARKLE =
  "M12 1.5C12 7.3 16.7 12 22.5 12C16.7 12 12 16.7 12 22.5C12 16.7 7.3 12 1.5 12C7.3 12 12 7.3 12 1.5Z";

/**
 * "AI-native" sits on Kutup because it names the AI (ADR 0025's color meaning). It opens the way
 * the logo builds, sparkle last-to-first, and a sheen crosses it while the director thinks.
 */
export function Eyebrow({ phase }: { phase: Phase }) {
  const reduce = useReducedMotion() ?? false;
  const thinking = phase === "think";
  return (
    <motion.p className={styles.eyebrow} initial={reduce ? false : "closed"} animate="open">
      <motion.span
        className={styles.ai}
        variants={{
          closed: { width: 24 },
          open: { width: "auto", transition: { ...t.move, delay: OPEN_DELAY } },
        }}
      >
        <motion.svg
          viewBox="0 0 24 24"
          className={styles.sparkle}
          aria-hidden="true"
          variants={{ closed: { scale: 0 }, open: { scale: 1, transition: t.snappy } }}
        >
          <path d={SPARKLE} />
        </motion.svg>
        <motion.span
          className={styles.aiWord}
          variants={{
            closed: { opacity: 0 },
            open: { opacity: 1, transition: { ...t.quick, delay: WORDS_DELAY } },
          }}
        >
          AI-native
        </motion.span>
        {!reduce && (
          <motion.span
            key={thinking ? "thinking" : "rest"}
            className={styles.sheen}
            initial={{ x: "-100%" }}
            animate={{ x: thinking ? "100%" : "-100%" }}
            transition={thinking ? t.think : { duration: 0 }}
          />
        )}
      </motion.span>
      <motion.span
        className={styles.rest}
        variants={{
          closed: { opacity: 0, x: -8 },
          open: { opacity: 1, x: 0, transition: { ...t.move, delay: WORDS_DELAY } },
        }}
      >
        motion studio for Mac
      </motion.span>
    </motion.p>
  );
}
