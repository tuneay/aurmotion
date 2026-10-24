import { site } from "../content/site.ts";
import { Button } from "./Button.tsx";
import { Lockup } from "./Logo.tsx";
import styles from "./Nav.module.css";

const sections = [
  { href: "#how", label: "How it works" },
  { href: "#proof", label: "Proof" },
  { href: "#principles", label: "Principles" },
] as const;

/** The floating pill: one raised surface over the page's single plane (ADR 0025). */
export function Nav() {
  return (
    <header className={styles.bar}>
      <nav className={styles.pill} aria-label="Main">
        <a href="/" className={styles.brand} aria-label={`${site.name} home`}>
          <Lockup size={20} />
        </a>
        <ul className={styles.links}>
          {sections.map((s) => (
            <li key={s.href}>
              <a href={s.href} className={styles.link}>
                {s.label}
              </a>
            </li>
          ))}
        </ul>
        <div className={styles.actions}>
          <span className={styles.web}>
            <Button href={site.links.web} kind="quiet" size="s">
              Open in browser
            </Button>
          </span>
          <Button href={site.links.download} kind="primary" size="s">
            Download for Mac
          </Button>
        </div>
      </nav>
    </header>
  );
}
