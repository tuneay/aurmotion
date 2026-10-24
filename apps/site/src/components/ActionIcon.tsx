"use client";

import { motion } from "motion/react";
import { useSyncExternalStore } from "react";
import { ICON_PATHS } from "../content/icons.ts";
import { t } from "../motion/tokens.ts";
import styles from "./ActionIcon.module.css";

export type IconName = "mac" | "download" | "browser";

/**
 * The Apple logo is drawn by the operating system's own font (U+F8FF), the way SF Pro is
 * (ADR 0024): no Apple artwork enters the repository. Only Apple devices have the glyph, so
 * everywhere else the button shows the download arrow. Before hydration the box stays empty.
 */
const APPLE = "\uF8FF";
const noop = () => () => {};
function useAppleGlyph(): boolean | null {
  return useSyncExternalStore(
    noop,
    () => /Mac|iPhone|iPad|iPod/.test(navigator.userAgent),
    () => null,
  );
}

/** The globe's meridians: the front one opens out to the rim as the next one turns into view. */
const MERIDIAN = { front: 2.5, rim: 5.75 } as const;

/**
 * Each icon previews its action when the pointer or focus reaches the button: the arrow drops into
 * a tray that cups to catch it; the globe turns a quarter toward the web.
 */
export function ActionIcon({ name }: { name: IconName }) {
  if (name === "mac") return <MacIcon />;
  if (name === "download") {
    return (
      <svg viewBox="0 0 16 16" className={styles.icon} aria-hidden="true">
        {ICON_PATHS.download.map((p) => (
          <motion.path
            key={p.rest}
            variants={{ rest: { d: p.rest }, hover: { d: p.hover } }}
            transition={t.move}
          />
        ))}
      </svg>
    );
  }
  return (
    <svg viewBox="0 0 16 16" className={styles.icon} aria-hidden="true">
      <circle cx="8" cy="8" r={MERIDIAN.rim} />
      <path d="M2.25 8H13.75" />
      <motion.ellipse
        cx="8"
        cy="8"
        ry={MERIDIAN.rim}
        variants={{
          rest: { rx: MERIDIAN.front, opacity: 1 },
          hover: { rx: MERIDIAN.rim, opacity: 0 },
        }}
        transition={t.move}
      />
      <motion.ellipse
        cx="8"
        cy="8"
        ry={MERIDIAN.rim}
        variants={{ rest: { rx: 0, opacity: 0 }, hover: { rx: MERIDIAN.front, opacity: 1 } }}
        transition={t.move}
      />
    </svg>
  );
}

/** On hover the Apple logo rolls up out of its box and the download arrow rolls in under it. */
function MacIcon() {
  const apple = useAppleGlyph();
  if (apple === null) return <span className={styles.box} aria-hidden="true" />;
  if (!apple) return <ActionIcon name="download" />;
  return (
    <span className={styles.box} aria-hidden="true">
      <motion.span
        className={styles.apple}
        variants={{ rest: { y: "0%", opacity: 1 }, hover: { y: "-100%", opacity: 0 } }}
        transition={t.move}
      >
        {APPLE}
      </motion.span>
      <motion.svg
        viewBox="0 0 16 16"
        className={`${styles.icon} ${styles.under}`}
        aria-hidden="true"
        variants={{ rest: { y: "100%", opacity: 0 }, hover: { y: "0%", opacity: 1 } }}
        transition={t.move}
      >
        {ICON_PATHS.download.map((p) => (
          <path key={p.rest} d={p.rest} />
        ))}
      </motion.svg>
    </span>
  );
}
