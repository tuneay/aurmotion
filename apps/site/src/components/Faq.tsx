"use client";

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useId, useState } from "react";
import { questions } from "../content/faq.ts";
import { t } from "../motion/tokens.ts";
import styles from "./Faq.module.css";
import section from "./Section.module.css";

/** The questions a buyer asks before paying; any number can be open at once. */
export function Faq() {
  return (
    <section id="faq" className={section.section}>
      <div className={`${section.inner} ${styles.layout}`}>
        <header className={section.header}>
          <h2 className={section.title}>Questions, answered.</h2>
          <p className={section.lead}>How credits work, what stays free, and what you need.</p>
        </header>
        <ul className={styles.list}>
          {questions.map((item) => (
            <Question key={item.q} q={item.q} a={item.a} />
          ))}
        </ul>
      </div>
    </section>
  );
}

/**
 * Opening is a reveal (motion.quick); closing is faster (motion.exit). The plus loses its
 * vertical stroke to become a minus; under reduced motion the answer only fades.
 */
function Question({ q, a }: { q: string; a: string }) {
  const [open, setOpen] = useState(false);
  const reduce = useReducedMotion() ?? false;
  const id = useId();
  return (
    <li className={styles.item}>
      <h3 className={styles.heading}>
        <button
          type="button"
          className={styles.question}
          aria-expanded={open}
          aria-controls={id}
          onClick={() => setOpen((o) => !o)}
        >
          {q}
          <svg viewBox="0 0 16 16" className={styles.sign} aria-hidden="true">
            <path d="M3.5 8H12.5" />
            <motion.path
              d="M8 3.5V12.5"
              initial={false}
              animate={{ scaleY: open ? 0 : 1 }}
              transition={reduce ? { duration: 0 } : open ? t.quick : t.exit}
            />
          </svg>
        </button>
      </h3>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            id={id}
            className={styles.answer}
            initial={reduce ? { opacity: 0 } : { height: 0, opacity: 0 }}
            animate={reduce ? { opacity: 1 } : { height: "auto", opacity: 1 }}
            exit={
              reduce
                ? { opacity: 0, transition: t.fade }
                : { height: 0, opacity: 0, transition: t.exit }
            }
            transition={reduce ? t.fade : t.quick}
          >
            <p className={styles.text}>{a}</p>
          </motion.div>
        )}
      </AnimatePresence>
    </li>
  );
}
