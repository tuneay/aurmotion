"use client";

import { type MotionValue, motion, useMotionValue } from "motion/react";
import { type RefObject, useEffect, useRef } from "react";
import { type Person, Pointer } from "./Marks.tsx";
import styles from "./Scene.module.css";

/** Every scene takes turns: one acts at a time while the others rest (FELSEFE ilke 4). */
export interface SceneProps {
  /** 0 before the first turn; each increment plays the scene once. */
  turn: number;
  /** Called when the scene has finished its turn. */
  onDone: () => void;
  /** Draws the scene's end state and never moves (reduced motion). */
  still: boolean;
  className?: string | undefined;
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

/**
 * Plays `play` whenever `turn` advances and reports back once it finishes. Unmounting stops the
 * scene's animations (useAnimate) and keeps `onDone` from firing.
 */
export function useTurn(
  turn: number,
  onDone: () => void,
  play: (alive: () => boolean) => Promise<void>,
): void {
  const playRef = useRef(play);
  const doneRef = useRef(onDone);
  useEffect(() => {
    playRef.current = play;
    doneRef.current = onDone;
  });
  useEffect(() => {
    if (turn === 0) return;
    let alive = true;
    playRef
      .current(() => alive)
      .then(
        () => {
          if (alive) doneRef.current();
        },
        () => {},
      );
    return () => {
      alive = false;
    };
  }, [turn]);
}

export interface Point {
  x: number;
  y: number;
}

/** Centre of the element matching `selector`, in the coordinates of `root`. */
export function centerOf(root: RefObject<HTMLElement | null>, selector: string): Point {
  const host = root.current;
  const el = host?.querySelector(selector);
  if (!host || !el) return { x: 0, y: 0 };
  const a = host.getBoundingClientRect();
  const b = el.getBoundingClientRect();
  return { x: b.left - a.left + b.width / 2, y: b.top - a.top + b.height / 2 };
}

/** A person's pointer with its name; the pointer's tip sits on (x, y) (Scene.module.css). */
export interface CursorValues {
  x: MotionValue<number>;
  y: MotionValue<number>;
  scale: MotionValue<number>;
}

export function useCursor(rest: Point): CursorValues {
  return {
    x: useMotionValue(rest.x),
    y: useMotionValue(rest.y),
    scale: useMotionValue(1),
  };
}

export function Cursor({
  values,
  person,
  name,
}: {
  values: CursorValues;
  person: Person;
  name: string;
}) {
  return (
    <motion.div className={styles.cursor} style={{ x: values.x, y: values.y, scale: values.scale }}>
      <Pointer person={person} className={styles.pointer} />
      <span className={styles.tag}>
        <span className={styles.dot} style={{ background: `var(--color-person-${person})` }} />
        {name}
      </span>
    </motion.div>
  );
}
