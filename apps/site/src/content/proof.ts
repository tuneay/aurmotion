/**
 * The numbers the proof section shows are computed here, never typed in (GRS-16): a ten-second
 * film, a logo that lands at 0:05, and one requested change to its spring.
 */
import { type Spring, springAt, springs } from "../motion/tokens.ts";

export const FILM = { seconds: 10, fps: 24 } as const;
export const FRAMES = FILM.seconds * FILM.fps;

/** The logo drops 64 px into place starting on frame 120 (0:05). */
export const LANDING = { frame: 120, travel: 64 } as const;

/** "Make the logo land softer": `spring.bouncy` (b 0.3, HRK-07) becomes `spring.snappy`. */
export const CHANGE = {
  request: "Make the logo land softer.",
  before: { name: "spring.bouncy", spring: springs.bouncy },
  after: { name: "spring.snappy", spring: springs.snappy },
} as const;

/** In this model a frame changes when the logo's position differs by 1/64 px or more. */
export const PRECISION_PX = 1 / 64;

function position(spring: Spring, frame: number): number {
  if (frame < LANDING.frame) return LANDING.travel;
  const seconds = (frame - LANDING.frame) / FILM.fps;
  return LANDING.travel * (1 - springAt(spring, seconds));
}

export const changedFrames: readonly number[] = Array.from({ length: FRAMES }, (_, i) => i).filter(
  (frame) =>
    Math.round(position(CHANGE.before.spring, frame) / PRECISION_PX) !==
    Math.round(position(CHANGE.after.spring, frame) / PRECISION_PX),
);

export const identicalFrames = FRAMES - changedFrames.length;

const changedSet = new Set(changedFrames);

/** What the scrubber says about one frame: its time, and whether the change touched it. */
export function describeFrame(frame: number): { frame: number; time: string; changed: boolean } {
  const seconds = frame / FILM.fps;
  return {
    frame,
    time: `0:${seconds.toFixed(2).padStart(5, "0")}`,
    changed: changedSet.has(frame),
  };
}
