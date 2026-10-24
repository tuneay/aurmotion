"use client";

import { scaleFrom } from "@atelier/tokens";
import { motion, useAnimate, useMotionValue } from "motion/react";
import { useState } from "react";
import { readMs, t, uiSprings } from "../../motion/tokens.ts";
import own from "./BrandScene.module.css";
import { OkMark, Sparkle, WarnMark } from "./Marks.tsx";
import styles from "./Scene.module.css";
import { type SceneProps, sleep, useTurn } from "./scene.tsx";

/**
 * What brand setup reads from a site (urun-akisi.md, A1). An unknown font license is recorded
 * and asked about, never assumed.
 */
const ROWS = [
  { label: "Logo", value: "vector", status: "ok" },
  { label: "Colors", value: "5 found", status: "ok" },
  { label: "Typeface", value: "license?", status: "ask" },
  { label: "Tone", value: "calm, exact", status: "ok" },
] as const;

const ROW_HEIGHT = 24;
const SCAN = ROWS.length * ROW_HEIGHT;

/** The director reads the brand: its thinking line passes each row and fills it in. */
export function BrandScene({ turn, onDone, still, className }: SceneProps) {
  const [scope, animate] = useAnimate<HTMLDivElement>();
  const [shown, setShown] = useState(still ? ROWS.length : 0);
  const [thinking, setThinking] = useState(false);
  const lineY = useMotionValue(0);

  useTurn(turn, onDone, async (alive) => {
    if (shown > 0) {
      setShown(0);
      await sleep(uiSprings.exit.response * 1000);
    }
    lineY.set(0);
    setThinking(true);
    // A row fills in the moment the line reaches its middle: the stagger comes from the layout.
    await animate(lineY, SCAN, {
      ...t.think,
      onUpdate: (y) => {
        if (alive()) setShown(Math.min(ROWS.length, Math.floor((y + ROW_HEIGHT / 2) / ROW_HEIGHT)));
      },
    });
    setShown(ROWS.length);
    setThinking(false);
    await sleep(readMs(ROWS.map((r) => `${r.label} ${r.value}`).join(" ")));
  });

  return (
    <div ref={scope} className={`${styles.scene} ${className ?? ""}`} aria-hidden="true">
      <div className={`${styles.card} ${own.card}`}>
        <div className={styles.head}>
          <span className={styles.title}>
            <Sparkle className={styles.sparkle} />
            Brand
          </span>
          <span className={styles.value}>yourproduct.com</span>
        </div>
        <div className={own.rows}>
          {ROWS.map((row, i) => (
            <div key={row.label} className={own.row}>
              <span>{row.label}</span>
              <motion.span
                className={own.found}
                initial={false}
                animate={
                  i < shown
                    ? { opacity: 1, scale: 1 }
                    : { opacity: 0, scale: still ? 1 : scaleFrom }
                }
                transition={i < shown ? t.quick : t.exit}
              >
                {row.value}
                {row.status === "ok" ? (
                  <OkMark className={`${styles.mark} ${styles.ok}`} />
                ) : (
                  <WarnMark className={`${styles.mark} ${styles.warn}`} />
                )}
              </motion.span>
            </div>
          ))}
          <motion.span
            className={own.scan}
            style={{ y: lineY }}
            initial={false}
            animate={{ opacity: thinking ? 1 : 0 }}
            transition={thinking ? { duration: 0 } : t.exit}
          />
        </div>
      </div>
    </div>
  );
}
