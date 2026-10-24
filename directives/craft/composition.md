---
id: craft-composition
layer: 2
version: 1
owner: founder
source: docs/arastirma/01-motion-design-ve-ai-slop.md §8.3, §8.4, §8.6; docs/mimari.md §3.1–§3.2; FELSEFE.md principles 4, 5, 11, 13
requires: constitution@1
---
# Craft: composition, continuity and brand

What is in the frame, how one frame becomes the next, and how the film stays this brand's. Numbers are rows of the research report.

## 1. One focus

- At any moment one element is the focus; the eye goes where the most motion or the largest contrast change is. Two strong focuses at once is an attention conflict (`docs/cozumler.md` Y1.2).
- Every element earns its place; when unsure, remove (constitution, principle 4). At most three independent entrances in one frame (`HRK-01`).
- Frames that carry only typography, with no product, interface, photograph or owned motif, above 40 % of the film's duration is a warning (`GRS-09`); the same measure read as brand presence is `MRK-01`.

## 2. Frame and surfaces

- 16:9 safe area: a text bounding box outside the 90 % title-safe area (5 % per edge, SMPTE and EBU) is an error; a critical action outside 93 % (3.5 % per edge) is a warning (`GRS-12`, standard).
- 9:16: text outside the 14–65 % vertical band, or inside the right ≈ 15 % icon column, is a warning; adjustable per platform (`GRS-13`, opinion).
- Flashes: more than 3 general flashes (luminance change ≥ 0.10 with the dark state below 0.80) or more than 3 red flashes in any 1 s over ≈ 11 % of the frame is an error (`GRS-14`, standard). Moving stripes over 25 % of the frame or static stripes over 40 % are a warning (`GRS-15`).
- Render integrity: an empty or black frame, luma flicker between frames, unintended overflow outside the frame is an error (`GRS-18`, house rule).
- A gradient over 30 % of the frame without grain or noise is a warning; visible banding after H.264 encoding is an error (`GRS-03`). Grain is not decoration; it is what keeps a gradient photographic (T04).
- Pure #000000 or a toneless grey ground is a warning; 0001's paper white and ink black are toned (`GRS-07`).
- Glass or backdrop blur on the content layer is an error; more than one glass surface per scene on the control layer is a warning (`GRS-05`, standard). Coloured large-radius glows and neon outlines without a brand licence are an error (`GRS-04`).

## 3. Truth

- An interface screen whose source (a Figma frame, a screenshot, a design system) is not recorded in the document is an error: **do not invent a screen; ask for it** (`GRS-10`). Figma frames are captured at 3× (`docs/mimari.md` §3.3).
- A chart whose geometry deviates from its data by more than 1 %, or whose label disagrees with its geometry, is an error (`GRS-16`). The library's 0004 and 0005 carried an impossible clock and spelling errors; this check is a real need (`docs/mimari.md` §3.5).
- Text or a logo inside generative video is an error; letters are always drawn by code on top (`GRS-17`).
- Stock footage, generic abstract 3D and neon tech imagery in a feature film is a warning (`GRS-11`). The genre is a switch: a feature film without the real interface, or a brand film with a literal interface screen, is a warning (`MRK-08`).

## 4. Continuity

- A transition is bonded by at least one persistent element (a colour field, a shape, type, an object), a match cut or a camera move; an unbonded transition is a warning and more than 30 % unbonded is an error (`SRK-01`, recommendation). The hard cut itself is free.
- Canned effect transitions (wipes, star wipes, spins) are a warning (`SRK-02`).
- The same object keeps its logo colour, product shape, count and proportion across scenes; a change is an error (`SRK-03`).
- An element exits along its entry path or is carried to the next scene (`SRK-04`, standard). At a cut the camera is not at rest on both sides (`SRK-05`, info).
- The rhythm curve: a closing or hero shot shorter than 1.5× the median shot is a warning; a coefficient of variation of shot lengths below 15 % is a flat tempo and a warning (`SRK-06`, recommendation).
- Scope: in a surgical edit any frame outside the scope whose hash changed is an error (`SRK-07`, house rule from principle 7).
- Concept and tone: a mismatch between the brief's promise and the animatic is an error at the human gate (`SRK-08`).

## 5. Durations by genre

Feature film 20–45 s; explainer 60–90 s (the sector median is about 88 s); hero or launch film 60–90 s; short ad at most 40 s (`docs/mimari.md` §3.1). The closing logo holds at least 3 s (`MRK-02`).

## 6. Brand

- Brand presence: frames without the product, the interface, the logo or an owned motif above 40 % is a warning (`MRK-01`).
- An owned motif has a role in the document: lead, support or vanish; a motif standing in every scene as decoration is a warning (`MRK-03`).
- A reference brand's logo, motif or signature colour in client work is an error (`MRK-04`, house rule). Take the craft, never the identity.
- The product-swap test: a shot or a line still valid after the product's name is swapped for another product's is generic; the director's gate rejects it before critique (`MRK-05`, ADR 0054 §2).
- Second-order defaults at portfolio level: the same font, palette relation or composition archetype in more than 30 % of the last 20 projects, or keyframe embeddings too close to the studio's earlier output, is a warning (`MRK-06`). Choices that come from the brand's own identity are exempt: identity repeats, grammar does not (ADR 0054 §4).
- Provenance: a render without the record of which primitives, which human signatures and whether generative assets were used is an error (`MRK-07`).
- Logo-off recognition: with the logo and the name masked, a critic must pick the right brand among the studio's brands; two brands' keyframe embeddings closer to each other than to the studio's average is an error at the L4 gate (`MRK-09`, house rule; the threshold is calibrated with the panel).
- The brand motion identity is a typed object of ranges and behaviours, not single values: personality, brand curves, tempo, motif system, signature transition, typography and colour behaviour, sound identity (`docs/cozumler.md` Y13.2). The SDK accepts values inside the identity; stepping outside asks for a `because` and the linter warns (`docs/mimari.md` §3.2).
