"use client";

import { scaleFrom, motion as ui } from "@atelier/tokens";
import {
  animate,
  motion,
  useAnimationFrame,
  useInView,
  useMotionValue,
  useReducedMotion,
  useTransform,
} from "motion/react";
import { useEffect, useRef, useState } from "react";
import { REEL_SECONDS, reel } from "../content/films.ts";
import { readMs, springs, t } from "../motion/tokens.ts";
import { Film } from "./Film.tsx";
import { Mark } from "./Logo.tsx";
import { Sparkle } from "./Marks.tsx";
import styles from "./Stage.module.css";

/** The brief the reader watches being given (urun-akisi.md §4, flow B). */
const BRIEF = "A calm launch film for our app";
const PLACEHOLDER = "Describe the film";

/**
 * Three routes the director answers with, each landing the same mark with its own film spring
 * (urun-akisi.md §4: distinct routes you can watch moving). The brief asks for calm, so the
 * director picks the calm one.
 */
const ROUTES = [
  { name: "Route A", feel: "Calm", spring: "calm", from: { x: -18, y: 0 } },
  { name: "Route B", feel: "Smooth", spring: "smooth", from: { x: 0, y: 14 } },
  { name: "Route C", feel: "Crisp", spring: "snappy", from: { x: 18, y: -10 } },
] as const;
const PICK = 0;

const PHASES = ["wait", "brief", "think", "routes", "pick", "film"] as const;
type Phase = (typeof PHASES)[number];

/** The field opens in one quick spring; the brief types at reading speed (TYP-01). */
const OPEN_MS = ui.quick.response * 1000;
const TYPE_MS = readMs(BRIEF);
/** Routes come in one after another across one quick response, in order of position (HRK-03). */
const STAGGER_S = ui.quick.response / ROUTES.length;

/** When each phase starts, in ms from the moment the stage starts. */
const SCHEDULE: Record<Exclude<Phase, "wait">, number> = (() => {
  const think = OPEN_MS + TYPE_MS + OPEN_MS;
  const routes = think + ui.think.ms;
  // Long enough to read the three routes and watch each land.
  const pick = routes + readMs(ROUTES.map((r) => `${r.name} ${r.feel}`).join(" "));
  return { brief: 0, think, routes, pick, film: pick + springs.smooth.response * 1000 };
})();

interface StageProps {
  /** The headline has finished its edit; the stage may begin once it is on screen. */
  ready: boolean;
}

/**
 * The director at work, from a sentence to a film: the brief types itself into the field, the
 * thinking line runs along the canvas, three routes arrive moving, the director picks the one the
 * brief asked for, and that route opens into the film while the timeline under it builds itself
 * and follows the picture. Under reduced motion the stage shows the film and its timeline as
 * they end up.
 */
export function Stage({ ready }: StageProps) {
  const ref = useRef<HTMLDivElement>(null);
  const peeking = useInView(ref, { amount: 0.15 });
  const seen = useInView(ref, { amount: 0.6 });
  const reduce = useReducedMotion() ?? false;
  const [phase, setPhase] = useState<Phase>("wait");
  const [video, setVideo] = useState<HTMLVideoElement | null>(null);
  const typed = useMotionValue(0);
  const brief = useTransform(typed, (n) => BRIEF.slice(0, Math.round(n)));
  const started = phase !== "wait";
  const begin = (peeking && ready) || seen;
  // The sequence runs once; scrolling away does not stop it, only leaving the page does.
  const timers = useRef<number[]>([]);
  const typing = useRef<{ stop: () => void } | null>(null);
  useEffect(
    () => () => {
      timers.current.forEach(window.clearTimeout);
      timers.current = [];
      typing.current?.stop();
    },
    [],
  );

  useEffect(() => {
    if (reduce) {
      setPhase("film");
      typed.set(BRIEF.length);
      return;
    }
    if (!begin || timers.current.length > 0) return;
    timers.current = Object.entries(SCHEDULE).map(([p, at]) =>
      window.setTimeout(() => setPhase(p as Phase), at),
    );
    typing.current = animate(typed, BRIEF.length, {
      ...t.linear(TYPE_MS),
      delay: OPEN_MS / 1000,
    });
  }, [begin, reduce, typed]);

  const at = (p: Phase) => PHASES.indexOf(phase) >= PHASES.indexOf(p);
  const sent = at("think");
  // Once sent, the brief is whole, however late the frames came.
  useEffect(() => {
    if (sent) typed.set(BRIEF.length);
  }, [sent, typed]);

  return (
    <div ref={ref} className={styles.stage}>
      <div className={styles.canvas}>
        {/* The director's thinking line along the canvas's top edge (tasarim-sistemi.md §3.3). */}
        <motion.span
          className={styles.thinking}
          aria-hidden="true"
          initial={false}
          animate={
            phase === "think" ? { scaleX: 1, opacity: 1 } : { scaleX: sent ? 1 : 0, opacity: 0 }
          }
          transition={phase === "think" ? t.think : t.smooth}
        />

        {/* The brief: centred while it is written, then kept in the corner while the routes come. */}
        <motion.div
          layout
          className={`${styles.brief} ${sent ? styles.corner : styles.center}`}
          aria-hidden="true"
          initial={false}
          animate={{ opacity: at("film") ? 0 : 1 }}
          transition={{ layout: t.move, opacity: at("film") ? t.exit : t.quick }}
        >
          <Sparkle className={styles.mark} />
          <span className={styles.field}>
            <span className={styles.ghost}>{BRIEF}</span>
            <span className={styles.typed}>
              {started ? (
                <motion.span>{brief}</motion.span>
              ) : (
                <span className={styles.placeholder}>{PLACEHOLDER}</span>
              )}
              <motion.span
                className={styles.caret}
                initial={false}
                animate={{ opacity: sent ? 0 : 1 }}
                transition={sent ? t.exit : t.quick}
              />
            </span>
          </span>
        </motion.div>

        {/* The routes, each moving as it would in the film. */}
        {at("routes") && (
          <motion.div
            className={styles.routes}
            initial={false}
            animate={{ opacity: at("film") ? 0 : 1 }}
            transition={at("film") ? t.exit : t.quick}
          >
            {ROUTES.map((route, i) => {
              const picked = i === PICK;
              const dim = at("pick") && !picked;
              return (
                <motion.div
                  key={route.name}
                  className={styles.route}
                  initial={reduce ? false : { opacity: 0, scale: scaleFrom }}
                  animate={{ opacity: dim ? 0.4 : 1, scale: 1 }}
                  transition={{ ...t.quick, delay: at("pick") ? 0 : i * STAGGER_S }}
                >
                  {!(picked && at("film")) && (
                    <motion.div
                      {...(picked ? { layoutId: "stage-pick" } : {})}
                      className={styles.card}
                      transition={t.move}
                    >
                      <motion.span
                        className={styles.cardMark}
                        initial={reduce ? false : { ...route.from, opacity: 0 }}
                        animate={{ x: 0, y: 0, opacity: 1 }}
                        transition={{
                          x: { ...t[route.spring], delay: i * STAGGER_S },
                          y: { ...t[route.spring], delay: i * STAGGER_S },
                          opacity: { ...t.fade, delay: i * STAGGER_S },
                        }}
                      >
                        <Mark px={24} />
                      </motion.span>
                      {/* The director's choice is drawn in its colour (ADR 0025). */}
                      {picked && (
                        <motion.span
                          className={styles.ring}
                          initial={false}
                          animate={{ opacity: at("pick") ? 1 : 0 }}
                          transition={t.quick}
                        />
                      )}
                    </motion.div>
                  )}
                  <span className={styles.caption}>
                    {route.name}
                    <span className={styles.feel}>{route.feel}</span>
                  </span>
                </motion.div>
              );
            })}
          </motion.div>
        )}

        {/* The picked route opens into the film (motion.move). */}
        {at("film") && (
          <motion.div layoutId="stage-pick" className={styles.fill} transition={t.move}>
            <Film film={reel} sound onVideo={setVideo} />
          </motion.div>
        )}
      </div>
      <Timeline built={at("pick")} playing={at("film")} video={video} />
    </div>
  );
}

/** The film's tracks, by the timeline's role colours (tasarim-sistemi.md §5). */
const TRACKS = [
  {
    label: "Title",
    role: "text",
    clips: [
      [0.02, 0.2],
      [0.42, 0.58],
      [0.84, 0.98],
    ],
  },
  { label: "Product", role: "media", clips: [[0.12, 0.74]] },
  { label: "Logo", role: "shape", clips: [[0.76, 1]] },
  { label: "Sound", role: "audio", clips: [[0, 1]] },
] as const;

/** 120 bpm across the reel: a beat every half second, four bars of waveform to a beat. */
const BEATS = REEL_SECONDS * 2;
const WAVE = Array.from({ length: BEATS * 4 }, (_, i) => {
  const phase = (i % 4) / 4;
  return 0.22 + 0.78 * Math.exp(-phase * 4) * (0.55 + 0.45 * Math.abs(Math.sin(i * 7.31)));
});
/** Rounded to hundredths, so the server's and the browser's float paths print the same path. */
const WAVE_PATH = WAVE.map((h, i) => {
  const x = i + 0.5;
  return `M${x} ${((1 - h) * 10).toFixed(2)}V${(10 + h * 10).toFixed(2)}`;
}).join("");

/** Seconds that get a timecode on the ruler. */
const MARKS = [0, 6, 12, 18, 24].filter((s) => s <= REEL_SECONDS);

interface TimelineProps {
  /** The director has picked a route; the tracks fill in, left to right. */
  built: boolean;
  /** The film plays; the playhead follows its picture. */
  playing: boolean;
  video: HTMLVideoElement | null;
}

/**
 * The timeline under the film builds itself as the director produces it: clips grow from their
 * starts in order of position (HRK-03), the sound draws in, and once the film plays the playhead
 * follows the picture's own clock, linear because it is real time.
 */
function Timeline({ built, playing, video }: TimelineProps) {
  const reduce = useReducedMotion() ?? false;
  const progress = useMotionValue(0);
  const left = useTransform(progress, (p) => `${p * 100}%`);
  useAnimationFrame(() => {
    if (video?.duration) progress.set(video.currentTime / video.duration);
  });
  const grow = (start: number) =>
    reduce ? { duration: 0 } : { ...t.smooth, delay: start * springs.smooth.response };

  return (
    <div className={styles.timeline} aria-hidden="true">
      <div className={styles.labels}>
        <span />
        {TRACKS.map((track) => (
          <span key={track.label}>{track.label}</span>
        ))}
      </div>
      <div className={styles.lanes}>
        <div className={styles.ruler}>
          {Array.from({ length: REEL_SECONDS + 1 }, (_, s) => (
            <span
              // biome-ignore lint/suspicious/noArrayIndexKey: one tick per second, in order
              key={s}
              className={MARKS.includes(s) ? styles.major : styles.tick}
              style={{ left: `${(s / REEL_SECONDS) * 100}%` }}
            />
          ))}
          {MARKS.map((s) => (
            <span
              key={s}
              className={styles.timecode}
              style={{
                left: `${(s / REEL_SECONDS) * 100}%`,
                translate: `${-(s / REEL_SECONDS) * 100}% 0`,
              }}
            >
              0:{String(s).padStart(2, "0")}
            </span>
          ))}
        </div>
        {TRACKS.map((track) => (
          <div key={track.label} className={styles.lane}>
            {track.clips.map(([from, to]) => (
              <motion.span
                key={from}
                className={`${styles.clip} ${styles[track.role]}`}
                style={{ left: `${from * 100}%`, width: `${(to - from) * 100}%` }}
                initial={false}
                animate={{ scaleX: built ? 1 : 0, opacity: built ? 1 : 0 }}
                transition={built ? grow(from) : t.exit}
              >
                {track.role === "audio" && (
                  <svg
                    viewBox={`0 0 ${WAVE.length} 20`}
                    preserveAspectRatio="none"
                    className={styles.wave}
                    aria-hidden="true"
                  >
                    <path d={WAVE_PATH} />
                  </svg>
                )}
                {track.role !== "audio" && track.role !== "media" && (
                  <>
                    <span className={styles.key} style={{ left: 0 }} />
                    <span className={styles.key} style={{ left: "100%" }} />
                  </>
                )}
              </motion.span>
            ))}
          </div>
        ))}
        <motion.span
          className={styles.playhead}
          style={{ left }}
          initial={false}
          animate={{ opacity: playing ? 1 : 0 }}
          transition={playing ? t.quick : t.exit}
        />
      </div>
    </div>
  );
}
