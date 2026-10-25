"use client";

import { AnimatePresence, motion, useInView, useReducedMotion } from "motion/react";
import { type CSSProperties, useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { Film as FilmSlot } from "../content/films.ts";
import { t } from "../motion/tokens.ts";
import { ActionIcon } from "./ActionIcon.tsx";
import styles from "./Film.module.css";

interface FilmProps {
  film: FilmSlot;
  /** Offers sound on request; every other film plays muted. */
  sound?: boolean;
  /** Shows the format under the frame. */
  caption?: boolean;
  /** From 735 px, fills its grid row's height instead of keeping the film's aspect. */
  fillRow?: boolean;
  /** The whole frame links here; a pill on it names where. */
  action?: { label: string; href: string };
  /** Hands the video element to a parent that follows its time (the stage's timeline). */
  onVideo?: (video: HTMLVideoElement | null) => void;
  className?: string | undefined;
}

const HOVER = "(hover: hover)";

/** Whether the reader points with something that can hover; until the page runs, assume so. */
function useCanHover(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const query = window.matchMedia(HOVER);
      query.addEventListener("change", onChange);
      return () => query.removeEventListener("change", onChange);
    },
    () => window.matchMedia(HOVER).matches,
    () => true,
  );
}

/**
 * A film in a frame. It plays muted and looped only while it is on screen, and stops when it
 * leaves, so the page never runs more than what is in view. The poster holds the frame until the
 * first picture arrives. Under reduced motion nothing plays until the reader asks.
 */
export function Film({
  film,
  sound = false,
  caption = false,
  fillRow = false,
  action,
  onVideo,
  className,
}: FilmProps) {
  const frame = useRef<HTMLDivElement>(null);
  const video = useRef<HTMLVideoElement>(null);
  const inView = useInView(frame, { amount: 0.3 });
  const reduce = useReducedMotion() ?? false;
  const [muted, setMuted] = useState(true);
  // Under reduced motion the reader starts the film; elsewhere being on screen starts it.
  const [asked, setAsked] = useState(false);
  const playing = inView && (!reduce || asked);
  const canHover = useCanHover();
  // The pill waits for the pointer where there is one; on touch it is always there.
  const shown = { opacity: 1, y: 0, transition: t.quick };
  const hidden = canHover ? { opacity: 0, y: reduce ? 0 : 4, transition: t.exit } : shown;

  useEffect(() => {
    const v = video.current;
    if (!v) return;
    if (playing) v.play().catch(() => undefined);
    else v.pause();
  }, [playing]);

  useEffect(() => {
    onVideo?.(video.current);
    return () => onVideo?.(null);
  }, [onVideo]);

  return (
    <figure className={`${styles.film} ${fillRow ? styles.fillRow : ""} ${className ?? ""}`}>
      <div
        ref={frame}
        className={styles.frame}
        style={{ "--aspect": film.aspect } as CSSProperties}
      >
        <video
          ref={video}
          className={styles.video}
          src={film.src}
          poster={film.poster}
          muted={muted}
          loop
          playsInline
          preload="metadata"
          aria-label={`${film.format}, a sample film`}
        />
        {action && (
          <motion.a
            href={action.href}
            className={styles.link}
            aria-label={`${action.label}: ${film.format}`}
            initial="rest"
            animate="rest"
            whileHover="hover"
            whileFocus="hover"
          >
            <motion.span className={styles.pill} variants={{ rest: hidden, hover: shown }}>
              {action.label}
              <ActionIcon name="arrow" />
            </motion.span>
          </motion.a>
        )}
        {reduce && !asked && (
          <button type="button" className={styles.control} onClick={() => setAsked(true)}>
            Play
          </button>
        )}
        {sound && (!reduce || asked) && (
          <button
            type="button"
            className={styles.control}
            aria-pressed={!muted}
            onClick={() => setMuted((m) => !m)}
          >
            <SpeakerIcon on={!muted} />
            {muted ? "Unmute" : "Mute"}
          </button>
        )}
      </div>
      {caption && <figcaption className={styles.caption}>{film.format}</figcaption>}
    </figure>
  );
}

/** A speaker whose waves appear when the sound is on. */
function SpeakerIcon({ on }: { on: boolean }) {
  return (
    <svg viewBox="0 0 16 16" className={styles.icon} aria-hidden="true">
      <path d="M2.75 6.25H5L8.25 3.5V12.5L5 9.75H2.75Z" />
      <AnimatePresence initial={false}>
        {on && (
          <motion.path
            d="M10.75 5.75C11.4 6.4 11.75 7.2 11.75 8C11.75 8.8 11.4 9.6 10.75 10.25M12.6 3.9C13.7 5 14.25 6.5 14.25 8C14.25 9.5 13.7 11 12.6 12.1"
            initial={{ pathLength: 0, opacity: 0 }}
            animate={{ pathLength: 1, opacity: 1 }}
            exit={{ pathLength: 0, opacity: 0, transition: t.exit }}
            transition={t.quick}
          />
        )}
      </AnimatePresence>
    </svg>
  );
}
