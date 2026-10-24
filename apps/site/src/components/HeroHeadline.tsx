"use client";

import { scaleFrom, motion as ui } from "@atelier/tokens";
import { motion, useReducedMotion } from "motion/react";
import { useEffect, useState } from "react";
import { glowMs, readMs, springs, t } from "../motion/tokens.ts";
import styles from "./HeroHeadline.module.css";
import { Sparkle } from "./scene/Marks.tsx";

const LEAD = "Direct motion with";
const OLD = "keyframes";
const NEW = "words";

/** Words the edit leaves alone; the proof counts them. */
const UNTOUCHED = LEAD.split(" ").length;

/**
 * The director's edit, staged on the headline itself (tasarim-sistemi.md §3.3): the line is read,
 * the thinking line passes under the old word, it is struck, the new word slides in and glows,
 * and the glow turns into proof.
 */
const PHASES = ["read", "think", "strike", "insert", "proof"] as const;
type Phase = (typeof PHASES)[number];

const STRIKE_MS = t.hand.duration * 1000;
const INSERT_MS = springs.snappy.response * 1000;

/** When each phase starts, in ms from the moment the page is visible. */
const SCHEDULE: Record<Exclude<Phase, "read">, number> = (() => {
  const think = readMs(`${LEAD} ${OLD}.`);
  const strike = think + ui.think.ms;
  const insert = strike + STRIKE_MS;
  return { think, strike, insert, proof: insert + INSERT_MS + glowMs };
})();

function reached(phase: Phase, at: Phase): boolean {
  return PHASES.indexOf(phase) >= PHASES.indexOf(at);
}

interface HeroHeadlineProps {
  /** Called once the proof is shown, so the scenes around the hero can start. */
  onSettled: () => void;
}

export function HeroHeadline({ onSettled }: HeroHeadlineProps) {
  const reduce = useReducedMotion() ?? false;
  const [phase, setPhase] = useState<Phase>("read");

  useEffect(() => {
    if (reduce) {
      setPhase("proof");
      onSettled();
      return;
    }
    const timers: number[] = [];
    const start = () => {
      for (const [p, at] of Object.entries(SCHEDULE) as [Exclude<Phase, "read">, number][]) {
        timers.push(
          window.setTimeout(() => {
            setPhase(p);
            if (p === "proof") onSettled();
          }, at),
        );
      }
    };
    // The reading time only counts while someone can see the page.
    if (document.visibilityState === "visible") {
      start();
      return () => timers.forEach(window.clearTimeout);
    }
    const onVisible = () => {
      if (document.visibilityState !== "visible") return;
      document.removeEventListener("visibilitychange", onVisible);
      start();
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      document.removeEventListener("visibilitychange", onVisible);
      timers.forEach(window.clearTimeout);
    };
  }, [reduce, onSettled]);

  const struck = reached(phase, "strike");
  const inserted = reached(phase, "insert");
  const glowing = phase === "insert";

  return (
    <div className={styles.wrap} data-phase={phase}>
      <h1 className={styles.headline} aria-label={`${LEAD} ${NEW}, not ${OLD}.`}>
        <span aria-hidden="true" className={styles.line}>
          {LEAD}
        </span>
        <span aria-hidden="true" className={styles.line}>
          <span className={styles.old}>
            <span className={styles.oldMuted}>{OLD}</span>
            <motion.span
              className={styles.oldInk}
              initial={false}
              animate={{ opacity: struck ? 0 : 1 }}
              transition={t.hand}
            >
              {OLD}
            </motion.span>
            <motion.span
              className={styles.strike}
              initial={false}
              animate={{ scaleX: struck ? 1 : 0 }}
              transition={reduce ? { duration: 0 } : t.hand}
            />
            {!reduce && (
              <motion.span
                className={styles.think}
                initial={false}
                animate={
                  phase === "think"
                    ? { width: "100%", opacity: 1 }
                    : { width: struck ? "100%" : "0%", opacity: 0 }
                }
                transition={phase === "think" ? t.think : t.exit}
              >
                <Sparkle className={styles.thinkMark} />
              </motion.span>
            )}
          </span>
          <motion.span
            className={styles.insert}
            data-settled={phase === "proof" || undefined}
            initial={false}
            animate={{ width: inserted ? "auto" : 0 }}
            transition={reduce ? { duration: 0 } : t.move}
          >
            <span>{`\u00a0${NEW}`}</span>
            <motion.span
              className={styles.insertAurora}
              initial={false}
              animate={{ opacity: glowing ? 1 : 0 }}
              transition={glowing ? { duration: 0 } : t.fade}
            >
              {`\u00a0${NEW}`}
            </motion.span>
          </motion.span>
          .
        </span>
      </h1>
      <motion.p
        className={styles.proof}
        initial={false}
        animate={phase === "proof" ? { opacity: 1, scale: 1 } : { opacity: 0, scale: scaleFrom }}
        transition={reduce ? t.fade : t.quick}
      >
        <svg viewBox="0 0 16 16" className={styles.check} aria-hidden="true">
          <path d="M3.5 8.5l3 3 6-7" />
        </svg>
        <span>1 word changed · {UNTOUCHED} untouched</span>
      </motion.p>
    </div>
  );
}
