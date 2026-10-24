import { useId } from "react";

/** The logo's sparkle, which is also the director's mark (tasarim-sistemi.md §1.1, §5.2). */
const SPARKLE =
  "M12 1.5C12 7.3 16.7 12 22.5 12C16.7 12 12 16.7 12 22.5C12 16.7 7.3 12 1.5 12C7.3 12 12 7.3 12 1.5Z";

/** The director's mark in Kutup: AI is the only thing on the site drawn in it (ADR 0025). */
export function Sparkle({ className }: { className?: string | undefined }) {
  const id = useId();
  return (
    <svg viewBox="0 0 24 24" className={className} aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" style={{ stopColor: "var(--color-ai-start)" }} />
          <stop offset="1" style={{ stopColor: "var(--color-ai-end)" }} />
        </linearGradient>
      </defs>
      <path d={SPARKLE} fill={`url(#${id})`} />
    </svg>
  );
}

/** Status marks: color never carries meaning alone, so each has its own shape (§5.2). */
export function OkMark({ className }: { className?: string | undefined }) {
  return (
    <svg viewBox="0 0 12 12" className={className} aria-hidden="true" focusable="false">
      <path d="M2.5 6.4l2.3 2.3 4.7-5.4" />
    </svg>
  );
}

export function WarnMark({ className }: { className?: string | undefined }) {
  return (
    <svg viewBox="0 0 12 12" className={className} aria-hidden="true" focusable="false">
      <path d="M6 1.5l4.5 4.5L6 10.5 1.5 6z" />
    </svg>
  );
}

/** One of the six person colors (tasarim-sistemi.md §5.2). */
export type Person = 1 | 2 | 3 | 4 | 5 | 6;

/** A pointer in a person's color; the color stays a small mark (§5.2). */
export function Pointer({ person, className }: { person: Person; className?: string | undefined }) {
  return (
    <svg viewBox="0 0 20 20" className={className} aria-hidden="true" focusable="false">
      <path
        d="M3 2.5l13 6.2-5.6 1.6-2.3 5.4z"
        fill={`var(--color-person-${person})`}
        stroke="var(--color-raised)"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
    </svg>
  );
}
