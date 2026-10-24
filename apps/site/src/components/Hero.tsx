"use client";

import { motion, useInView, useReducedMotion } from "motion/react";
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { site } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import { Button } from "./Button.tsx";
import { Eyebrow } from "./Eyebrow.tsx";
import styles from "./Hero.module.css";
import { HeroHeadline, type Phase } from "./HeroHeadline.tsx";
import { BeatScene } from "./scene/BeatScene.tsx";
import { BrandScene } from "./scene/BrandScene.tsx";
import { CurveScene } from "./scene/CurveScene.tsx";
import { ReviewScene } from "./scene/ReviewScene.tsx";

const SCENES = [
  { Scene: CurveScene, place: styles.topLeft },
  { Scene: BeatScene, place: styles.topRight },
  { Scene: BrandScene, place: styles.bottomLeft },
  { Scene: ReviewScene, place: styles.bottomRight },
] as const;

/** How bright the sky stays once the director has finished, as a share of its working glow. */
const AFTERGLOW = 0.45;

/** The scenes only fit beside the headline from this width; Hero.module.css hides them below. */
const WIDE = "(min-width: 1180px)";

function useWide(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const query = window.matchMedia(WIDE);
      query.addEventListener("change", onChange);
      return () => query.removeEventListener("change", onChange);
    },
    () => window.matchMedia(WIDE).matches,
    () => false,
  );
}

/** A background tab freezes the compositor's animations; the scenes wait for it to come back. */
function useVisible(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      document.addEventListener("visibilitychange", onChange);
      return () => document.removeEventListener("visibilitychange", onChange);
    },
    () => document.visibilityState === "visible",
    () => true,
  );
}

export function Hero() {
  const ref = useRef<HTMLElement>(null);
  const inView = useInView(ref, { amount: 0.4 });
  const reduce = useReducedMotion() ?? false;
  const wide = useWide();
  const visible = useVisible();
  const [turns, setTurns] = useState<readonly number[]>(() => SCENES.map(() => 0));
  /** The scene whose turn is due; it starts once the hero is on screen. */
  const [due, setDue] = useState<number | null>(null);

  const [phase, setPhase] = useState<Phase>("read");
  const onPhase = useCallback((p: Phase) => {
    setPhase(p);
    if (p === "proof") setDue(0);
  }, []);
  // The sky brightens while the director works and settles to an afterglow (ADR 0023's light).
  const working = phase === "think" || phase === "morph";

  useEffect(() => {
    if (due === null || !inView || !wide || !visible || reduce) return;
    setTurns((all) => all.map((n, i) => (i === due ? n + 1 : n)));
    setDue(null);
  }, [due, inView, wide, visible, reduce]);

  return (
    <section ref={ref} className={styles.hero}>
      <motion.div
        className={styles.sky}
        aria-hidden="true"
        initial={false}
        animate={{ opacity: working ? 1 : AFTERGLOW, scaleY: working ? 1 : 0.92 }}
        transition={working ? t.think : t.calm}
      >
        <div className={styles.light} />
        <div className={styles.grain} />
      </motion.div>
      <div className={styles.scenes}>
        {SCENES.map(({ Scene, place }, i) => (
          <Scene
            key={place}
            className={place}
            turn={turns[i] ?? 0}
            still={reduce}
            onDone={() => setDue((i + 1) % SCENES.length)}
          />
        ))}
      </div>
      <div className={styles.copy}>
        <Eyebrow phase={phase} />
        <HeroHeadline onPhase={onPhase} />
        <p className={styles.lead}>
          Describe the film. {site.name} builds it in a real motion engine, measures every frame,
          and changes only what you touch.
        </p>
        <div className={styles.actions}>
          <Button href={site.links.download} kind="primary" size="m" icon="mac">
            Download for Mac
          </Button>
          <Button href={site.links.web} kind="secondary" size="m" icon="browser">
            Open in browser
          </Button>
        </div>
      </div>
    </section>
  );
}
