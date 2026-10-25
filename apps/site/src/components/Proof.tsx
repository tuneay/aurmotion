"use client";

import { motion as ui } from "@atelier/tokens";
import {
  animate,
  motion,
  useInView,
  useMotionValue,
  useReducedMotion,
  useTransform,
} from "motion/react";
import { useEffect, useId, useRef, useState } from "react";
import {
  CHANGE,
  changedFrames,
  describeFrame,
  FILM,
  FRAMES,
  identicalFrames,
} from "../content/proof.ts";
import { arrival, glowMs, t, uiSprings } from "../motion/tokens.ts";
import { OkMark, Sparkle } from "./Marks.tsx";
import styles from "./Proof.module.css";
import section from "./Section.module.css";

/** The frame label keeps clear of the card's edges: its anchor stays within 8–92% of the strip. */
const LABEL_RANGE = [8, 92] as const;

type Phase = "idle" | "think" | "glow" | "proof";

const FIRST = changedFrames[0] ?? 0;
const LAST = changedFrames.at(-1) ?? 0;
const RULER = [0, FILM.seconds / 2, FILM.seconds] as const;
const ALL_FRAMES = Array.from({ length: FRAMES }, (_, frame) => frame);

/** When the thinking line, running on `motion.think`, arrives over a frame, in seconds. */
function reach(frame: number): number {
  return arrival(t.think, (frame + 0.5) / FRAMES) * t.think.duration;
}

/** Cooling to ink spreads across one quick response, in the frames' order (HRK-03). */
function coolDelay(n: number): number {
  return (n / changedFrames.length) * uiSprings.quick.response;
}

function timecode(seconds: number): string {
  return `0:${String(seconds).padStart(2, "0")}`;
}

/**
 * The director's moment at full size (tasarim-sistemi.md §3.3): the thinking line passes and each
 * changed frame lights up in Kutup as it arrives over it; they glow for `motion.glow`, then cool
 * to a neutral band from left to right, and the proof appears.
 */
export function Proof() {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.6 });
  const reduce = useReducedMotion() ?? false;
  const gradient = useId();
  const [run, setRun] = useState(0);
  const [phase, setPhase] = useState<Phase>("idle");
  // The scrubbed frame, while a pointer hovers the strip or the slider has focus.
  const [scrub, setScrub] = useState<number | null>(null);
  const [focused, setFocused] = useState(false);
  const head = useMotionValue(0);
  const headLeft = useTransform(head, (v) => `${v}%`);
  const labelLeft = useTransform(
    head,
    (v) => `${Math.min(LABEL_RANGE[1], Math.max(LABEL_RANGE[0], v))}%`,
  );
  const scrubTo = (frame: number) => {
    const f = Math.max(0, Math.min(FRAMES - 1, frame));
    setScrub(f);
    // The playhead follows the hand with the drag spring (motion.drag).
    animate(head, ((f + 0.5) / FRAMES) * 100, reduce ? { duration: 0 } : t.drag);
  };
  const frameAt = (clientX: number, el: HTMLElement) => {
    const box = el.getBoundingClientRect();
    return Math.floor(((clientX - box.left) / box.width) * FRAMES);
  };
  const described = scrub === null ? null : describeFrame(scrub);
  const lit = phase === "think" || phase === "glow";
  // The glow cools calmly, never in a cut; under reduced motion it only fades.
  const cool = reduce ? t.fade : t.calm;

  useEffect(() => {
    if (inView) setRun((n) => (n === 0 ? 1 : n));
  }, [inView]);

  useEffect(() => {
    if (run === 0) return;
    if (reduce) {
      setPhase("proof");
      return;
    }
    setPhase("think");
    const glow = window.setTimeout(() => setPhase("glow"), ui.think.ms);
    const proof = window.setTimeout(() => setPhase("proof"), ui.think.ms + glowMs);
    return () => {
      window.clearTimeout(glow);
      window.clearTimeout(proof);
    };
  }, [run, reduce]);

  return (
    <section id="proof" className={section.section}>
      <div className={section.inner}>
        <header className={section.header}>
          <h2 className={section.title}>Only what you touch changes.</h2>
          <p className={section.lead}>
            Ask for one change and only those frames render again. Every other frame stays
            bit-for-bit identical, and the proof is right there on screen.
          </p>
        </header>
        <div ref={ref} className={`${section.card} ${styles.card}`}>
          <div className={styles.request}>
            <p className={styles.ask}>“{CHANGE.request}”</p>
            <span className={styles.diff}>
              <Sparkle className={styles.sparkle} />
              <span>{CHANGE.before.name}</span>
              <span aria-hidden="true">→</span>
              <span className={styles.after}>{CHANGE.after.name}</span>
            </span>
            <button
              type="button"
              className={styles.apply}
              onClick={() => setRun((n) => n + 1)}
              disabled={phase === "think" || phase === "glow"}
            >
              {run > 0 ? "Apply again" : "Apply"}
            </button>
          </div>

          <div className={styles.timeline}>
            <div className={styles.ruler} aria-hidden="true">
              {RULER.map((s) => (
                <span
                  key={s}
                  style={{
                    left: `${(s / FILM.seconds) * 100}%`,
                    translate: `${(-100 * s) / FILM.seconds}% 0`,
                  }}
                >
                  {timecode(s)}
                </span>
              ))}
            </div>
            <div className={styles.track}>
              {/* A native range input: keyboard, drag and screen readers come for free. */}
              <input
                type="range"
                className={styles.scrubber}
                min={0}
                max={FRAMES - 1}
                step={1}
                value={scrub ?? 0}
                aria-label="Scrub through the film's frames"
                aria-valuetext={
                  described
                    ? `Frame ${described.frame}, ${described.time}${phase === "proof" ? (described.changed ? ", changed" : ", identical") : ""}`
                    : undefined
                }
                onChange={(e) => scrubTo(Number(e.currentTarget.value))}
                onPointerMove={(e) => scrubTo(frameAt(e.clientX, e.currentTarget))}
                onPointerLeave={() => {
                  if (!focused) setScrub(null);
                }}
                onFocus={() => {
                  setFocused(true);
                  if (scrub === null) scrubTo(0);
                }}
                onBlur={() => {
                  setFocused(false);
                  setScrub(null);
                }}
              />
              <motion.span
                className={styles.playhead}
                style={{ left: headLeft }}
                initial={false}
                animate={{ opacity: described ? 1 : 0 }}
                transition={described ? t.quick : t.exit}
                aria-hidden="true"
              />
              <motion.span
                className={styles.frameLabel}
                style={{ left: labelLeft }}
                initial={false}
                animate={{ opacity: described ? 1 : 0 }}
                transition={described ? t.quick : t.exit}
                aria-hidden="true"
              >
                {described && (
                  <>
                    <span className={styles.frameNumber}>{described.frame}</span>
                    <span>{described.time}</span>
                    {phase === "proof" &&
                      (described.changed ? (
                        <span className={styles.frameState}>
                          <Sparkle className={styles.sparkle} />
                          changed
                        </span>
                      ) : (
                        <span className={styles.frameState}>
                          <OkMark className={styles.okSmall} />
                          identical
                        </span>
                      ))}
                  </>
                )}
              </motion.span>
              <motion.span
                key={run}
                className={styles.think}
                initial={{ scaleX: 0, opacity: 0 }}
                animate={
                  phase === "think"
                    ? { scaleX: 1, opacity: 1 }
                    : { scaleX: phase === "idle" ? 0 : 1, opacity: 0 }
                }
                transition={phase === "think" ? t.think : t.smooth}
              />
              <svg
                className={styles.strip}
                viewBox={`0 0 ${FRAMES} 40`}
                preserveAspectRatio="none"
                role="img"
                aria-label={`${FRAMES} frames; frames ${FIRST} to ${LAST} changed`}
              >
                <defs>
                  <linearGradient
                    id={gradient}
                    gradientUnits="userSpaceOnUse"
                    x1={FIRST}
                    x2={LAST + 1}
                    y1="0"
                    y2="0"
                  >
                    <stop offset="0" style={{ stopColor: "var(--color-ai-start)" }} />
                    <stop offset="1" style={{ stopColor: "var(--color-ai-end)" }} />
                  </linearGradient>
                </defs>
                {ALL_FRAMES.map((frame) => (
                  <rect
                    key={frame}
                    className={styles.frame}
                    x={frame + 0.2}
                    width="0.6"
                    y="0"
                    height="40"
                  />
                ))}
                {/* The band left behind: each changed frame cools from Kutup to ink, left to
                    right, in the order the line passed them (HRK-03). */}
                {changedFrames.map((frame, n) => (
                  <motion.rect
                    key={frame}
                    className={styles.changed}
                    x={frame + 0.2}
                    width="0.6"
                    y="0"
                    height="40"
                    initial={false}
                    animate={{ opacity: phase === "proof" ? 1 : 0 }}
                    transition={
                      phase === "proof" ? { ...cool, delay: reduce ? 0 : coolDelay(n) } : t.fade
                    }
                  />
                ))}
                {/* Each changed frame lights up as the thinking line passes over it. */}
                <g fill={`url(#${gradient})`}>
                  {changedFrames.map((frame, n) => (
                    <motion.rect
                      key={`${run}-${frame}`}
                      x={frame + 0.2}
                      width="0.6"
                      y="0"
                      height="40"
                      initial={{ opacity: 0 }}
                      animate={{ opacity: lit ? 1 : 0 }}
                      transition={
                        lit
                          ? { ...t.quick, delay: phase === "think" ? reach(frame) : 0 }
                          : { ...cool, delay: reduce ? 0 : coolDelay(n) }
                      }
                    />
                  ))}
                </g>
              </svg>
            </div>
          </div>

          <div className={styles.status}>
            <span className={styles.meta}>
              {FRAMES} frames · {FILM.fps} fps
            </span>
            <motion.span
              className={styles.result}
              initial={false}
              animate={phase === "proof" ? { opacity: 1 } : { opacity: 0 }}
              // The proof follows the band's cooling across the strip.
              transition={
                phase === "proof"
                  ? { ...t.quick, delay: reduce ? 0 : uiSprings.quick.response }
                  : t.exit
              }
            >
              <OkMark className={styles.ok} />
              {changedFrames.length} frames changed · {identicalFrames} identical, hash equal
            </motion.span>
          </div>
        </div>
      </div>
    </section>
  );
}
