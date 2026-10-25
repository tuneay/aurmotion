"use client";

import { useEffect, useState } from "react";
import { plans } from "../content/pricing.ts";
import { site } from "../content/site.ts";
import { readMs } from "../motion/tokens.ts";
import { Brief } from "./Brief.tsx";
import styles from "./Hero.module.css";
import { Sky } from "./Sky.tsx";
import { Stage } from "./Stage.tsx";

const HEADLINE = ["Describe the film.", "Watch it get made."] as const;

/** The free plan's grant, named as a number: a count is worth more to a reader than "some". */
const FREE_CREDITS = plans.find((p) => p.id === "free")?.credits.amount ?? 0;

/** The stage waits until the headline has been read (TYP-01) before the director starts. */
const READ_MS = readMs(HEADLINE.join(" "));

/**
 * The promise in two lines, with both halves on the first screen: the reader describes the film in
 * the brief box, and the stage below, lit by the same sky, shows it being made. One action (start
 * free, carrying the brief); the Mac app is a quiet link; the line under them answers the first
 * worry about credits with a number.
 */
export function Hero() {
  const [listening, setListening] = useState(false);
  const [ready, setReady] = useState(false);
  useEffect(() => {
    const timer = window.setTimeout(() => setReady(true), READ_MS);
    return () => window.clearTimeout(timer);
  }, []);

  return (
    <section className={styles.hero}>
      <Sky bright={listening} />
      <div className={styles.copy}>
        <h1 className={styles.headline}>
          <span className={styles.line}>{HEADLINE[0]}</span>
          <span className={`${styles.line} ${styles.second}`}>{HEADLINE[1]}</span>
        </h1>
        <p className={styles.lead}>
          {site.name} builds your brand's films in a real motion engine, and changes only what you
          touch.
        </p>
        <Brief onListen={setListening} />
        <p className={styles.assure}>
          {FREE_CREDITS} free credits to start
          <span aria-hidden="true">·</span>
          <a href={site.links.download} className={styles.download}>
            Download for Mac
          </a>
        </p>
      </div>
      <div className={styles.stage}>
        <Stage ready={ready} />
      </div>
    </section>
  );
}
