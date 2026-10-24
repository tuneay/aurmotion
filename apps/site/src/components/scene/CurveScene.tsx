"use client";

import { motion, useAnimate, useMotionValue, useTransform } from "motion/react";
import { useState } from "react";
import { readMs, type Spring, springAt, springs, t } from "../../motion/tokens.ts";
import own from "./CurveScene.module.css";
import { OkMark, WarnMark } from "./Marks.tsx";
import styles from "./Scene.module.css";
import { Cursor, centerOf, type SceneProps, sleep, useCursor, useTurn } from "./scene.tsx";

/** The framework default spring the HRK-10 linter flags: T 628 ms, b 0.5 (atelier-perception). */
const FRAMEWORK_DEFAULT: Spring = { response: 0.628, bounce: 0.5 };
const FIXED = springs.smooth;
const FIXED_NAME = "spring.smooth";

/** Plot: position over 1.2 s, with headroom for the default's 16% overshoot. */
const PLOT = { width: 192, height: 64, span: 1.2, top: 1.25, samples: 72 } as const;

function plot(spring: Spring): string {
  let d = "";
  for (let i = 0; i <= PLOT.samples; i++) {
    const v = springAt(spring, (PLOT.span * i) / PLOT.samples);
    const x = (PLOT.width * i) / PLOT.samples;
    const y = PLOT.height - (v / PLOT.top) * PLOT.height;
    d += `${i === 0 ? "M" : "L"}${x.toFixed(2)} ${y.toFixed(2)}`;
  }
  return d;
}

function between(p: number): Spring {
  return {
    response: FRAMEWORK_DEFAULT.response + (FIXED.response - FRAMEWORK_DEFAULT.response) * p,
    bounce: FRAMEWORK_DEFAULT.bounce + (FIXED.bounce - FRAMEWORK_DEFAULT.bounce) * p,
  };
}

const TARGET_Y = PLOT.height - PLOT.height / PLOT.top;
const REST = { x: 196, y: 158 };

/** The linter flags a framework's default spring; a designer applies the fix. */
export function CurveScene({ turn, onDone, still, className }: SceneProps) {
  const [scope, animate] = useAnimate<HTMLDivElement>();
  const progress = useMotionValue(still ? 1 : 0);
  const path = useTransform(progress, (p) => plot(between(p)));
  const values = useTransform(progress, (p) => {
    const s = between(p);
    return `T ${Math.round(s.response * 1000)} ms · b ${s.bounce.toFixed(2)}`;
  });
  const [fixed, setFixed] = useState(still);
  const cursor = useCursor(REST);

  useTurn(turn, onDone, async () => {
    if (progress.get() > 0) {
      await animate("[data-plot]", { opacity: 0 }, t.exit);
      progress.set(0);
      setFixed(false);
      await animate("[data-plot]", { opacity: 1 }, t.quick);
    }
    const badge = centerOf(scope, "[data-badge]");
    await Promise.all([animate(cursor.x, badge.x, t.move), animate(cursor.y, badge.y, t.move)]);
    await animate(cursor.scale, 0.9, t.exit);
    setFixed(true);
    animate(cursor.scale, 1, t.quick);
    await animate(progress, 1, t.move);
    await Promise.all([animate(cursor.x, REST.x, t.move), animate(cursor.y, REST.y, t.move)]);
    await sleep(readMs(FIXED_NAME));
  });

  return (
    <div ref={scope} className={`${styles.scene} ${className ?? ""}`} aria-hidden="true">
      <div className={`${styles.card} ${own.card}`}>
        <div className={styles.head}>
          <span className={styles.title}>Logo</span>
          <span className={styles.badge} data-badge>
            <motion.span initial={false} animate={{ opacity: fixed ? 0 : 1 }} transition={t.exit}>
              <WarnMark className={`${styles.mark} ${styles.warn}`} />
              default spring
            </motion.span>
            <motion.span initial={false} animate={{ opacity: fixed ? 1 : 0 }} transition={t.quick}>
              <OkMark className={`${styles.mark} ${styles.ok}`} />
              {FIXED_NAME}
            </motion.span>
          </span>
        </div>
        <svg
          className={own.plot}
          viewBox={`0 0 ${PLOT.width} ${PLOT.height}`}
          width={PLOT.width}
          height={PLOT.height}
          aria-hidden="true"
          data-plot
        >
          <line className={own.target} x1="0" x2={PLOT.width} y1={TARGET_Y} y2={TARGET_Y} />
          <motion.path className={own.curve} d={path} />
        </svg>
        <motion.p className={`${styles.value} ${own.values}`}>{values}</motion.p>
      </div>
      {!still && <Cursor values={cursor} person={1} name="designer" />}
    </div>
  );
}
