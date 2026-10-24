import { springAt, springs } from "../motion/tokens.ts";
import styles from "./Principles.module.css";
import section from "./Section.module.css";

/** Four of FELSEFE's principles, as a customer meets them. */
const PRINCIPLES = [
  {
    title: "No default springs",
    text: "Motion comes from signed tokens. The base spring settles in 0.5 s with zero bounce, and a framework's default never ships.",
    art: "spring",
  },
  {
    title: "Measured, not eyeballed",
    text: "Every claim is rendered and measured: curves, frames, decibels and milliseconds.",
    art: "measure",
  },
  {
    title: "Sound is half the picture",
    text: "Every visual event gets a designed sound or a deliberate silence, and cuts land on the beat.",
    art: "sound",
  },
  {
    title: "Same input, same bits",
    text: "The same document renders bit-for-bit identically on the same backend, so a fix never drifts.",
    art: "bits",
  },
] as const;

/** `spring.smooth` over 1 s, drawn from the same function the site animates with. */
const SPRING_PATH = Array.from({ length: 49 }, (_, i) => {
  const v = springAt(springs.smooth, i / 48);
  return `${i === 0 ? "M" : "L"}${(i * 2.5).toFixed(2)} ${(36 - v * 28).toFixed(2)}`;
}).join("");

/** A waveform with a transient on every beat (four beats in the box). */
const WAVE = Array.from({ length: 30 }, (_, i) => {
  const phase = (i % 7.5) / 7.5;
  return 4 + 24 * Math.exp(-phase * 4) * (0.6 + 0.4 * (Math.abs(Math.sin(i * 7.31)) % 1));
});

function Art({ kind }: { kind: (typeof PRINCIPLES)[number]["art"] }) {
  switch (kind) {
    case "spring":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          <line className={styles.guide} x1="0" x2="120" y1="8" y2="8" />
          <path className={styles.ink} d={SPRING_PATH} />
        </svg>
      );
    case "measure":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          {Array.from({ length: 25 }, (_, i) => (
            <line
              // biome-ignore lint/suspicious/noArrayIndexKey: ticks are a fixed, ordered series
              key={i}
              className={i % 6 === 0 ? styles.ink : styles.guide}
              x1={i * 5}
              x2={i * 5}
              y1={i % 6 === 0 ? 14 : 24}
              y2="36"
            />
          ))}
        </svg>
      );
    case "sound":
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          {WAVE.map((h, i) => (
            <rect
              // biome-ignore lint/suspicious/noArrayIndexKey: bars are a fixed, ordered series
              key={i}
              className={styles.bar}
              x={i * 4}
              width="2.5"
              y={(20 - h / 2).toFixed(2)}
              height={h.toFixed(2)}
              rx="1"
            />
          ))}
        </svg>
      );
    case "bits":
      // Two renders of the same frame, side by side and identical.
      return (
        <svg viewBox="0 0 120 40" className={styles.svg} aria-hidden="true">
          {[0, 68].map((x) => (
            <g key={x} transform={`translate(${x} 2)`}>
              <rect className={styles.frame} width="52" height="36" rx="3" />
              <circle className={styles.fill} cx="18" cy="18" r="7" />
              <rect className={styles.fill} x="30" y="11" width="12" height="14" rx="1.5" />
            </g>
          ))}
          <path className={styles.ink} d="M56 16h8M56 22h8" />
        </svg>
      );
  }
}

export function Principles() {
  return (
    <section id="principles" className={section.section}>
      <div className={section.inner}>
        <header className={section.header}>
          <h2 className={section.title}>High floor, open ceiling.</h2>
          <p className={section.lead}>
            Every film clears the same gates before anyone sees it. Taste starts where the floor
            ends.
          </p>
        </header>
        <ul className={styles.grid}>
          {PRINCIPLES.map((p) => (
            <li key={p.title} className={styles.item}>
              <Art kind={p.art} />
              <h3 className={section.cardTitle}>{p.title}</h3>
              <p className={section.cardText}>{p.text}</p>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
