"use client";

import { useInView, useReducedMotion } from "motion/react";
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { site } from "../content/site.ts";
import { Button } from "./Button.tsx";
import styles from "./Hero.module.css";
import { HeroHeadline } from "./HeroHeadline.tsx";
import { BeatScene } from "./scene/BeatScene.tsx";
import { BrandScene } from "./scene/BrandScene.tsx";
import { CurveScene } from "./scene/CurveScene.tsx";
import { Sparkle } from "./scene/Marks.tsx";
import { ReviewScene } from "./scene/ReviewScene.tsx";

const SCENES = [
  { Scene: CurveScene, place: styles.topLeft },
  { Scene: BeatScene, place: styles.topRight },
  { Scene: BrandScene, place: styles.bottomLeft },
  { Scene: ReviewScene, place: styles.bottomRight },
] as const;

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

  const onSettled = useCallback(() => setDue(0), []);

  useEffect(() => {
    if (due === null || !inView || !wide || !visible || reduce) return;
    setTurns((all) => all.map((n, i) => (i === due ? n + 1 : n)));
    setDue(null);
  }, [due, inView, wide, visible, reduce]);

  return (
    <section ref={ref} className={styles.hero}>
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
        <p className={styles.eyebrow}>
          <Sparkle className={styles.eyebrowMark} />
          The AI-native motion studio
        </p>
        <HeroHeadline onSettled={onSettled} />
        <p className={styles.lead}>
          Describe the film. {site.name} builds it in a real motion engine, measures every frame,
          and changes only what you touch.
        </p>
        <div className={styles.actions}>
          <Button href={site.links.download} kind="primary" size="m">
            Download for Mac
          </Button>
          <Button href={site.links.web} kind="secondary" size="m">
            Open in browser
          </Button>
        </div>
      </div>
    </section>
  );
}
