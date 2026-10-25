"use client";

import { motion } from "motion/react";
import { useSyncExternalStore } from "react";
import { ICON_PATHS } from "../content/icons.ts";
import { t } from "../motion/tokens.ts";
import styles from "./ActionIcon.module.css";

export type IconName = "mac" | "download" | "arrow";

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

/**
 * Each icon previews its action when the pointer or focus reaches the button: the download arrow
 * drops into a tray that cups to catch it; the onward arrow steps forward.
 */
export function ActionIcon({ name }: { name: IconName }) {
  if (name === "mac") return <MacIcon />;
  return (
    <svg viewBox="0 0 16 16" className={styles.icon} aria-hidden="true">
      {ICON_PATHS[name].map((p) => (
        <motion.path
          key={p.rest}
          variants={{ rest: { d: p.rest }, hover: { d: p.hover } }}
          transition={t.move}
        />
      ))}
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
