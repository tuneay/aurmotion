"use client";

import { scaleFrom, motion as ui } from "@atelier/tokens";
import { motion, useReducedMotion } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { glowMs, readMs, springs, t } from "../motion/tokens.ts";
import styles from "./HeroHeadline.module.css";

const LEAD = "Direct motion with";
const OLD = "keyframes";
const NEW = "words";

/** Words the edit leaves alone; the proof counts them. */
const UNTOUCHED = LEAD.split(" ").length;

/**
 * The director's edit, staged on the headline (tasarim-sistemi.md §3.3). The line is read; one
 * band of Kutup light reads the old word; the old word exhales (its tracking opens as it blurs
 * away) while the new one breathes in (its tracking closes as it comes into focus), and the space
 * between them glides to the new width. The new word holds its light for `motion.glow`, then the
 * light turns into proof. Whole words, so the font keeps its own kerning.
 */
export const PHASES = ["read", "think", "morph", "proof"] as const;
export type Phase = (typeof PHASES)[number];

/** When each phase starts, in ms from the moment the page is visible. */
const SCHEDULE: Record<Exclude<Phase, "read">, number> = (() => {
  const think = readMs(`${LEAD} ${OLD}.`);
  const morph = think + ui.think.ms;
  return { think, morph, proof: morph + springs.smooth.response * 1000 + glowMs };
})();

/** How far the tracking opens while a word is out of focus, and how much it blurs, in em. */
const OPEN_EM = 0.08;
const BLUR_EM = 0.1;
/** The new word starts while the old one is a fifth of the way out, so the two overlap. */
const OVERLAP_S = springs.smooth.response / 5;

interface Metrics {
  /** The headline's tracking, in em, at the size it is set. */
  track: number;
  oldWidth: number;
  newWidth: number;
}

/** Widths and tracking in em, so the glide holds at every breakpoint's size. */
function measure(old: HTMLElement, next: HTMLElement): Metrics {
  const style = getComputedStyle(old);
  const size = Number.parseFloat(style.fontSize);
  const spacing = Number.parseFloat(style.letterSpacing);
  return {
    track: Number.isFinite(spacing) ? spacing / size : 0,
    oldWidth: old.getBoundingClientRect().width / size,
    newWidth: next.getBoundingClientRect().width / size,
  };
}

interface HeroHeadlineProps {
  /** Reports each phase, so the eyebrow and the sky can answer the director. */
  onPhase: (phase: Phase) => void;
}

export function HeroHeadline({ onPhase }: HeroHeadlineProps) {
  const reduce = useReducedMotion() ?? false;
  const [phase, setPhase] = useState<Phase>("read");
  const [metrics, setMetrics] = useState<Metrics | null>(null);
  const oldRef = useRef<HTMLSpanElement>(null);
  const newRef = useRef<HTMLSpanElement>(null);

  useLayoutEffect(() => {
    if (oldRef.current && newRef.current) setMetrics(measure(oldRef.current, newRef.current));
  }, []);

  useEffect(() => {
    if (reduce) {
      setPhase("proof");
      onPhase("proof");
      return;
    }
    const timers: number[] = [];
    const start = () => {
      for (const [p, at] of Object.entries(SCHEDULE) as [Exclude<Phase, "read">, number][]) {
        timers.push(
          window.setTimeout(() => {
            setPhase(p);
            onPhase(p);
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
  }, [reduce, onPhase]);

  const changed = phase === "morph" || phase === "proof";
  const track = metrics?.track ?? 0;
  const focused = { opacity: 1, filter: "blur(0em)", letterSpacing: `${track}em` };
  const unfocused = {
    opacity: 0,
    filter: `blur(${BLUR_EM}em)`,
    letterSpacing: `${track + OPEN_EM}em`,
  };

  return (
    <div className={styles.wrap} data-phase={phase}>
      <h1 className={styles.headline} aria-label={`${LEAD} ${NEW}, not ${OLD}.`}>
        <span aria-hidden="true" className={styles.line}>
          {LEAD}
        </span>
        <span aria-hidden="true" className={styles.line}>
          {reduce ? (
            <span>{NEW}</span>
          ) : (
            <motion.span
              className={styles.swap}
              initial={false}
              animate={
                metrics ? { width: `${changed ? metrics.newWidth : metrics.oldWidth}em` } : {}
              }
              transition={t.move}
              data-changed={changed || undefined}
            >
              <motion.span
                ref={oldRef}
                className={`${styles.word} ${styles.old}`}
                initial={false}
                animate={
                  metrics
                    ? {
                        ...(changed ? unfocused : focused),
                        backgroundPosition: phase === "read" ? "100% 0%" : "0% 0%",
                      }
                    : {}
                }
                transition={{
                  default: t.smooth,
                  backgroundPosition: phase === "read" ? { duration: 0 } : t.think,
                }}
              >
                {OLD}
              </motion.span>
              <motion.span
                ref={newRef}
                className={`${styles.word} ${styles.new}`}
                initial={false}
                animate={metrics ? (changed ? focused : unfocused) : {}}
                transition={{ ...t.smooth, delay: changed ? OVERLAP_S : 0 }}
              >
                {NEW}
                <motion.span
                  className={styles.light}
                  initial={false}
                  animate={{ opacity: phase === "morph" ? 1 : 0 }}
                  transition={phase === "morph" ? { duration: 0 } : t.smooth}
                >
                  {NEW}
                </motion.span>
              </motion.span>
            </motion.span>
          )}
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
