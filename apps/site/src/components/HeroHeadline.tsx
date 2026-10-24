"use client";

import { scaleFrom, motion as ui } from "@atelier/tokens";
import { motion, useReducedMotion } from "motion/react";
import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { glowMs, readMs, springs, t } from "../motion/tokens.ts";
import styles from "./HeroHeadline.module.css";
import { OkMark, Sparkle } from "./scene/Marks.tsx";

const LEAD = "Direct motion with";
const OLD = "keyframes";
const NEW = "words";

/** Words the edit leaves alone; the proof counts them. */
const UNTOUCHED = LEAD.split(" ").length;

/**
 * The edit, staged on the headline. The line is read. An edit panel opens under the old word with
 * the director's suggestion, and a pointer glides onto the word. It presses and holds; a ring of
 * Kutup fills while the hold builds. When the ring closes, the change lands at once: the held
 * energy bursts as light, the old word drops out, the new one snaps in, and the panel says it is
 * applied. Then everything withdraws and the proof appears. Whole words, so kerning stays.
 */
export const PHASES = ["read", "panel", "hold", "swap", "proof"] as const;
export type Phase = (typeof PHASES)[number];

/** The pointer settles in one perceptual duration of `spring.smooth`. */
const GLIDE_MS = springs.smooth.response * 1000;
/** Holding is time adding up, so it runs as long as the director's thinking line. */
const HOLD_MS = ui.think.ms;

/** When each phase starts, in ms from the moment the page is visible. */
const SCHEDULE: Record<Exclude<Phase, "read">, number> = (() => {
  const panel = readMs(`${LEAD} ${OLD}.`);
  const hold = panel + GLIDE_MS;
  const swap = hold + HOLD_MS;
  return { panel, hold, swap, proof: swap + glowMs };
})();

/** The pointer comes in from below right of the word and leaves the same way, in em. */
const ENTER_EM = { x: 2.4, y: 1.7 };
const LEAVE_EM = { x: 3.2, y: 2.6 };

/** The hold ring around the pointer's tip. */
const RING_R = 13;
const RING_C = 2 * Math.PI * RING_R;

interface Metrics {
  /** The headline's size in px, for em offsets. */
  size: number;
  oldWidth: number;
  newWidth: number;
  /** The old word's centre, relative to the headline box. */
  target: { x: number; y: number };
}

function measure(box: HTMLElement, old: HTMLElement, next: HTMLElement): Metrics {
  const size = Number.parseFloat(getComputedStyle(old).fontSize);
  const b = box.getBoundingClientRect();
  const o = old.getBoundingClientRect();
  // Widths from layout, not from the box on screen: the new word waits scaled up by 8%.
  return {
    size,
    oldWidth: old.offsetWidth / size,
    newWidth: next.offsetWidth / size,
    target: { x: o.left - b.left + o.width / 2, y: o.top - b.top + o.height * 0.55 },
  };
}

interface HeroHeadlineProps {
  /** Reports each phase, so the eyebrow and the sky can answer the edit. */
  onPhase: (phase: Phase) => void;
}

export function HeroHeadline({ onPhase }: HeroHeadlineProps) {
  const reduce = useReducedMotion() ?? false;
  const [phase, setPhase] = useState<Phase>("read");
  const [metrics, setMetrics] = useState<Metrics | null>(null);
  const boxRef = useRef<HTMLDivElement>(null);
  const oldRef = useRef<HTMLSpanElement>(null);
  const newRef = useRef<HTMLSpanElement>(null);
  const ringId = useId();

  // Measured on mount and again on resize, since the headline's size follows the viewport.
  useLayoutEffect(() => {
    const update = () => {
      if (boxRef.current && oldRef.current && newRef.current) {
        setMetrics(measure(boxRef.current, oldRef.current, newRef.current));
      }
    };
    update();
    window.addEventListener("resize", update);
    return () => window.removeEventListener("resize", update);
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

  const at = (p: Phase) => PHASES.indexOf(phase) >= PHASES.indexOf(p);
  const swapped = at("swap");
  const holding = phase === "hold";
  const editing = phase === "panel" || phase === "hold" || phase === "swap";

  // Pointer positions, from the measured word.
  const em = metrics?.size ?? 0;
  const target = metrics?.target ?? { x: 0, y: 0 };
  const pointer =
    phase === "read"
      ? { x: target.x + ENTER_EM.x * em, y: target.y + ENTER_EM.y * em, opacity: 0 }
      : phase === "proof"
        ? { x: target.x + LEAVE_EM.x * em, y: target.y + LEAVE_EM.y * em, opacity: 0 }
        : { ...target, opacity: 1 };

  return (
    <div className={styles.wrap} data-phase={phase}>
      <div ref={boxRef} className={styles.box}>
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
                  metrics ? { width: `${swapped ? metrics.newWidth : metrics.oldWidth}em` } : {}
                }
                transition={t.snappy}
              >
                {/* Selected while it is held; the selection follows the cell to the new width. */}
                <motion.span
                  className={styles.selection}
                  initial={false}
                  animate={{ opacity: holding || phase === "swap" ? 1 : 0 }}
                  transition={holding ? t.quick : t.smooth}
                />
                {/* The held energy, released as Kutup light at the moment of change. */}
                <motion.span
                  className={styles.burst}
                  initial={false}
                  animate={
                    phase === "swap"
                      ? { opacity: [0, 1, 0], scale: [0.6, 1, 1.25] }
                      : { opacity: 0, scale: 0.6 }
                  }
                  transition={phase === "swap" ? t.think : t.fade}
                />
                <motion.span
                  ref={oldRef}
                  className={`${styles.word} ${styles.old}`}
                  initial={false}
                  animate={
                    swapped
                      ? { opacity: 0, scale: 0.94, filter: "blur(0.04em)" }
                      : { opacity: 1, scale: holding ? 0.985 : 1, filter: "blur(0em)" }
                  }
                  transition={swapped ? t.exit : t.quick}
                >
                  {OLD}
                </motion.span>
                <motion.span
                  ref={newRef}
                  className={`${styles.word} ${styles.new}`}
                  initial={false}
                  animate={swapped ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 1.08 }}
                  transition={swapped ? t.snappy : { duration: 0 }}
                >
                  {NEW}
                  <motion.span
                    className={styles.light}
                    initial={false}
                    animate={{ opacity: phase === "swap" ? 1 : 0 }}
                    transition={phase === "swap" ? { duration: 0 } : t.smooth}
                  >
                    {NEW}
                  </motion.span>
                </motion.span>
              </motion.span>
            )}
            .
          </span>
        </h1>

        {!reduce && (
          <>
            {/* The edit panel: the director's suggestion, applied by holding. */}
            <motion.div
              className={styles.panel}
              aria-hidden="true"
              initial={false}
              animate={
                editing ? { opacity: 1, scale: 1, y: 0 } : { opacity: 0, scale: scaleFrom, y: -4 }
              }
              transition={editing ? t.quick : t.exit}
            >
              <Sparkle className={styles.panelMark} />
              <span className={styles.from}>{OLD}</span>
              <span className={styles.arrow}>→</span>
              <span className={styles.to}>{NEW}</span>
              <span className={styles.rule} />
              <span className={styles.hint}>
                <motion.span
                  initial={false}
                  animate={{ opacity: swapped ? 0 : 1 }}
                  transition={swapped ? t.exit : t.quick}
                >
                  Hold to apply
                </motion.span>
                <motion.span
                  initial={false}
                  animate={{ opacity: swapped ? 1 : 0 }}
                  transition={swapped ? t.quick : t.exit}
                >
                  <OkMark className={styles.ok} />
                  Applied
                </motion.span>
              </span>
            </motion.div>

            {/* A pointer that glides in, presses, holds, and lets go. */}
            {metrics && (
              <motion.div
                className={styles.pointer}
                aria-hidden="true"
                initial={false}
                animate={{ ...pointer, scale: holding ? 0.88 : 1 }}
                transition={{
                  x: t.smooth,
                  y: t.smooth,
                  opacity: pointer.opacity ? t.quick : t.exit,
                  scale: holding ? t.exit : t.quick,
                }}
              >
                <svg viewBox="-16 -16 40 40" className={styles.pointerSvg} aria-hidden="true">
                  <defs>
                    <linearGradient id={ringId} x1="0" y1="0" x2="1" y2="1">
                      <stop offset="0" style={{ stopColor: "var(--color-ai-start)" }} />
                      <stop offset="1" style={{ stopColor: "var(--color-ai-end)" }} />
                    </linearGradient>
                  </defs>
                  <motion.circle
                    className={styles.ring}
                    stroke={`url(#${ringId})`}
                    r={RING_R}
                    cx="0"
                    cy="0"
                    strokeDasharray={RING_C}
                    initial={false}
                    animate={
                      holding
                        ? { strokeDashoffset: 0, opacity: 1 }
                        : { strokeDashoffset: RING_C, opacity: 0 }
                    }
                    transition={
                      holding
                        ? { strokeDashoffset: t.linear(HOLD_MS), opacity: t.quick }
                        : { strokeDashoffset: { duration: 0 }, opacity: t.exit }
                    }
                  />
                  <path
                    className={styles.arrowShape}
                    d="M0 0V17.2L4.1 13.3L7 19.6L9.9 18.3L7.1 12.2L12.6 12Z"
                  />
                </svg>
              </motion.div>
            )}
          </>
        )}
      </div>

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
