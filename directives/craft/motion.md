---
id: craft-motion
layer: 2
version: 1
owner: founder
source: docs/arastirma/01-motion-design-ve-ai-slop.md §7, §8.1; docs/mimari.md §3.2–§3.3; ADR 0028
requires: constitution@1
---
# Craft: motion

How a motion is timed, eased, staggered and framed in this studio. Every number here is a row of the research report (`docs/arastirma/01-motion-design-ve-ai-slop.md`, cited by rule code or section) or a published token of the motion library (`atelier.motion@1`, ADR 0028). Each threshold carries its level (error hides the output from the user; warning goes to the critic and the report; info is only reported) and its evidence (standard, recommendation, house rule). Where the number is a recommendation, treat it as the current calibration, not as truth; the human panel moves it.

## 1. The timing model

We time with Apple's perceptual spring: a duration T (how long the motion is perceived to take) and a bounce b (research §7.3). The physics follows from them with mass 1: `k = (2π/T)²`, `c = (1 − b)·4π/T` (research §7.4, official). Bounce 0 is the default and the most versatile; about 0.15 is small, 0.3 is visible, above about 0.4 is exaggerated for an interface element (research §7.3, WWDC23). Momentum-carrying gestures use roughly 80 % damping, which is bounce 0.2 (research §7.3, WWDC18).

The library's tokens, the only curves a script may name (ADR 0028; `docs/mimari.md` §3.2):

| Token | T | Bounce | Overshoot | Use | Source |
|---|---|---|---|---|---|
| `spring.smooth` | 0.50 s | 0 | 0 % | Default entrance, displacement, camera | research §7.2 |
| `spring.calm` | 0.55 s | 0 | 0 % | A calmer default | research §7.2 |
| `spring.snappy` | 0.50 s | 0.15 | ≈ 0.6 % | Card, panel, the result of a click | research §7.2 |
| `spring.momentum` | 0.30 s | 0.20 | ≈ 1.5 % | A thrown or swiped element | research §7.2 |
| `spring.bouncy` | 0.50 s | 0.30 | ≈ 4.6 % | Only a reward or a hero moment; at most one per scene | research §7.2 |
| `spring.interactive` | 0.15 s | 0.14 | ≈ 0.5 % | Cursor following, dragging | research §7.2 |

Measured bezier tokens, better than springs for text and layout motion (`docs/mimari.md` §3.2; measured frame by frame on 0007):

| Token | Curve | Duration | Use | Source |
|---|---|---|---|---|
| `ease.glide` | `cubic-bezier(0, 0.25, 0, 0.95)` | ≈ 600 ms (360–780) | Entrance, a line gliding in, settling; a vertical tangent at the start so the motion begins on the first frame and settles with a long soft tail | 0007, T70 |
| `ease.exit` | exponential ease-in, τ ≈ 125 ms | until the cut | Exit in a momentum swap; never slows, the cut lands on the fastest frame | 0007, T69 |
| `ease.layout` | `cubic-bezier(0.92, 0.03, 0.06, 0.98)` | ≈ 630 ms (586–700) | A row being added, a box growing; the new content is inserted mid-curve | 0007 |

Apple's system curves are the fallback (`ease.system_enter` (0, 0, 0.58, 1), `ease.system_exit` (0.42, 0, 1, 1), `ease.system_standard` (0.42, 0, 0.58, 1)) within 100–500 ms (research §7.5, official). Linear is used only by deliberate choice, for example the mask fronts of T72 (`HRK-06`).

**Why tokens and not numbers.** A number typed into a script is a guess; a token is a measured and signed choice. The SDK accepts only tokens as curves, so a guess does not compile (ADR 0058 §5). A new curve enters the library with its measurement and its source, not the script (ADR 0028).

**The framework's default spring never.** Remotion's `spring()` without config and Core Animation's default are mass 1, stiffness 100, damping 10: T ≈ 0.63 s, bounce 0.5, overshoot ≈ 16 % (research §7.2, §7.9). That is above Apple's own "exaggerated" line. The linter rejects it as an error (`HRK-10`).

## 2. Durations

- Interface motion lives in the 100–500 ms band (research §7.1, §5). The linter's bands by distance: up to 10 % of the frame diagonal 100–250 ms; 10–40 % 250–450 ms; a full-frame move 400–700 ms; outside the band is a warning; above 1000 ms is a warning unless the motion is tagged ambient, camera or hero (`HRK-11`, recommendation). Below 50 ms or below 2 frames is an error: it reads as a jump (`HRK-11`).
- Durations sit on frames: at 30 fps 100 ms is 3 frames, 300 ms is 9, 500 ms is 15; at 60 fps 300 ms is 18 frames (research §7.1, arithmetic). The solver quantises for you; write milliseconds or beats and let it land.
- **Exit no longer than entrance.** The ratio exit ÷ entrance above 1.0 is a warning; the target is 0.5–0.87 (`HRK-12`, standard). The reason: what leaves has already been read; lingering on it steals the next moment.
- A spring is named by its T, so a spring motion takes no duration; an eased motion takes one, within the token's range (ADR 0058 §5). Apple: the perceptual duration stays fixed while other parameters change; do not wait for the settle time (research §7.3).
- Easing matches the role: an ease-in on an entrance is a warning; the same curve for entrance, exit and standard motion is a warning (`HRK-13`, standard). Entrances decelerate into place; exits accelerate out.

## 3. Bounce

- Bounce up to 0.15 is free; 0.15–0.30 is a warning unless the motion carries momentum; above 0.40 is an error, that is damping ratio below 0.6 and overshoot above 9.5 % (`HRK-08`, standard). Exception: when the overshoot's absolute amplitude is at most 4 px at 1080p, high bounce is acceptable; the WWDC24 text recipe bounces a few pixels (`HRK-08`, research §7.7).
- Effect properties never bounce: opacity, colour and blur use a damping ratio of 1.0; any overshoot is an error (`HRK-09`, standard).
- Easings named `back`, `elastic` or `bounce` are an error, unless a project rule allows them and the scene has at most one hero moment (`HRK-07`).
- A reduced-motion variant exists: springs tighten, x/y/z transitions become fades, z depth and blur in and out are not animated (`HRK-18`, research §7.3 HIG Accessibility).

## 4. Choreography

- Count independent entrances in the same frame (±1): displacement above 2 % of the diagonal or scale change above 5 % counts; a parent group counts as one. More than three is a warning, more than five an error (`HRK-01`, recommendation). The reason is object tracking capacity: the eye cannot follow more.
- One accented motion per beat or per 500 ms window (`HRK-02`, recommendation; staging).
- A stagger's step is between 1 frame and 150 ms; below 1 frame reads as simultaneous (error), above 150 ms reads as separate events (warning); the typical band is 30–80 ms; apple.com uses 20–40 ms (`HRK-03`, recommendation).
- **The step is derived from the content**: reading speed, item length, importance. In a sequence of four or more items, a coefficient of variation below 5 % with no content derivation is a warning; more than 60 % of a film's sequences sharing one offset is a warning (`HRK-04`, house rule; the evidence is weak and says so).
- A whole stagger stays under 1.0 s; after the first 6–8 items the rest enter together (`HRK-05`, recommendation).
- Entrance signature: more than 60 % of entrances sharing one bundle of properties, curve and duration is a warning; the centred title fading up about 20 px in about 0.6–0.7 s is the known generic entrance and a warning on its own (`HRK-21`, recommendation).
- Velocity is continuous across keyframe boundaries that are not cuts: a jump above 50 % of the motion's peak speed, or a reversal without deceleration, is a warning (`HRK-14`).
- A dead hold: a wait that exceeds the reading time by more than 1 s and carries no secondary motion, camera drift or light change for more than 3 s is a warning (`HRK-23`).
- A 3D object spinning or decorative particles for more than 3 s with no tie to an event is a warning (`HRK-24`, house rule).

## 5. Camera and speed

- Pan or content scroll speed at 24–30 fps: up to 14.3 % of the frame width per second is free, 14.3–33 % is a warning, above 33 % is an error unless it is a deliberate blurred whip; at 60 fps the limit may be relaxed up to 2.5× (`HRK-15`, standard guideline; the 60 fps relaxation is unverified).
- A sharp edge moving faster than about 10 px per frame at 30 fps at 1080p without motion blur is a warning; the target is a 180° shutter equivalent, half the frame interval (`HRK-16`, recommendation).
- Camera vocabulary: a slow push, a slow orbit or turn (either the camera or the product turns, never both), a top-down or frontal graphic opening, a macro slide over a detail, a pull back to the hero frame (research §7.10). Push 1–5 % of the frame width, follow 3–10 %; the camera does not stop at a cut; no shake (research §7.10, opinion).
- A continuous oscillation or loop covering more than 25 % of the frame at 0.1–0.5 Hz for more than 5 s is a warning; a web-embedded loop longer than 5 s needs a pause control (`HRK-17`, HIG and WCAG 2.2.2).
- Vestibular risks are warnings: a full-frame zoom of 2× or more in under 1 s, parallax layer speed ratios above 2:1, an element larger than 25 % of the frame rotating (`HRK-19`, opinion; the numbers have no source).
- Frame rate below 30 fps is an error; fast graphics and screen content prefer 60 fps (`HRK-22`, standard).

## 6. Reason and continuity

- Every motion has a `because`: attention, relation, state change or a source inside the world. An empty cause is an error (`HRK-20`, house rule from FELSEFE principle 5). Write the reason as a motion designer would say it to a colleague, in the film's language.
- Elements leave the way they came or are carried into the next scene (`SRK-04`, standard). Continuity rules proper are in `craft/composition.md`.

## 7. Techniques

Techniques are catalogued in `references/techniques.md` by T code with the references they were seen in. They are candidates until a primitive carries them; use a technique's name in `because` when you reach for its craft. Three are measured deeply enough to be tokens today: the momentum swap (T69), block-type-glide (T70) and the discontinuity at peak speed (T71), all from 0007. Techniques marked ⚠ carry a slop risk and are used only under their stated condition.
