// Motion in the panels comes only from motion tokens (docs/tasarim-sistemi.md §3). CSS carries
// the entries and exits; this file holds the one motion CSS cannot: following the pointer with
// `motion.drag` while a value is scrubbed.
import { motion } from "@atelier/tokens";
import { type SpringParams, springState } from "@atelier/tokens/spring";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";

const QUERY = "(prefers-reduced-motion: reduce)";

function subscribe(onChange: () => void): () => void {
  const media = window.matchMedia(QUERY);
  media.addEventListener("change", onChange);
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-motion"],
  });
  return () => {
    media.removeEventListener("change", onChange);
    observer.disconnect();
  };
}

/**
 * Whether motion is reduced: the system setting, unless the root says otherwise with
 * `data-motion="full"` or `data-motion="reduced"` (the gallery's switch; ui.css reads the same).
 */
export function isReducedMotion(): boolean {
  const forced = document.documentElement.dataset.motion;
  if (forced === "reduced") return true;
  if (forced === "full") return false;
  return window.matchMedia(QUERY).matches;
}

/** {@link isReducedMotion} as React state. */
export function useReducedMotion(): boolean {
  return useSyncExternalStore(subscribe, isReducedMotion, () => false);
}

const DRAG: SpringParams = motion.drag;
/** Below this distance and speed (in value units) the follower snaps to its target. */
const REST = 1e-3;

/**
 * A value that follows a moving target on the `motion.drag` spring, retargeted from its current
 * position and velocity on every move. Under reduced motion it jumps to the target.
 * `onFrame` receives every intermediate value; the last call is always the target itself.
 */
export function useSpringFollower(onFrame: (value: number) => void) {
  const reduced = useReducedMotion();
  const frame = useRef(onFrame);
  frame.current = onFrame;
  const state = useRef({ x: 0, v: 0, target: 0, start: 0, raf: 0 });

  useEffect(() => () => cancelAnimationFrame(state.current.raf), []);

  const [api] = useState(() => ({
    /** Starts at `value`, at rest. */
    reset(value: number) {
      const s = state.current;
      cancelAnimationFrame(s.raf);
      Object.assign(s, { x: value, v: 0, target: value, start: 0, raf: 0 });
    },
    /** Moves the target; the value springs toward it. */
    to(target: number, immediate: boolean) {
      const s = state.current;
      if (immediate) {
        cancelAnimationFrame(s.raf);
        Object.assign(s, { x: target, v: 0, target, raf: 0 });
        frame.current(target);
        return;
      }
      // Re-base the spring at the current position and velocity, then aim at the new target.
      const now = performance.now();
      if (s.raf !== 0) {
        const t = (now - s.start) / 1000;
        const { x, v } = springState(DRAG, s.x - s.target, s.v, t);
        s.x = x + s.target;
        s.v = v;
      }
      s.target = target;
      s.start = now;
      const tick = (time: number) => {
        const t = (time - s.start) / 1000;
        const { x, v } = springState(DRAG, s.x - s.target, s.v, t);
        if (Math.abs(x) < REST && Math.abs(v) < REST) {
          Object.assign(s, { x: s.target, v: 0, raf: 0 });
          frame.current(s.target);
          return;
        }
        frame.current(s.target + x);
        s.raf = requestAnimationFrame(tick);
      };
      if (s.raf === 0) s.raf = requestAnimationFrame(tick);
    },
  }));

  return { ...api, reduced };
}
