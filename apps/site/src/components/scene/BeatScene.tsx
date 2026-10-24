"use client";

import { motion, useAnimate, useMotionValue } from "motion/react";
import { t } from "../../motion/tokens.ts";
import own from "./BeatScene.module.css";
import styles from "./Scene.module.css";
import { Cursor, centerOf, type SceneProps, useCursor, useTurn } from "./scene.tsx";

/** Two seconds of film at 120 bpm: four beats, 104 px per second. */
const BPM = 120;
const SECONDS = 2;
const PX_PER_S = 104;
const WIDTH = SECONDS * PX_PER_S;
const BEAT = (PX_PER_S * 60) / BPM;
const BEATS = Array.from({ length: (SECONDS * BPM) / 60 + 1 }, (_, i) => i * BEAT);

/** The card clip starts between beats; snapping moves it forward to the next beat (A1.3). */
const CLIP = { from: 86, dragTo: 94, width: 72 } as const;
const snapForward = (x: number) => Math.ceil(x / BEAT) * BEAT;

/** Waveform: one bar every 4 px; transients on the beats, decaying until the next one. */
const BARS = Array.from({ length: WIDTH / 4 }, (_, i) => {
  const seconds = (i * 4) / PX_PER_S;
  const phase = (seconds % (60 / BPM)) / (60 / BPM);
  const grain = Math.abs(Math.sin(i * 12.9898) * 43758.5453) % 1;
  // Rounded so the server-rendered and hydrated styles are the same string.
  return `${(3 + 11 * Math.exp(-phase * 5) * (0.55 + 0.45 * grain)).toFixed(1)}px`;
});

const REST = { x: 214, y: 132 };

/** An editor drops a clip off the beat; it snaps forward to the next one, then plays. */
export function BeatScene({ turn, onDone, still, className }: SceneProps) {
  const [scope, animate] = useAnimate<HTMLDivElement>();
  const clipX = useMotionValue<number>(still ? snapForward(CLIP.dragTo) : CLIP.from);
  const playhead = useMotionValue(0);
  const playheadOpacity = useMotionValue(0);
  const cursor = useCursor(REST);

  useTurn(turn, onDone, async () => {
    if (clipX.get() !== CLIP.from) {
      await animate("[data-clip]", { opacity: 0 }, t.exit);
      clipX.set(CLIP.from);
      await animate("[data-clip]", { opacity: 1 }, t.quick);
    }
    const clip = centerOf(scope, "[data-clip]");
    const grab = { x: clip.x - CLIP.width / 2 + 14, y: clip.y };
    await Promise.all([animate(cursor.x, grab.x, t.move), animate(cursor.y, grab.y, t.move)]);
    await animate(cursor.scale, 0.9, t.exit);
    await Promise.all([
      animate(cursor.x, grab.x + (CLIP.dragTo - CLIP.from), t.hand),
      animate(clipX, CLIP.dragTo, t.drag),
    ]);
    animate(cursor.scale, 1, t.quick);
    await animate(clipX, snapForward(CLIP.dragTo), t.move);
    await Promise.all([animate(cursor.x, REST.x, t.move), animate(cursor.y, REST.y, t.move)]);
    // Playback runs in real time: linear by definition, not an easing choice.
    playhead.set(0);
    await animate(playheadOpacity, 1, t.quick);
    await animate(playhead, WIDTH, t.linear(SECONDS * 1000));
    await animate(playheadOpacity, 0, t.exit);
  });

  return (
    <div ref={scope} className={`${styles.scene} ${className ?? ""}`} aria-hidden="true">
      <div className={`${styles.card} ${own.card}`}>
        <div className={styles.head}>
          <span className={styles.title}>Beat grid</span>
          <span className={styles.value}>{BPM} bpm</span>
        </div>
        <div className={own.tracks} style={{ width: WIDTH }}>
          {BEATS.map((x) => (
            <span key={x} className={own.beat} style={{ left: x }} />
          ))}
          <div className={own.row}>
            <span className={`${own.clip} ${own.text}`} style={{ left: 0, width: BEAT * 2 }}>
              title
            </span>
          </div>
          <div className={own.row}>
            <motion.span
              className={`${own.clip} ${own.shape}`}
              style={{ x: clipX, width: CLIP.width }}
              data-clip
            >
              card
            </motion.span>
          </div>
          <div className={`${own.row} ${own.audio}`}>
            {BARS.map((h, i) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: bars are a fixed, ordered series
              <span key={i} className={own.bar} style={{ height: h }} />
            ))}
          </div>
          <motion.span className={own.playhead} style={{ x: playhead, opacity: playheadOpacity }} />
        </div>
      </div>
      {!still && <Cursor values={cursor} person={2} name="editor" />}
    </div>
  );
}
