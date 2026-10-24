import type { ReactNode } from "react";
import styles from "./Button.module.css";

interface ButtonProps {
  href: string;
  kind: "primary" | "secondary" | "quiet";
  size: "m" | "s";
  children: ReactNode;
}

/** A link styled as a button; every button on the site leads somewhere. */
export function Button({ href, kind, size, children }: ButtonProps) {
  return (
    <a href={href} className={`${styles.button} ${styles[kind]} ${styles[size]}`}>
      {children}
    </a>
  );
}
