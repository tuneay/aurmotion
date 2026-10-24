"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";
import { ActionIcon, type IconName } from "./ActionIcon.tsx";
import styles from "./Button.module.css";

interface ButtonProps {
  href: string;
  kind: "primary" | "secondary" | "quiet";
  size: "m" | "s";
  icon?: IconName;
  children: ReactNode;
}

/**
 * A link styled as a button; every button on the site leads somewhere. Its colors change
 * instantly on hover (motion.instant); only the icon moves, to preview the action.
 */
export function Button({ href, kind, size, icon, children }: ButtonProps) {
  return (
    <motion.a
      href={href}
      className={`${styles.button} ${styles[kind]} ${styles[size]}`}
      initial="rest"
      animate="rest"
      whileHover="hover"
      whileFocus="hover"
    >
      {icon && <ActionIcon name={icon} />}
      {children}
    </motion.a>
  );
}
