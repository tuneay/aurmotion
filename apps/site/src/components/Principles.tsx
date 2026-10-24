"use client";

import { motion, useInView, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { springAt, springs, t } from "../motion/tokens.ts";
import styles from "./Principles.module.css";
import section from "./Section.module.css";

/** Four of FELSEFE's principles, as a customer meets them. */
const PRINCIPLES = [
  {
    title: "No default springs",
    text: "Motion comes from signed tokens. The base spring settles in 0.5 s with zero bounce, and a framework's default never ships.",
    art: "spring",
  },
  {
    title: "Measured, not eyeballed",
    text: "Every claim is rendered and measured: curves, frames, decibels and milliseconds.",
    art: "measure",
  },
  {
    title: "Sound is half the picture",
    text: "Every visual event gets a designed sound or a deliberate silence, and cuts land on the beat.",
    art: "sound",
  },
  {
    title: "Same input, same bits",
    text: "The same document renders bit-for-bit identically on the same backend, so a fix never drifts.",
    art: "bits",
  },
] as const;

type ArtKind = (typeof PRINCIPLES)[number]["art"];

/** The spring plot spans 1 s; the sound strip holds four beats at 120 bpm, 2 s. */
const PLOT_S = 1;
const BEAT_S = 0.5;
const SOUND_S = BEAT_S * 4;

/** `spring.smooth` over 1 s, drawn from the same function the site animates with. */
const SPRING_PATH = Array.from({ length: 49 }, (_, i) => {
  const v = springAt(springs.smooth, (i / 48) * PLOT_S);
  return `${i === 0 ? "M" : "L"}${(i * 2.5).toFixed(2)} ${(36 - v * 28).toFixed(2)}`;
}).join("");

/** A waveform with a transient on every beat (four beats in the box). */
const WAVE = Array.from({ length: 30 }, (_, i) => {
  const phase = (i % 7.5) / 7.5;
  return 4 + 24 * Math.exp(-phase * 4) * (0.6 + 0.4 * (Math.abs(Math.sin(i * 7.31)) % 1));
});

const TICKS = Array.from({ length: 25 }, (_, i) => i);

/**
 * Each glyph shows its principle once: the curve plots in real time, the ruler's marks rise in
 * order of position (HRK-03), a playhead plays the beats, the second render settles exactly onto
 * the first. `live` false draws the end state; the parent remounts the glyph to replay it.
 */
function Art({ kind, live }: { kind: ArtKind; live: boolean }) {
  const from = <T,>(start: T) => (live ? start : false);
  switch (kind) {
    case "spring":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          <defs>
            <clipPath id="principle-plot">
              {/* Time runs left to right, so revealing the plot linearly over 1 s is real time. */}
              <motion.rect
                x="-2"
                y="0"
                height="40"
                initial={from({ width: 0 })}
                animate={{ width: 124 }}
                transition={t.linear(PLOT_S * 1000)}
              />
            </clipPath>
          </defs>
          <line className={styles.guide} x1="0" x2="120" y1="8" y2="8" />
          <path className={styles.ink} d={SPRING_PATH} clipPath="url(#principle-plot)" />
        </svg>
      );
    case "measure":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          {TICKS.map((i) => {
            const major = i % 6 === 0;
            return (
              <motion.line
                key={i}
                className={major ? styles.ink : styles.guide}
                x1={i * 5}
                x2={i * 5}
                y1={major ? 14 : 24}
                y2="36"
                style={{ transformBox: "fill-box", originY: 1 }}
                initial={from({ scaleY: major ? 0.2 : 1 })}
                animate={{ scaleY: 1 }}
                transition={{ ...t.quick, delay: (i / TICKS.length) * 0.3 }}
              />
            );
          })}
        </svg>
      );
    case "sound":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          {WAVE.map((h, i) => (
            <rect
              // biome-ignore lint/suspicious/noArrayIndexKey: bars are a fixed, ordered series
              key={i}
              className={styles.bar}
              x={i * 4}
              width="2.5"
              y={(20 - h / 2).toFixed(2)}
              height={h.toFixed(2)}
              rx="1"
            />
          ))}
          {/* Playback runs in real time: linear by definition. */}
          <motion.line
            className={styles.playhead}
            x1="0"
            x2="0"
            y1="2"
            y2="38"
            initial={from({ x: 0, opacity: 1 })}
            animate={{ x: 120, opacity: 0 }}
            transition={{
              x: t.linear(SOUND_S * 1000),
              opacity: { ...t.exit, delay: live ? SOUND_S : 0 },
            }}
          />
        </svg>
      );
    case "bits":
      // Two renders of the same frame; the second lands exactly on the first, then they are equal.
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          <g transform="translate(0 2)">
            <rect className={styles.frame} width="52" height="36" rx="3" />
            <circle className={styles.fill} cx="18" cy="18" r="7" />
            <rect className={styles.fill} x="30" y="11" width="12" height="14" rx="1.5" />
          </g>
          <g transform="translate(68 2)">
            <rect className={styles.frame} width="52" height="36" rx="3" />
            <motion.g
              initial={from({ x: 5, y: -3, opacity: 0.4 })}
              animate={{ x: 0, y: 0, opacity: 1 }}
              transition={t.move}
            >
              <circle className={styles.fill} cx="18" cy="18" r="7" />
              <rect className={styles.fill} x="30" y="11" width="12" height="14" rx="1.5" />
            </motion.g>
          </g>
          <motion.path
            className={styles.ink}
            d="M56 16h8M56 22h8"
            initial={from({ pathLength: 0 })}
            animate={{ pathLength: 1 }}
            transition={{ ...t.quick, delay: live ? springs.snappy.response : 0 }}
          />
        </svg>
      );
  }
}

function Principle({ principle }: { principle: (typeof PRINCIPLES)[number] }) {
  const ref = useRef<HTMLLIElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.6 });
  const reduce = useReducedMotion() ?? false;
  // 0 until it is seen; every count after that plays the glyph once more.
  const [run, setRun] = useState(0);
  useEffect(() => {
    if (inView && !reduce) setRun((n) => (n === 0 ? 1 : n));
  }, [inView, reduce]);
  return (
    <li
      ref={ref}
      className={styles.item}
      onPointerEnter={() => {
        if (!reduce && run > 0) setRun((n) => n + 1);
      }}
    >
      <Art key={run} kind={principle.art} live={run > 0} />
      <h3 className={section.cardTitle}>{principle.title}</h3>
      <p className={section.cardText}>{principle.text}</p>
    </li>
  );
}

export function Principles() {
  return (
    <section id="principles" className={section.section}>
      <div className={section.inner}>
        <header className={section.header}>
          <h2 className={section.title}>High floor, open ceiling.</h2>
          <p className={section.lead}>
            Every film clears the same gates before anyone sees it. Taste starts where the floor
            ends.
          </p>
        </header>
        <ul className={styles.grid}>
          {PRINCIPLES.map((p) => (
            <Principle key={p.title} principle={p} />
          ))}
        </ul>
      </div>
    </section>
  );
}
