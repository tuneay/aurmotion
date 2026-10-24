"use client";

import { motion, useReducedMotion, type Variants } from "motion/react";
import { useId } from "react";
import { brand } from "../content/brand.ts";
import { t } from "../motion/tokens.ts";
import styles from "./Logo.module.css";

// The Anahtar mark on its 96-unit x-height grid (ADR 0023, docs/marka/).
const VIEWBOX = "-2 -1 106 98";
const DISC = { cx: 47.4, cy: 48, r: 48.6 };
const STEM = { x: 72, width: 30, height: 96 };
const FILLETS = "M69.11 4.52A2 2 0 0 0 72 2.73L72 6.49ZM69.11 91.48A2 2 0 0 1 72 93.27L72 89.51Z";

/** The sparkle cut-out has three drawings; small sizes get longer arms and rounder tips. */
const DRAWINGS = {
  big: {
    sparkle:
      "M43 26.5C43 38.33 52.67 48 64.5 48C52.67 48 43 57.67 43 69.5C43 57.67 33.33 48 21.5 48C33.33 48 43 38.33 43 26.5Z",
    tip: 1.6,
  },
  mid: {
    sparkle:
      "M43 25C43 36.04 54.96 48 66 48C54.96 48 43 59.96 43 71C43 59.96 31.04 48 20 48C31.04 48 43 36.04 43 25Z",
    tip: 2.6,
  },
  small: {
    sparkle:
      "M43 23C43 32.5 58.5 48 68 48C58.5 48 43 63.5 43 73C43 63.5 27.5 48 18 48C27.5 48 43 32.5 43 23Z",
    tip: 3.6,
  },
} as const;

type Tier = keyof typeof DRAWINGS;

function tier(px: number): Tier {
  if (px >= 48) return "big";
  return px >= 24 ? "mid" : "small";
}

interface MarkProps {
  /** Rendered height in CSS pixels; picks the drawing. */
  px: number;
  className?: string | undefined;
}

/**
 * Replaying the logo's build (ADR 0023 §hareket) when a parent switches to its "hover" variant:
 * the stem drops, the disc slides in, the sparkle settles last. Each starts part-way, so the mark
 * gathers itself without ever vanishing. Outside a hover parent the variants stay idle.
 */
const REBUILD = {
  stem: { rest: { scaleY: 1 }, hover: { scaleY: [0.35, 1], transition: t.stem } },
  disc: { rest: { x: 0 }, hover: { x: [-24, 0], transition: { ...t.snappy, delay: 0.1 } } },
  sparkle: {
    rest: { scale: 1 },
    hover: { scale: [0, 1], transition: { ...t.snappy, delay: 0.5 } },
  },
} satisfies Record<string, Variants>;

/** The mark alone, in the current text color. */
export function Mark({ px, className }: MarkProps) {
  const id = useId();
  const drawing = DRAWINGS[tier(px)];
  return (
    <svg viewBox={VIEWBOX} className={className} aria-hidden="true" focusable="false">
      <defs>
        <mask id={id} maskUnits="userSpaceOnUse" x="-10" y="-10" width="130" height="120">
          <rect x="-10" y="-10" width="130" height="120" fill="#fff" />
          <motion.path
            d={drawing.sparkle}
            fill="#000"
            stroke="#000"
            strokeWidth={drawing.tip}
            strokeLinejoin="round"
            style={{ transformBox: "fill-box", transformOrigin: "center" }}
            variants={REBUILD.sparkle}
          />
        </mask>
      </defs>
      <g mask={`url(#${id})`} fill="currentColor">
        <motion.circle cx={DISC.cx} cy={DISC.cy} r={DISC.r} variants={REBUILD.disc} />
        <motion.rect
          x={STEM.x}
          y="0"
          width={STEM.width}
          height={STEM.height}
          style={{ transformBox: "fill-box", originY: 0 }}
          variants={REBUILD.stem}
        />
        {tier(px) === "big" && <path d={FILLETS} />}
      </g>
    </svg>
  );
}

/** Mark and wordmark locked up: the mark's base sits on the baseline (ADR 0023). */
export function Lockup({ size }: { size: number }) {
  return (
    <span className={styles.lockup} style={{ fontSize: size }}>
      <Mark px={size * 0.76} className={styles.mark} />
      <span className={styles.word}>aurmotion</span>
    </span>
  );
}

/** Superellipse |x|^5 + |y|^5 = 1: the macOS body, 824 of 1024 units (ADR 0023). */
const SQUIRCLE = (() => {
  const n = 5;
  const a = 40.25;
  const c = 50;
  const points: string[] = [];
  for (let k = 0; k < 120; k++) {
    const angle = (k / 120) * Math.PI * 2;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const x = c + a * Math.sign(cos) * Math.abs(cos) ** (2 / n);
    const y = c + a * Math.sign(sin) * Math.abs(sin) ** (2 / n);
    points.push(`${x.toFixed(2)} ${y.toFixed(2)}`);
  }
  return `M${points.join("L")}Z`;
})();

/** The app icon's mark takes 55% of the body's width: 44 of 100 units with the margin. */
const ICON_MARK = { width: 44, height: (44 * 98) / 106 };

interface AppIconProps {
  px: number;
  /** False keeps the mark unbuilt; true plays the logo's entrance (ADR 0023 §hareket). */
  play: boolean;
}

/**
 * The app icon. Entrance: the stem drops (`ease.glide`, 450 ms), the disc slides in from the
 * left (`spring.snappy`, from 100 ms), the sparkle settles last (`spring.snappy`, from 500 ms).
 * Reduced motion keeps only the logo's 250 ms fade.
 */
export function AppIcon({ px, play }: AppIconProps) {
  const id = useId();
  const reduce = useReducedMotion() ?? false;
  const drawing = DRAWINGS[tier((px * ICON_MARK.width) / 100)];
  const state = play ? "in" : "out";
  // Under reduced motion nothing moves; only the mark as a whole fades in.
  const still = { out: {}, in: {} };
  return (
    <svg width={px} height={px} viewBox="0 0 100 100" role="img" aria-label="aurmotion app icon">
      <defs>
        <clipPath id={`${id}-body`}>
          <path d={SQUIRCLE} />
        </clipPath>
        <radialGradient id={`${id}-light`} gradientUnits="userSpaceOnUse" cx="90" cy="90" r="66">
          <stop offset="0" stopColor={brand.kutup[0]} />
          <stop offset="0.42" stopColor={brand.kutup[1]} stopOpacity="0.5" />
          <stop offset="1" stopColor={brand.kutup[1]} stopOpacity="0" />
        </radialGradient>
        <mask id={`${id}-mark`} maskUnits="userSpaceOnUse" x="-10" y="-10" width="130" height="120">
          <rect x="-10" y="-10" width="130" height="120" fill="#fff" />
          <motion.path
            d={drawing.sparkle}
            fill="#000"
            stroke="#000"
            strokeWidth={drawing.tip}
            strokeLinejoin="round"
            style={{ transformBox: "fill-box", transformOrigin: "center" }}
            initial="out"
            animate={state}
            variants={
              reduce
                ? still
                : { out: { scale: 0 }, in: { scale: 1, transition: { ...t.snappy, delay: 0.5 } } }
            }
          />
        </mask>
      </defs>
      <path d={SQUIRCLE} fill={brand.black} />
      <rect width="100" height="100" clipPath={`url(#${id}-body)`} fill={`url(#${id}-light)`} />
      <svg
        x={50 - ICON_MARK.width / 2}
        y={50 - ICON_MARK.height / 2}
        width={ICON_MARK.width}
        height={ICON_MARK.height}
        viewBox={VIEWBOX}
        overflow="visible"
        aria-hidden="true"
      >
        <motion.g
          mask={`url(#${id}-mark)`}
          fill={brand.markOnBlack}
          initial="out"
          animate={state}
          variants={
            reduce
              ? { out: { opacity: 0 }, in: { opacity: 1, transition: t.logoFade } }
              : { out: { opacity: 1 }, in: { opacity: 1 } }
          }
        >
          <motion.circle
            cx={DISC.cx}
            cy={DISC.cy}
            r={DISC.r}
            variants={
              reduce
                ? still
                : {
                    out: { x: -70, opacity: 0 },
                    in: {
                      x: 0,
                      opacity: 1,
                      transition: {
                        x: { ...t.snappy, delay: 0.1 },
                        opacity: { ...t.linear(100), delay: 0.1 },
                      },
                    },
                  }
            }
          />
          <motion.rect
            x={STEM.x}
            y="0"
            width={STEM.width}
            height={STEM.height}
            style={{ transformBox: "fill-box", originY: 0 }}
            variants={
              reduce ? still : { out: { scaleY: 0 }, in: { scaleY: 1, transition: t.stem } }
            }
          />
          {drawing === DRAWINGS.big && (
            <motion.path
              d={FILLETS}
              variants={
                reduce
                  ? still
                  : {
                      out: { opacity: 0 },
                      in: { opacity: 1, transition: { ...t.linear(100), delay: 0.45 } },
                    }
              }
            />
          )}
        </motion.g>
      </svg>
    </svg>
  );
}
