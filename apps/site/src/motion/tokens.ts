/**
 * Every transition on the site comes from a token (CLAUDE.md §9, HRK-10): the UI tokens in
 * `@atelier/tokens` (ADR 0025, 0026) and the film tokens in `atelier.motion@1` (ADR 0028).
 * Motion's own default spring and easing are never used.
 */
import { motion as ui } from "@atelier/tokens";
import film from "../../../../crates/atelier-motion/library/atelier.motion@1.json" with {
  type: "json",
};

/** Apple's perceptual spring: response T in seconds, bounce b (docs/mimari.md §3.2). */
export interface Spring {
  readonly response: number;
  readonly bounce: number;
}

/** A Motion spring built from a token. */
export interface SpringTransition {
  type: "spring";
  stiffness: number;
  damping: number;
  mass: number;
}

/** A Motion timed transition built from a Bézier token. */
export interface TimedTransition {
  duration: number;
  ease: [number, number, number, number];
}

export type TokenTransition = SpringTransition | TimedTransition;

/**
 * Apple's model on a unit mass: ω0 = 2π / T and ζ = 1 − b, so stiffness = ω0² and
 * damping = 2ζω0. The logo prototype (docs/prototipler/logo.html) uses the same physics.
 */
export function spring({ response, bounce }: Spring): SpringTransition {
  const w0 = (2 * Math.PI) / response;
  return { type: "spring", stiffness: w0 * w0, damping: 2 * (1 - bounce) * w0, mass: 1 };
}

/** Step response of the spring from 0 to 1 at time t (seconds). */
export function springAt({ response, bounce }: Spring, t: number): number {
  const w0 = (2 * Math.PI) / response;
  const z = 1 - bounce;
  if (z >= 1) return 1 - (1 + w0 * t) * Math.exp(-w0 * t);
  const wd = w0 * Math.sqrt(1 - z * z);
  return 1 - Math.exp(-z * w0 * t) * (Math.cos(wd * t) + ((z * w0) / wd) * Math.sin(wd * t));
}

function bezier(curve: readonly [number, number, number, number], ms: number): TimedTransition {
  return { duration: ms / 1000, ease: [curve[0], curve[1], curve[2], curve[3]] };
}

type FilmName = keyof typeof film.tokens;

function filmSpring(name: FilmName): Spring {
  const token = film.tokens[name];
  if (token.kind !== "spring" || !("duration_ms" in token) || !("bounce_milli" in token)) {
    throw new Error(`${name} is not a spring token`);
  }
  return { response: token.duration_ms / 1000, bounce: token.bounce_milli / 1000 };
}

type FilmBezier = "ease.glide";

/** A film Bézier token at a duration inside its token range. */
function filmEase(name: FilmBezier, ms: number): TimedTransition {
  const token = film.tokens[name];
  if (ms < token.min_ms || ms > token.max_ms) {
    throw new Error(`${name} allows ${token.min_ms}–${token.max_ms} ms, not ${ms}`);
  }
  return bezier(
    [token.x1_milli / 1000, token.y1_milli / 1000, token.x2_milli / 1000, token.y2_milli / 1000],
    ms,
  );
}

const glide = (ms: number) => filmEase("ease.glide", ms);

/** Film springs the site's choreography uses, by their library names. */
export const springs = {
  smooth: filmSpring("spring.smooth"),
  calm: filmSpring("spring.calm"),
  snappy: filmSpring("spring.snappy"),
  /** b 0.3: only for motion that carries momentum (HRK-07); the site shows it as the "before". */
  bouncy: filmSpring("spring.bouncy"),
} as const;

/** UI springs (ADR 0025 §hareket). */
export const uiSprings = {
  quick: ui.quick,
  exit: ui.exit,
  move: ui.move,
  drag: ui.drag,
} as const satisfies Record<string, Spring>;

export const t = {
  /** Opening a popover, a card or a chip. Scale starts at `scaleFrom`. */
  quick: spring(ui.quick),
  /** Closing; never slower than its entry. */
  exit: spring(ui.exit),
  /** Something that moved because it changed. */
  move: spring(ui.move),
  /** Following a hand while it drags. */
  drag: spring(ui.drag),
  /** The director's thinking line. */
  think: bezier(ui.think.curve, ui.think.ms),
  /** Reduced motion: opacity only. */
  fade: bezier(ui.fade.curve, ui.fade.ms),
  /** A hand moving across a card: `ease.glide`, 450 ms like the logo's stem (ADR 0023). */
  hand: glide(450),
  /** The logo's stem dropping in (ADR 0023 §hareket). */
  stem: glide(450),
  /** The logo under reduced motion: a 250 ms fade on `ease.glide`'s curve (ADR 0023, prototype). */
  logoFade: { ...glide(450), duration: 0.25 },
  /** A linear ramp, where the logo prototype fades a part in over a fixed time. */
  linear: (ms: number): TimedTransition => bezier([0, 0, 1, 1], ms),
  /** The default film spring, T 0.5 s, b 0 (HRK-10). */
  smooth: spring(springs.smooth),
  /** `spring.calm`, T 0.55 s, b 0. */
  calm: spring(springs.calm),
  /** `spring.snappy`: the logo's circle and sparkle (ADR 0023). */
  snappy: spring(springs.snappy),
} as const;

/**
 * When an eased move reaches `progress` (0–1) of its way, as a share of its duration: the inverse
 * of a cubic Bézier easing. Lets something wait for a moving line to arrive over it.
 */
export function arrival(transition: TimedTransition, progress: number): number {
  const [x1, y1, x2, y2] = transition.ease;
  const at = (a: number, b: number, u: number) =>
    3 * (1 - u) ** 2 * u * a + 3 * (1 - u) * u ** 2 * b + u ** 3;
  // y(u) rises monotonically for every curve we use, so bisection finds u, and x(u) is the time.
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (at(y1, y2, mid) < progress) lo = mid;
    else hi = mid;
  }
  return at(x1, x2, (lo + hi) / 2);
}

/** How long changed frames glow before turning into proof (`motion.glow`). */
export const glowMs = ui.glow.ms;

/**
 * Shortest time text that is meant to be read stays on screen: max(0.833 s, characters ÷ 17)
 * (TYP-01, FELSEFE).
 */
export function readMs(text: string): number {
  return Math.ceil(Math.max(833, (text.length / 17) * 1000));
}
