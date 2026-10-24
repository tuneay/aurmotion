// The spring that drives the CSS easings (tokens.css) and the drag follower is the solver's
// spring (atelier-solver `curve::spring`); these are the same golden values.
import { motion } from "@atelier/tokens";
import {
  SETTLE_EPSILON,
  springLinear,
  springProgress,
  springSettleMs,
  springState,
} from "@atelier/tokens/spring";
import { describe, expect, it } from "vitest";

describe("spring", () => {
  it("is 98.6 % home at T with no bounce", () => {
    const x = springProgress({ response: 0.5, bounce: 0 }, 0.5);
    expect(x).toBeCloseTo(1 - (1 + 2 * Math.PI) * Math.exp(-2 * Math.PI), 9);
    expect(x).toBeGreaterThan(0.985);
    expect(x).toBeLessThan(0.987);
  });

  it("overshoots 4.6 % with bounce 0.3 and never with none", () => {
    const bouncy = { response: 0.5, bounce: 0.3 };
    const peak = Math.max(
      ...Array.from({ length: 2000 }, (_, ms) => springProgress(bouncy, ms / 1000)),
    );
    expect(peak - 1).toBeCloseTo(Math.exp((-Math.PI * 0.7) / Math.sqrt(1 - 0.49)), 3);
    const flat = { response: 0.25, bounce: 0 };
    for (let ms = 0; ms <= 1000; ms += 1)
      expect(springProgress(flat, ms / 1000)).toBeLessThanOrEqual(1);
  });

  it("reports a velocity that is the derivative of its position", () => {
    for (const s of [motion.drag, motion.move, motion.quick]) {
      for (const t of [0.01, 0.05, 0.1, 0.2]) {
        const h = 1e-6;
        const numeric = (springState(s, 3, -2, t + h).x - springState(s, 3, -2, t - h).x) / (2 * h);
        expect(springState(s, 3, -2, t).v).toBeCloseTo(numeric, 4);
      }
    }
  });

  it("settles within 0.1 % at its settle time and stays there", () => {
    for (const s of [motion.quick, motion.exit, motion.move, motion.drag]) {
      const ms = springSettleMs(s);
      expect(Math.abs(1 - springProgress(s, (ms - 1) / 1000))).toBeGreaterThanOrEqual(
        SETTLE_EPSILON,
      );
      for (let t = ms; t < ms + 2000; t += 1) {
        expect(Math.abs(1 - springProgress(s, t / 1000))).toBeLessThan(SETTLE_EPSILON);
      }
    }
  });

  it("writes a linear() easing that starts at 0, ends at 1 and samples the curve", () => {
    const easing = springLinear(motion.move);
    const stops = easing.slice("linear(".length, -1).split(", ").map(Number);
    expect(stops[0]).toBe(0);
    expect(stops.at(-1)).toBe(1);
    const total = springSettleMs(motion.move);
    const n = stops.length - 1;
    stops.slice(0, -1).forEach((v, i) => {
      expect(v).toBeCloseTo(springProgress(motion.move, (total * i) / n / 1000), 4);
    });
    // motion.move bounces (b = 0.15): the easing must carry the overshoot, not clip it.
    expect(Math.max(...stops)).toBeGreaterThan(1);
  });
});
