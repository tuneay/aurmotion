"use client";

import { motion } from "motion/react";
import { useId, useRef, useState } from "react";
import { site } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import { ActionIcon } from "./ActionIcon.tsx";
import styles from "./Brief.module.css";
import { Sparkle } from "./Marks.tsx";

/** Briefs a reader can start from, one per format the films section shows: a short name on the
 * chip, the whole brief in the box. */
const EXAMPLES = [
  { label: "Launch film", brief: "A calm launch film for our app" },
  { label: "Feature teaser", brief: "A 20-second teaser for our new feature" },
  { label: "Logo reveal", brief: "Our logo, revealed on the beat" },
  { label: "Product walkthrough", brief: "A product walkthrough for our site" },
] as const;

interface BriefProps {
  /** Reports whether the reader is in the box, so the sky can answer. */
  onListen: (listening: boolean) => void;
}

/**
 * The first film starts here: the reader writes the brief, and "Start free" carries it into
 * sign-up, where the web app opens the new film with it (urun-akisi.md §4). A plain GET form, so
 * it works before the page's script has loaded. While the reader is in the box, the director's
 * colour rings it.
 */
export function Brief({ onListen }: BriefProps) {
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [value, setValue] = useState("");
  const [focused, setFocused] = useState(false);
  const listen = (on: boolean) => {
    setFocused(on);
    onListen(on);
  };

  return (
    <div className={styles.brief}>
      <form
        className={styles.box}
        action={site.links.signup}
        method="get"
        onFocus={() => listen(true)}
        onBlur={(e) => {
          if (!e.currentTarget.contains(e.relatedTarget)) listen(false);
        }}
      >
        <motion.span
          className={styles.ring}
          aria-hidden="true"
          initial={false}
          animate={{ opacity: focused ? 1 : 0 }}
          transition={focused ? t.quick : t.exit}
        />
        <Sparkle className={styles.mark} />
        <label htmlFor={id} className={styles.label}>
          Describe your film
        </label>
        <input
          ref={input}
          id={id}
          name="brief"
          className={styles.input}
          value={value}
          onChange={(e) => setValue(e.currentTarget.value)}
          placeholder="Describe your film"
          autoComplete="off"
          enterKeyHint="go"
          maxLength={280}
        />
        <motion.button
          type="submit"
          className={styles.submit}
          initial="rest"
          animate="rest"
          whileHover="hover"
          whileFocus="hover"
        >
          Start free
          <ActionIcon name="arrow" />
        </motion.button>
      </form>
      <ul className={styles.examples} aria-label="Start from an example">
        {EXAMPLES.map((example) => (
          <li key={example.label}>
            <button
              type="button"
              className={styles.example}
              aria-label={`Use the brief: ${example.brief}`}
              onClick={() => {
                setValue(example.brief);
                input.current?.focus();
              }}
            >
              {example.label}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
