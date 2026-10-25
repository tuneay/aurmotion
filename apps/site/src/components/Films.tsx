import { type Film as FilmSlot, formats } from "../content/films.ts";
import { site, startFrom } from "../content/site.ts";
import { Film } from "./Film.tsx";
import styles from "./Films.module.css";
import section from "./Section.module.css";

/** Every film is a way in: the first film starts from the one the reader liked. */
function make(film: FilmSlot): { label: string; href: string } {
  return { label: "Make one like this", href: startFrom(film.slot) };
}

/**
 * What a subscription buys, shown before anything is explained: films in the formats people
 * order, each playing while it is on screen, each one a start.
 */
export function Films() {
  return (
    <section id="films" className={section.section}>
      <div className={section.inner}>
        <header className={section.header}>
          <h2 className={section.title}>Films, not templates.</h2>
          <p className={section.lead}>
            {site.name} builds each film for your brand in a real motion engine, with type, timing
            and sound designed together, then cuts it for every channel from the same document.
          </p>
        </header>
        <div className={styles.grid}>
          <Film film={formats.lead} caption action={make(formats.lead)} className={styles.lead} />
          <Film
            film={formats.side}
            caption
            fillRow
            action={make(formats.side)}
            className={styles.side}
          />
          {formats.row.map((film) => (
            <Film key={film.slot} film={film} caption action={make(film)} className={styles.row} />
          ))}
        </div>
      </div>
    </section>
  );
}
