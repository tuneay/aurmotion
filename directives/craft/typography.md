---
id: craft-typography
layer: 2
version: 1
owner: founder
source: docs/arastirma/01-motion-design-ve-ai-slop.md §7.7–§7.8, §8.2; docs/mimari.md §3.2; docs/tipografi-stratejisi.md; ADR 0011
requires: constitution@1
---
# Craft: typography and copy

Text on screen is read or it is texture; the studio never confuses the two. A read text earns its hold, its size, its contrast and its words; a texture text (a streaming answer, a status strip, code) stays in the background and is never put in focus as if it were to be read. The SDK names the role on every text layer (`text_role: "read"` or `"texture"`), and the reading rules below bind only the first.

## 1. Reading time

- A read text holds, after it has fully entered and reached 90 % opacity, at least max(0.833 s, characters ÷ 17) including spaces; below that is a warning; below characters ÷ 20 is an error (`TYP-01`, recommendation from Netflix's 17 and 20 characters per second).
- The solver enforces the hard reading window and the linter warns on the soft one (`spec/03` §4). When a hold is a design decision, write it as a constraint with its reason, as example 01 does with `title_hold` (`spec/ornekler/README.md` §01); an unwritten hold is the earliest solution, which is the hard threshold.
- A single text block holding longer than 7 s is reported (`TYP-02`, standard); titles and persistent labels are exempt.
- A word swap gives each word its own window; the window cannot be shorter than the longest word's hard reading time (`spec/ornekler/README.md` §03).

## 2. Measure

- Line length above 42 characters (32 in the education and accessibility profile), more than 2 lines, or a block wider than 68 % of the frame is a warning (`TYP-03`, standard).
- When one block replaces another, the gap is either at most 2 frames or at least 0.5 s; 3–11 frames at 24 fps is a warning (`TYP-04`, standard).
- Text enters and exits either on the cut (±2 frames) or at least 0.5 s away from it; 1–11 frames at 24 fps is a warning (`TYP-05`, standard).
- Read text smaller than 4 % of the frame height (≈ 43 px at 1080p) is a warning; smaller than 2.5 % (≈ 27 px) is an error; decorative micro labels that carry no information are exempt (`TYP-06`, recommendation, to be calibrated).
- Contrast is measured on the rendered frame behind the glyphs, at the worst moment of the hold: below 4.5:1 (3:1 for large text, 24 px equivalent and up) is an error; APCA Lc below 60 for body and below 45 for headings is a warning (`TYP-07`, standard).

## 3. Fonts

- No SF Pro, SF Compact or New York in client work: Apple's licence allows them only for interface mock-ups on Apple platforms (`TYP-10`, standard; research §7.8). No font without a licence record at all (`TYP-10`). The studio's library is serif-led and OFL-licensed (ADR 0011, `docs/tipografi-stratejisi.md`); the film's fonts come from it or from the brand kit.
- Inter, Roboto, Open Sans, Lato, Arial and system-ui are an error unless the brand kit names them; Space Grotesk and its "instead of Inter" cousins are an error without a brand reason (`TYP-09`, recommendation). The reason is distributional convergence: banning one default moves the model to the next.
- A font that falls back to a system or fallback family, or is not loaded before the first frame, is an error (`TYP-08`, standard).
- Thin weights (Ultralight, Thin, Light) below 4 % of the frame height are a warning (`TYP-11`, standard on the weights, recommendation on the size).
- Apple's rules carried to a licensed face: headings at weight 600; line height 1.0–1.07 at 56 px and above; tracking between −0.01 em and −0.015 em at 80 px and above, about 0 around 40 px, slightly positive at small display sizes; no thin weights; let a variable font's optical size axis work (research §7.8, derived). These values were tuned on SF Pro's own metrics, so recalibrate by eye on every other face. Tracking tighter than −0.03 em on an 80 px heading is a warning (`TYP-12`).

## 4. Hierarchy and copy

- A heading-to-body size ratio below 2 is a warning; the target is 3 or more; more than 80 % of blocks centred at the same size and weight is a warning (`TYP-13`, recommendation). Centring alone is not slop; sameness is.
- A card carries at most 5 words in its heading (the average target is about 3), a support line at most 10 words, and a feature film has one tagline (`TYP-14`, recommendation; 0001 has about 6 slogans in 67 s).
- Empty copy is an error on screen and in voice-over, case-insensitive: "unlock the power", "revolutionize", "seamless", "supercharge", "game-changer", "next-gen", "the AI-powered … for modern …", "Save time. Work smarter."; in Turkish "gücünü keşfedin", "devrim yaratın", "sorunsuz", "yeni nesil", "oyunun kurallarını değiştiren", "bir üst seviyeye taşıyın". The negative parallel ("not just X, but Y") and the interchangeable triple benefit list are warnings (`TYP-15`, recommendation).
- Em-dash density above 1 per 100 words of screen text or voice-over is a warning (`TYP-16`).
- Typographic care: no straight quotes, "…" not "...", no widows or orphans, a non-breaking space between a number and its unit, tabular figures when numbers are compared (`TYP-17`, standard).
- No emoji in screen text unless a brand rule allows it (`TYP-18`).
- Copy is specific to this product: a name, a number, an action. The product-swap test (`MRK-05`, ADR 0054 §2) rejects a line that is still true after the product's name is replaced.

## 5. Kinetic type

- Apple's only published text recipe (WWDC24): 0.9 s in total, 0.4 s per element, position on a snappy spring, glyph opacity ease-in, blur from glyph height ÷ 16 to 0, vertical offset from −descent to 0, non-highlighted text fades in 0.2 s; only the highlighted words move, because animating every glyph felt monotonous (research §7.7, official).
- The studio's measured tokens for text motion are `ease.glide` for a line settling and `ease.exit` for a momentum exit; the block-then-type-then-glide recipe (T70) and the momentum swap (T69) were measured on 0007 and are the primitives' basis (`craft/motion.md` §1).
- Emphasis-settling type (T05), reading-speed staggered builds (T09; equal spacing is mechanical, `HRK-04`), the word swap with ground sync (T13) and the caret-led line (T50) are the catalogued techniques; see `references/techniques.md`.
