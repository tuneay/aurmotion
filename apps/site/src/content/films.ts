/**
 * The film slots on the page: the reel under the hero and the formats grid. Each slot names a
 * format from the reference library's axes (references/README.md) and plays the file at `src`.
 *
 * PLACEHOLDER: until aurmotion renders its own films, scripts/placeholder-films.sh cuts the files
 * from references/ into public/films/, which git ignores. They are other studios' work: they stay
 * on this machine and are replaced before the site is published (A8).
 */
export interface Film {
  readonly slot: string;
  /** The format, as the caption names it. */
  readonly format: string;
  /** Width / height of the file, so the frame holds its shape before the video loads. */
  readonly aspect: "16 / 9" | "4 / 5";
  readonly src: string;
  readonly poster: string;
}

function film(slot: string, format: string, aspect: Film["aspect"] = "16 / 9"): Film {
  return { slot, format, aspect, src: `/films/${slot}.mp4`, poster: `/films/${slot}.jpg` };
}

/** The reel under the hero; the only film that plays with sound on request. */
export const reel = film("reel", "Reel");

/** The reel's length in seconds, as scripts/placeholder-films.sh cuts it; the stage's ruler. */
export const REEL_SECONDS = 24;

/** The formats grid: one wide film and a portrait cut, then three formats in a row. */
export const formats = {
  lead: film("launch", "Launch film"),
  side: film("social", "Social cut", "4 / 5"),
  row: [
    film("feature", "Feature launch"),
    film("explainer", "Product explainer"),
    film("promo", "Promo short"),
  ],
} as const;
