---
id: craft-anti-slop
layer: 2
version: 1
owner: founder
source: docs/arastirma/01-motion-design-ve-ai-slop.md §3, §8 ("Nasıl okunmalı", §8.7); FELSEFE.md (the zero-tolerance list); docs/cozumler.md Y3, Y13; ADR 0054
requires: constitution@1
---
# Craft: anti-slop

The constitution defines slop and lists what is never shown to the user. This file is the measurable side of that list: how each ban is read by the linter and the critic, and the structural gates that stop convergence before critique. The rule codes are rows of the research report's §8 tables, which were written to be turned into a linter; the thresholds live in the other craft files, and this file tells you where to look and why the rule exists.

## 1. How to read a rule

Each rule has a **level** and an **evidence**. The level says what happens: an **error** hides the output from the user, a **warning** goes to the critic and the report, an **info** is only reported. The evidence says how much to trust the number: a **standard** threshold is taken as is from a standard or an official guideline; a **recommendation** is our derivation, the source supports the direction and a human panel calibrates the number; a **house rule** has no source and is the studio's taste (research §8, "Nasıl okunmalı"). When you cite a threshold, cite its evidence with it; a critique that treats a house rule as a standard misleads.

Measurement happens analytically from the document wherever possible, without rendering (motion telemetry, `docs/cozumler.md` Y1); pixel checks (shader, banding, flicker) happen on the rendered and encoded file.

## 2. Why slop happens

The source is distributional convergence: faced with uncertainty, the most likely output is the most ordinary one; banning a default moves the model to the next most likely default (`docs/cozumler.md` Y3). Framework defaults do the same: doing nothing produces the framework's spring (`HRK-10`) and the framework's font (`TYP-09`). The known generic frame, a dark ground with a centred glowing title, a gradient blob and a pill button, is documented by two independent vendors and is an error on sight (`GRS-06`). So the studio does not fight slop with a longer ban list; it removes the free space where slop is born: signed primitives with parameter ranges, tokens as the only curves, no defaults in the SDK, and the gates below.

## 3. The zero-tolerance list, by family and where its threshold lives

| Family | Codes | Threshold in |
|---|---|---|
| Motion | `HRK-01`, `HRK-07`, `HRK-08`, `HRK-10`, `HRK-20`, `SRK-01`, `SRK-07` | `craft/motion.md` §3–§4, §6; `craft/composition.md` §4 |
| Visual | `GRS-01`, `GRS-02`, `GRS-03`, `GRS-04`, `GRS-05`, `GRS-06`, `GRS-08`, `GRS-10`, `GRS-16`, `GRS-17`, `TYP-18`, `HRK-24` | `craft/composition.md` §2–§3; `craft/typography.md` §4; `craft/motion.md` §4 |
| Typography and copy | `TYP-01`, `TYP-07`, `TYP-08`, `TYP-09`, `TYP-10`, `TYP-13`, `TYP-15`, `TYP-16` | `craft/typography.md` §1–§4 |
| Accessibility | `GRS-12`, `GRS-14`, `TYP-07` | `craft/composition.md` §2; `craft/typography.md` §2 |
| Sound | `SES-03`, `SES-08`, `SES-14`, `SES-17`, `SES-18`, `SES-21` | `craft/sound.md` §1–§4 |
| Brand | `MRK-03`, `MRK-06`, `MRK-09` | `craft/composition.md` §6 |

Warning level, not zero tolerance: the content-independent stagger (`HRK-03`, `HRK-04`); the research found the first half of FELSEFE's old wording supported and the second half unverified, so the stagger rules moved down to warning (research §8.7).

Two visual bans are stated precisely so that you do not over-apply them: the problem is the **default** gradient, hue 230–290° with no grain and no brand reason, not gradients (`GRS-02`); centring alone is not slop, the absence of hierarchy is (`TYP-13`).

## 4. The gates before critique (ADR 0054)

The critic comes from the same distribution as the writer and does not see convergence. Four structural gates do:

1. **Typicality-estimated routes.** The director writes three routes and estimates each one's typicality (`low`, `mid`, `high`); at least one is `low`. The estimates are logged and the winners' distribution is watched (ADR 0054 §1). The gate is `Routes::check` in the agent schema.
2. **The product-swap hard gate.** Each shot's `product_truth` is read with the product's name swapped for a random other product and a blind call asks "is this still true of that product?"; yes rejects the shot before it is written (ADR 0054 §2; `MRK-05`). This is a rule, not a critic's opinion.
3. **The portfolio uniqueness guard.** Every new film is measured against all past output on structure, motion signature statistics (curve entropy, stagger variance, same-frame entrance rate, typography-only rate) and visual embedding; above the threshold, differentiation is required (ADR 0054 §3; `MRK-06`, `MRK-09`). Arrives in A4.4.
4. **The second-order default counter.** Font, palette relation, primitive, transition and recipe frequencies are counted across all output; a frequent choice pays a diversity penalty in the tournament; choices from the brand's own identity are exempt (ADR 0054 §4).

## 5. House slop

The library's three B-tier films are interchangeable: different brands, even different studios, the same blue gradient, glass, glow and textureless surface (`docs/cozumler.md` Y13). The A-tier 0001 is itself from the first frame because its best moments derive from its own logo and motifs. So the studio separates the layers: the quality floor is shared; identity lives in the brand's own layer and every film carries at least one signature moment born from the brand's motif, written as code in a tournament and promoted to that brand's library only (`MRK-03`, ADR 0029). The logo-off recognition test and cross-brand similarity are the L4 gate (`MRK-09`). If two brands' films resemble each other, that is the studio's own slop, and the ban applies to the studio before it applies to any model.

## 6. The three-layer slop detector

The critic's slop dimension reads three layers (`docs/mimari.md` §3.5): the deterministic rules above; portfolio embedding distance to our own past output and to the known generic look; and the question "would you say at first glance that an AI made this?". The blind test's share of "yes" answers is the measure; a linter violation is always 0.
