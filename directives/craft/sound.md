---
id: craft-sound
layer: 2
version: 1
owner: founder
source: docs/arastirma/01-motion-design-ve-ai-slop.md §8.5; docs/cozumler.md Y2; docs/mimari.md §3.4; FELSEFE.md principle 6
requires: constitution@1
---
# Craft: sound

Sound is half the picture (constitution, principle 6). The sound engine arrives in A5 and schema 1 carries no audio, so today these rules shape the director's beat grid and the breath before the cut; the sound designer's role directive comes with A5. Numbers are rows of the research report.

## 1. The decision

- Every film has a sound decision: designed sound (music and/or foley) or a deliberately marked silent master. Neither is an error (`SES-21`, house rule from principle 6). Music is chosen before the animatic and its beat grid drives the cut (`docs/mimari.md` §3.1).
- The story works in silence. With voice-over, a caption track is required (error without one); a claim made only in voice-over with no visual or caption counterpart is a warning (`SES-18`, recommendation). Important on-screen text appears in the voice-over transcript when there is one (`SES-19`, standard).
- Music, sound effects and voice assets carry a provenance record: provider, plan, terms version, AI or human; a missing record is an error (`SES-17`).

## 2. Sync

- A sound effect is aligned by its transient peak, not its file start. The peak may lead the picture by at most 20 ms and trail it by at most 60 ms; the target is 0 to +1 frame (`SES-08`, standard-derived).
- Voice-over, lips and captions: audio more than 45 ms early or 125 ms late is an error (`SES-09`, standard).
- Cuts and hero events sit on the beat grid: more than 1 frame from the nearest beat, a section change off the downbeat, or the biggest opening off a 4-bar phrase is a warning; 20–30 % of cuts may deliberately land just before the beat (`SES-10`, recommendation).
- **Breath → beat.** Before a big cut the music dips 10–20 dB for 100–900 ms; the beat's transient lands inside the `SES-08` window (`SES-11`, measured on 0001). The dip is elastic, the beat is sharp.
- At a cut the camera does not stop (`SRK-05`); the sound does not either: no music cut mid-bar, a musical ending or a stinger at the end (`SES-15`).

## 3. Loudness and mix

- Integrated loudness is measured after AAC encoding, against the profile: web_social −14 LUFS ±1 LU, podcast −16 ±1, eu_broadcast −23 ±0.5, netflix_like −27 dialogue-gated ±2; outside is an error (`SES-01`, standard). Below −15 LUFS on web_social is a warning: platforms do not raise it (`SES-02`).
- True peak above −1.0 dBTP is an error, above −1.5 dBTP a warning; above −2.0 dBTP is a warning when the integrated level is above −14 LUFS (`SES-03`, standard).
- Short-term more than 5 LU above integrated, or momentary more than 8 LU above, is a warning (`SES-04`).
- Music under voice-over: less than 15 dB below the voice is a warning; 20 dB or more passes as accessible (`SES-06`). Ducking attacks in 30–80 ms, releases in 250–700 ms, starts at least 50 ms before the first word and does not release inside a sentence (`SES-07`).
- The phone-band copy (400 Hz–6 kHz) must keep the voice intelligible and at least 50 % of a hero effect's energy (`SES-16`).

## 4. Density and variety

- A frequently used effect class has at least 3 variants; the same variant never plays twice in a row; pitch (±50–100 cent) and gain (±1–2 dB) vary per trigger (`SES-12`, recommendation).
- At most one hero effect in 1.5 s; no overlapping hero effects; typing sounds at most 4 per second; under voice-over small effects duck by at least 6 dB (`SES-13`). Remove before you add.
- The same effect class on more than 50 % of transitions is the whoosh rain (`SES-14`, house rule).
- Web autoplay with sound must offer a pause or volume control within 3 s (`SES-20`, standard).

## 5. The score

The engine reads music into a score (tempo, beats and bars, sections, energy curve, breath points) and effects into labelled records (category, duration, transient offset, envelope, loudness) so you choose by the record, not by listening (`docs/cozumler.md` Y2). The visual energy curve from telemetry is correlated with the music's; a low correlation means the music plays for another film.
