"use client";

import { scaleFrom, motion as ui } from "@atelier/tokens";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { type Letter, morphLetters } from "../content/morph.ts";
import { glowMs, readMs, springs, t } from "../motion/tokens.ts";
import styles from "./HeroHeadline.module.css";

const LEAD = "Direct motion with";
const OLD = "keyframes";
const NEW = "words";
const STOP = ".";

/** Words the edit leaves alone; the proof counts them. */
const UNTOUCHED = LEAD.split(" ").length;

const LETTERS = morphLetters(OLD, NEW);

/**
 * The director's edit, staged on the headline (tasarim-sistemi.md §3.3). The line is read; a wave
 * of Kutup light passes over the old word; its letters morph into the new word, the shared ones
 * carried across; the light holds for `motion.glow` and turns into proof.
 */
export const PHASES = ["read", "think", "morph", "proof"] as const;
export type Phase = (typeof PHASES)[number];

/** When each phase starts, in ms from the moment the page is visible. */
const SCHEDULE: Record<Exclude<Phase, "read">, number> = (() => {
  const think = readMs(`${LEAD} ${OLD}${STOP}`);
  const morph = think + ui.think.ms;
  return { think, morph, proof: morph + springs.snappy.response * 1000 + glowMs };
})();

/** The light wave crosses the word in the first 60% of the thinking time. */
const WAVE_S = (ui.think.ms / 1000) * 0.6;
/** Arriving letters follow each other over 120 ms, ordered by position (HRK-03). */
const SPREAD_S = 0.12;

/**
 * Letters set one by one lose the font's kerning. Each pair's kerning is measured once with the
 * page's own font (canvas measureText kerns) and given back as a right margin, in em.
 */
function measureKerning(el: HTMLElement): Map<string, number> {
  const kerns = new Map<string, number>();
  const ctx = document.createElement("canvas").getContext("2d");
  if (!ctx) return kerns;
  const style = getComputedStyle(el);
  const size = Number.parseFloat(style.fontSize);
  ctx.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
  ctx.fontKerning = "normal";
  const width = (s: string) => ctx.measureText(s).width;
  for (const word of [OLD, NEW]) {
    const chars = [...word, STOP];
    for (let i = 0; i < chars.length - 1; i++) {
      const pair = `${chars[i]}${chars[i + 1]}`;
      kerns.set(pair, (width(pair) - width(chars[i] ?? "") - width(chars[i + 1] ?? "")) / size);
    }
  }
  return kerns;
}

function kernAfter(kerns: Map<string, number>, letters: Letter[], i: number): string {
  const next = letters[i + 1]?.ch ?? STOP;
  return `${kerns.get(`${letters[i]?.ch ?? ""}${next}`) ?? 0}em`;
}

/** Each letter's light is its place on the Kutup gradient. */
function lightOf(letter: Letter): string {
  return `color-mix(in oklch, var(--color-ai-start), var(--color-ai-end) ${Math.round(letter.at * 100)}%)`;
}

interface HeroHeadlineProps {
  /** Reports each phase, so the eyebrow and the sky can answer the director. */
  onPhase: (phase: Phase) => void;
}

export function HeroHeadline({ onPhase }: HeroHeadlineProps) {
  const reduce = useReducedMotion() ?? false;
  const [phase, setPhase] = useState<Phase>("read");
  const [kerns, setKerns] = useState<Map<string, number>>(() => new Map());
  const ref = useRef<HTMLHeadingElement>(null);

  useLayoutEffect(() => {
    if (ref.current) setKerns(measureKerning(ref.current));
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

  // The light comes on one frame after the word is split, so the wave starts from unlit letters.
  const [lit, setLit] = useState(false);
  useEffect(() => {
    if (phase === "think") {
      const frame = requestAnimationFrame(() => setLit(true));
      return () => cancelAnimationFrame(frame);
    }
    if (phase === "proof") setLit(false);
    return undefined;
  }, [phase]);

  // Until the light reaches it, the old word is one run of text with the font's own kerning.
  const split = phase !== "read";
  const letters = phase === "read" || phase === "think" ? LETTERS.from : LETTERS.to;

  return (
    <div className={styles.wrap} data-phase={phase}>
      <h1 ref={ref} className={styles.headline} aria-label={`${LEAD} ${NEW}, not ${OLD}.`}>
        <span aria-hidden="true" className={styles.line}>
          {LEAD}
        </span>
        <span aria-hidden="true" className={styles.line}>
          {!split && OLD}
          {split && (
            <AnimatePresence mode="popLayout" initial={false}>
              {letters.map((letter, i) => (
                <motion.span
                  key={letter.key}
                  layout="position"
                  className={styles.letter}
                  style={{ marginRight: kernAfter(kerns, letters, i) }}
                  initial={{ opacity: 0, y: "0.32em", filter: "blur(0.12em)" }}
                  animate={{
                    opacity: 1,
                    y: "0em",
                    filter: "blur(0em)",
                    transition: { ...t.move, delay: letter.at * SPREAD_S },
                  }}
                  exit={{
                    opacity: 0,
                    y: "-0.32em",
                    filter: "blur(0.12em)",
                    transition: { ...t.quick, delay: letter.at * SPREAD_S * 0.5 },
                  }}
                  transition={t.move}
                >
                  <motion.span
                    className={styles.ink}
                    initial={{ opacity: 0 }}
                    animate={{ opacity: lit ? 0 : 1 }}
                    transition={
                      lit
                        ? { ...t.quick, delay: letter.at * WAVE_S }
                        : { ...t.smooth, delay: letter.at * SPREAD_S }
                    }
                  >
                    {letter.ch}
                  </motion.span>
                  <motion.span
                    className={styles.light}
                    style={{ color: lightOf(letter) }}
                    initial={{ opacity: 1 }}
                    animate={{ opacity: lit ? 1 : 0 }}
                    transition={
                      lit
                        ? { ...t.quick, delay: letter.at * WAVE_S }
                        : { ...t.smooth, delay: letter.at * SPREAD_S }
                    }
                  >
                    {letter.ch}
                  </motion.span>
                </motion.span>
              ))}
            </AnimatePresence>
          )}
          <motion.span layout="position" className={styles.stop} transition={t.move}>
            {STOP}
          </motion.span>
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
