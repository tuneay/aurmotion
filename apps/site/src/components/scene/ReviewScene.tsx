"use client";

import { scaleFrom } from "@atelier/tokens";
import { motion, useAnimate } from "motion/react";
import { useState } from "react";
import { readMs, t, uiSprings } from "../../motion/tokens.ts";
import own from "./ReviewScene.module.css";
import styles from "./Scene.module.css";
import { Cursor, centerOf, type SceneProps, sleep, useCursor, useTurn } from "./scene.tsx";

/** Four seconds of film, 0:10 to 0:14, at 52 px per second; a tick every half second. */
const FROM_S = 10;
const SECONDS = 4;
const PX_PER_S = 52;
const TICKS = Array.from({ length: SECONDS * 2 + 1 }, (_, i) => i / 2);

/** A comment pinned to its frame, worded the way FELSEFE ilke 10 asks: time, element, measure. */
const AT_S = 12.4;
const NOTE = "Card lands with the title. Delay it 120 ms.";
const PIN_X = (AT_S - FROM_S) * PX_PER_S;

const REST = { x: 222, y: 150 };

function timecode(seconds: number): string {
  const whole = Math.floor(seconds);
  const tenths = Math.round((seconds - whole) * 10);
  const s = `0:${String(whole).padStart(2, "0")}`;
  return tenths === 0 ? s : `${s}.${tenths}`;
}

/** A reviewer clicks a frame on the ruler and leaves a note that stays on that frame. */
export function ReviewScene({ turn, onDone, still, className }: SceneProps) {
  const [scope, animate] = useAnimate<HTMLDivElement>();
  // The note is there from the start; each turn re-pins it, so the card never rests empty.
  const [pinned, setPinned] = useState(true);
  const cursor = useCursor(REST);

  useTurn(turn, onDone, async () => {
    if (pinned) {
      setPinned(false);
      await sleep(uiSprings.exit.response * 1000);
    }
    const spot = centerOf(scope, "[data-spot]");
    await Promise.all([animate(cursor.x, spot.x, t.move), animate(cursor.y, spot.y, t.move)]);
    await animate(cursor.scale, 0.9, t.exit);
    setPinned(true);
    animate(cursor.scale, 1, t.quick);
    await Promise.all([animate(cursor.x, REST.x, t.move), animate(cursor.y, REST.y, t.move)]);
    await sleep(readMs(NOTE));
  });

  return (
    <div ref={scope} className={`${styles.scene} ${className ?? ""}`} aria-hidden="true">
      <div className={`${styles.card} ${own.card}`}>
        <div className={styles.head}>
          <span className={styles.title}>Review</span>
          <span className={styles.value}>
            {timecode(FROM_S)}–{timecode(FROM_S + SECONDS)}
          </span>
        </div>
        <div className={own.ruler} style={{ width: SECONDS * PX_PER_S }}>
          {TICKS.map((s) => (
            <span
              key={s}
              className={Number.isInteger(s) ? own.tickMajor : own.tick}
              style={{ left: s * PX_PER_S }}
            />
          ))}
          {[0, SECONDS / 2, SECONDS].map((s) => (
            <span
              key={s}
              className={own.label}
              style={{ left: s * PX_PER_S, translate: `${(-100 * s) / SECONDS}% 0` }}
            >
              {timecode(FROM_S + s)}
            </span>
          ))}
          <span className={own.spot} style={{ left: PIN_X }} data-spot />
          <motion.span
            className={own.pin}
            style={{ left: PIN_X }}
            initial={false}
            animate={pinned ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0 }}
            transition={pinned ? t.move : t.exit}
          />
        </div>
        <div className={own.film} style={{ width: SECONDS * PX_PER_S }} />
        <motion.div
          className={own.note}
          initial={false}
          animate={pinned ? { opacity: 1, scale: 1 } : { opacity: 0, scale: still ? 1 : scaleFrom }}
          transition={pinned ? { ...t.quick, delay: 0.1 } : t.exit}
        >
          <span className={own.who}>
            <span className={styles.dot} style={{ background: "var(--color-person-3)" }} />
            reviewer · {timecode(AT_S)}
          </span>
          {NOTE}
        </motion.div>
      </div>
      {!still && <Cursor values={cursor} person={3} name="reviewer" />}
    </div>
  );
}
