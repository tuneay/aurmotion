# Measurable standards for motion timing, easing, choreography and on-screen text readability (lint-rule source notes)

Research date: 2026-10-23. Scope: numbers with exact origins that a deterministic render linter can check. Every value below is tagged **[OFFICIAL]** (a published standard or a design-system token in source code), **[GUIDE]** (an editorial guideline from a credible organization) or **[THUMB]** (rule of thumb, third-party or derived). Values marked "derived" are my own arithmetic on the cited numbers.

Method note: the WebSearch budget for this session ran out partway through (a shared per-turn limit), so several items below could not be checked against primary sources and are listed under Gaps instead of being guessed. JS-rendered sites (m3.material.io, m2.material.io, storybooks.fluentui.dev) returned no content, so token values were read from the design systems' source code on GitHub instead. That source is more authoritative than the docs pages anyway.

---

## 1. Animation principles (Disney / UX-in-Motion / design systems) and which ones become measurable checks

### Takeaway
The 12 Disney principles (Thomas & Johnston, 1981) are qualitative. Only about five map cleanly to lint checks: slow in/slow out (easing whitelist, ban on linear for spatial moves), timing (duration bands scaled to distance), staging (one focal motion at a time), follow-through/overlap (child offsets relative to parent), and exaggeration (overshoot cap via spring damping). Design systems turn these into tokens, but none of them publishes numeric rules for anticipation or arcs.

### Cited Findings
- [OFFICIAL/canon] The 12 principles come from Frank Thomas & Ollie Johnston, *The Illusion of Life: Disney Animation* (1981), pp. 47–69: squash & stretch, anticipation, staging, straight-ahead vs pose-to-pose, follow-through & overlapping action, slow in & slow out, arcs, secondary action, timing, exaggeration, solid drawing, appeal — [Wikipedia: Twelve basic principles](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- The Wikipedia summary gives **no frame counts** for any principle. "Timing" is defined as the number of drawings/frames for an action, and "slow in/out" as more drawings near the extremes and fewer in the middle. Squash & stretch keeps volume constant but no ratio is given — [Wikipedia](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- Staging per Thomas & Johnston: presenting an idea so it is "completely and unmistakably clear" — [Wikipedia](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- Arcs: natural motion follows arcs, and mechanical movement is the exception (straight lines) — [Wikipedia](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- Secondary action should be dropped if it distracts from the main action. Exaggeration needs restraint so it does not confuse — [Wikipedia](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- Lasseter (1987) applied the principles to 3D: *ACM SIGGRAPH Computer Graphics* 21(4):35–44 — [Wikipedia](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation)
- [GUIDE] Linear motion is perceived as unnatural compared with eased motion. Ease-out is the usual choice for entering elements, and ease-in for exits can feel unresponsive — [NN/g, Laubheimer 2020](https://www.nngroup.com/articles/animation-duration/)
- [GUIDE] Fluent 2: linear easing feels unnatural and is reserved for constant-rate cases such as rotation. Important elements get more prominent movement and longer durations, and less significant elements are grouped with synchronized timing — [Fluent 2 Motion](https://fluent2.microsoft.design/motion)
- [GUIDE] Carbon: duration should scale with the size of the change ("larger travel distance or scaling takes longer"), using a non-linear duration scale. Large or full-screen transitions should include continuous elements that guide the user — [Carbon Motion](https://carbondesignsystem.com/elements/motion/overview/)
- [GUIDE] Material (MDC-Android docs): "duration should increase as the area/traversal of an animation increases" — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- [GUIDE] Apple HIG Motion (updated 2025-09-09): add motion purposefully, keep feedback brief and precise, make motion optional, and let people cancel motion — [Apple HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [GUIDE] Fluent 2: limit motion to the focused element, because motion elsewhere distracts — [Fluent 2 Motion](https://fluent2.microsoft.design/motion)

### Inferences
Candidate lint rules derived from the principles. Thresholds come from Sections 2–3 where available.

| Principle | Measurable check | Proposed threshold | Basis |
|---|---|---|---|
| Slow in / slow out | Every spatial (position/scale/rotate-in-place) tween must use a whitelisted easing or spring. `linear` is allowed only for continuous rotation, progress, marquee or opacity loops | error on `linear` for translate/scale | NN/g, Fluent 2 |
| Timing | Duration must fall in a band that grows with travel distance (as % of frame diagonal) | e.g. ≤10% travel: 100–250 ms; 10–40%: 250–450 ms; full-frame: 400–700 ms (derived from M3/Carbon token bands) | Carbon, MDC, M1 |
| Staging | Count elements whose motion is "significant" (displacement >2% of frame diagonal or scale change >5%) in any 100 ms window | warn if more than 1 hero group starts in the same frame | Thomas & Johnston staging; Fluent "limit motion to focused element" |
| Follow-through / overlap | Children of a moving group should start or settle with an offset relative to the parent, not on the identical frame | child offset 1 frame ≤ Δ ≤ 50% of parent duration (heuristic) | principle only; no numeric source |
| Exaggeration | Spring overshoot cap | damping ratio ≥ 0.6 (M3 Expressive's bounciest token). That is ≈9.5% overshoot, derived as exp(−πζ/√(1−ζ²)) | M3 Expressive tokens |
| Secondary action | Secondary element amplitude below the primary's | secondary displacement < primary displacement | principle only |
| Arcs | Large diagonal moves (>25% of the frame) should follow a curved path, or be split into X/Y tracks with different easings | warn on straight diagonal paths >25% | principle only; no numeric source |

### Gaps
- Issara Willenskomer's "UX in Motion" 12 principles could not be fetched (Medium returned 403; uxinmotion.net refused the connection). From memory, unverified: Easing, Offset & Delay, Parenting, Transformation, Value Change, Masking, Overlay, Cloning, Obscuration, Parallax, Dimensionality, Dolly & Zoom ([original article URL](https://medium.com/ux-in-motion/creating-usability-with-motion-the-ux-in-motion-manifesto-a87a4584ddc)). Whether he gives numeric offset values was not verified.
- Val Head's *Designing Interface Animation* (2016) and Rachel Nabors' guidance were not reached directly. NN/g cites Head (2016) but does not quote her numbers.
- Chang & Ungar (1993), "Animation: from cartoons to the user interface" (UIST '93): the ACM DL page returned 403. Its principles (commonly summarized as solidity, exaggeration and reinforcement) are unverified here, and no numbers were obtained.
- No source publishes numeric thresholds for anticipation (e.g., wind-up amplitude or duration) or for arcs.

---

## 2. Duration and easing standards (design-system tokens, NN/g, Apple)

### Takeaway
UI motion converges on **50–500 ms**, with 100 ms for micro-feedback, 200–300 ms for standard transitions, ~400 ms as the upper end for large moves, and anything >500 ms reading as sluggish. Exits run 50–100 ms shorter than entrances. Material 3 now ships *both* duration/easing tokens (50–1000 ms) and physics springs (Standard vs Expressive motion schemes). For explainer video, these UI numbers are a floor: on-screen holds are governed by reading time (Section 5), not by transition length.

### Cited Findings

**Material Design 3 duration tokens [OFFICIAL]** (Jetpack Compose `MotionTokens.kt`, token VERSION v0_103) — [androidx MotionTokens.kt](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MotionTokens.kt)
- short1 50 ms, short2 100, short3 150, short4 200
- medium1 250, medium2 300, medium3 350, medium4 400
- long1 450, long2 500, long3 550, long4 600
- extraLong1 700, extraLong2 800, extraLong3 900, extraLong4 1000
- The same table appears in the MDC-Android theming docs — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)

**Material Design 3 easing tokens [OFFICIAL]** — [androidx MotionTokens.kt](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MotionTokens.kt)
- Standard `cubic-bezier(0.2, 0, 0, 1)`; Standard Accelerate `(0.3, 0, 1, 1)`; Standard Decelerate `(0, 0, 0, 1)`
- Emphasized `(0.2, 0, 0, 1)` in Compose. In MDC-Android it is a **path-based** two-segment curve (`M 0,0 C 0.05, 0 …`) rather than a single cubic-bezier, so Compose's value is an approximation — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- Emphasized Decelerate `(0.05, 0.7, 0.1, 1)`; Emphasized Accelerate `(0.3, 0, 0.8, 0.15)`
- Legacy `(0.4, 0, 0.2, 1)`; Legacy Accelerate `(0.4, 0, 1, 1)`; Legacy Decelerate `(0, 0, 0.2, 1)`; Linear `(0, 0, 1, 1)`

**Material 3 Expressive spring tokens [OFFICIAL]** (Compose `ExpressiveMotionTokens.kt`, VERSION v0_14_0; damping ratio / stiffness) — [androidx ExpressiveMotionTokens.kt](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ExpressiveMotionTokens.kt)
- Spatial (position, size, rotation): fast 0.6 / 800; default 0.8 / 380; slow 0.8 / 200
- Effects (opacity, color): fast 1.0 / 3800; default 1.0 / 1600; slow 1.0 / 800

**Material 3 Standard motion-scheme springs [OFFICIAL]** (`StandardMotionTokens.kt`, VERSION v0_14_0) — [androidx StandardMotionTokens.kt](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/StandardMotionTokens.kt)
- Spatial: fast 0.9 / 1400; default 0.9 / 700; slow 0.9 / 300
- Effects: identical to Expressive (1.0 / 3800, 1600, 800)
- MDC-Android exposes the same standard springs as theme attributes (`motionSpringFastSpatial` 0.9/1400, etc.) in its "physics system", available from 1.13.0 — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- Conflict: the third-party Flutter package `material_expressive` lists expressive default spatial damping as 0.73 rather than 0.8. Google's source code (0.8) is authoritative — [pub.dev material_expressive](https://pub.dev/packages/material_expressive); [pub.dev motor](https://pub.dev/packages/motor)

**Material transition patterns [OFFICIAL]** (MDC-Android) — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- Container transform: enter 300 ms, return 250 ms, FastOutSlowIn `(0.4, 0, 0.2, 1)`. Scrim is 32% black. Fade thresholds: enter 0–0.25, return 0.6–0.9
- Shared axis: 300 ms. Fade through: 300 ms. Fade: in 150 ms, out 75 ms, linear
- The doc is internally inconsistent: it maps `motionDurationLong1` to 300 ms in some sections and 450 ms in the token table.

**Material Design 1 / legacy M2 durations [OFFICIAL, legacy]** — [Material Design 1: Duration & easing](https://m1.material.io/motion/duration-easing.html)
- Mobile transitions are typically 300 ms. Large full-screen transitions take 375 ms. Entering 225 ms, exiting 195 ms
- "Transitions that exceed 400ms may feel too slow."
- Tablet ≈ +30% (300 → 390 ms); wearables ≈ −30% (300 → 210 ms); desktop 150–200 ms
- Curves: Standard `(0.4, 0, 0.2, 1)`; Deceleration `(0, 0, 0.2, 1)`; Acceleration `(0.4, 0, 1, 1)`; Sharp `(0.4, 0, 0.6, 1)` for exits that may return
- The m2.material.io speed page is JS-rendered and could not be read. The M1 values above are the original source most M2 summaries repeat.

**IBM Carbon [OFFICIAL]** — [Carbon Motion overview](https://carbondesignsystem.com/elements/motion/overview/)
- duration-fast-01 70 ms (buttons, toggles); fast-02 110 ms (fades); moderate-01 150 ms (small expansions, short moves); moderate-02 240 ms (expansion, toasts); slow-01 400 ms (large expansions, important notifications); slow-02 700 ms (background dimming)
- Productive: standard `(0.2, 0, 0.38, 0.9)`, entrance `(0, 0, 0.38, 0.9)`, exit `(0.2, 0, 1, 0.9)`
- Expressive: standard `(0.4, 0.14, 0.3, 1)`, entrance `(0, 0, 0.3, 1)`, exit `(0.4, 0.14, 1, 1)`
- Evaluation checklist: micro-interactions ≈90–120 ms with ease-out. Expressive motion is reserved for significant moments

**Microsoft Fluent 2 [OFFICIAL]** (`@fluentui/tokens` source, master) — [fluentui durations.ts](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/tokens/src/global/durations.ts); [fluentui curves.ts](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/tokens/src/global/curves.ts)
- ultraFast 50, faster 100, fast 150, normal 200, gentle 250, slow 300, slower 400, ultraSlow 500 ms
- curveAccelerateMax `(0.9,0.1,1,0.2)`, AccelerateMid `(1,0,1,1)`, AccelerateMin `(0.8,0,0.78,1)`, DecelerateMax `(0.1,0.9,0.2,1)`, DecelerateMid `(0,0,0,1)`, DecelerateMin `(0.33,0,0.1,1)`, EasyEaseMax `(0.8,0,0.2,1)`, EasyEase `(0.33,0,0.67,1)`, Linear `(0,0,1,1)`

**Atlassian [OFFICIAL]** (page © 2026) — [Atlassian: Applying motion](https://atlassian.design/foundations/motion/applying-motion)
- instant 0, xxshort 50, xshort 100, short 150, medium 200, long 250, xlong 400, xxlong 600 ms
- `motion.easing.out.practical` = `cubic-bezier(0.4, 1, 0.6, 1)`. The other curves are named without values on the page
- Entrances use ease-out, exits ease-in, in-place transforms ease-in-out. **Exits run 50–100 ms shorter than entrances** (e.g., flag enters at 250 ms and exits at 200 ms)
- Scale keyframes go 95% → 100% (in) and 100% → 95% (out). The page's component table contradicts its own text (entry/exit columns look swapped)

**Shopify Polaris [OFFICIAL]** (`polaris-tokens` source, main branch. The Polaris docs site now redirects to shopify.dev) — [Polaris motion.ts](https://raw.githubusercontent.com/Shopify/polaris/main/polaris-tokens/src/themes/base/motion.ts)
- motion-duration-0 through 500 in 50 ms steps, plus 5000 ms
- ease `(0.25,0.1,0.25,1)`, ease-in `(0.42,0,1,1)`, ease-out `(0.19,0.91,0.38,1)`, ease-in-out `(0.42,0,0.58,1)`, linear
- Keyframes: bounce scales to 0.85 at 75% and 1.05 at 82.5%; pulse goes from 0.85 to 2.5 while fading

**NN/g [GUIDE]** (Page Laubheimer, 2020-02-09) — [NN/g Animation duration](https://www.nngroup.com/articles/animation-duration/)
- General range 100–500 ms. Simple feedback (checkbox, toggle) ≈100 ms. Modal or large screen change 200–300 ms. Most cases fall in 100–400 ms, and 400 ms is already "very slow". At 500 ms animation feels like "a real drag"
- Enter is slightly longer than exit (example: 300 ms in, 200–250 ms out)
- Aim for "the shortest time that an animation can take without being jarring"
- Specify durations in ms, not frames

**Response-time limits [GUIDE]** (Jakob Nielsen, 1993) — [NN/g Response times](https://www.nngroup.com/articles/response-times-3-important-limits/)
- 0.1 s feels instantaneous. 1 s keeps the user's flow of thought. 10 s is the limit of attention

**Apple [OFFICIAL]**
- SwiftUI `spring(duration:bounce:blendDuration:)` defaults: duration 0.5 s, bounce 0.0 (critically damped). Bounce ranges from −1 (overdamped) to 1 (undamped) — [Apple: spring(duration:bounce:)](https://developer.apple.com/documentation/swiftui/animation/spring(duration:bounce:blendduration:))
- `.snappy` defaults to a 0.5 s duration with base bounce 0.15. `.smooth` has no bounce. `.bouncy` has "higher" bounce (no number given on the page fetched) — [Apple: snappy(duration:extraBounce:)](https://developer.apple.com/documentation/swiftui/animation/snappy(duration:extrabounce:))
- HIG: games should hold a consistent 30–60 fps. visionOS: avoid sustained oscillation near 0.2 Hz — [Apple HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)

### Inferences
- **Easing whitelist for the linter (union of official curves):** M3 standard/emphasized family, M3 legacy `(0.4,0,0.2,1)` family, Carbon productive/expressive, Fluent curve set, plus spring tokens (M3 Standard/Expressive, SwiftUI snappy/smooth). Any custom `cubic-bezier` outside this set should be a warning. CSS `ease` `(0.25,0.1,0.25,1)` is allowed (Polaris uses it), and `linear` is allowed only for opacity, rotation loops or progress.
- **Duration bands (UI-style transitions inside a video):** error if <50 ms (below the M3/Fluent/Atlassian minimum, and shorter than 2 frames at 30 fps); warn if a single element transition is >1000 ms (beyond M3 extraLong4) unless tagged "ambient/camera". Typical target 200–500 ms. Exit duration should be ≤ entrance duration, ideally 50–100 ms shorter (Atlassian, NN/g, M1 225/195).
- **Frame quantization (derived):** at 30 fps one frame is 33.3 ms, so 50 ms ≈ 1.5 frames and is not representable. Video tokens should snap to frames: at 30 fps, 100 ms = 3 f, 200 ms = 6 f, 300 ms = 9 f, 400 ms = 12 f, 500 ms = 15 f. At 24 fps, 300 ms ≈ 7 f and 500 ms = 12 f. At 60 fps, 300 ms = 18 f.
- **Spring physics (derived, unit mass; ω₀ = √k; 2% settling ≈ 4/(ζω₀); overshoot = exp(−πζ/√(1−ζ²))):**
  - M3 Expressive spatial fast (0.6/800): settles in ≈0.24 s with ≈9.5% overshoot
  - Expressive default (0.8/380): ≈0.26 s, ≈1.5% overshoot
  - Expressive slow (0.8/200): ≈0.35 s, ≈1.5% overshoot
  - Standard default (0.9/700): ≈0.17 s, ≈0.15% overshoot
  - Linter rule: spring damping ratio must be ≥0.6 for spatial properties and exactly 1.0 for effects (opacity/color). Effects must never overshoot, because overshooting opacity is meaningless.
- **Video context:** UI tokens were designed for direct-manipulation responsiveness (Nielsen's 0.1 s). In a non-interactive explainer, the 400–500 ms "sluggish" ceiling applies to *transitions*, not holds. Expressive/hero moments can reasonably use the 400–1000 ms band (Carbon slow-01/slow-02, M3 long/extraLong).

### Gaps
- m3.material.io (easing-and-duration and the springs pages) was not machine-readable. Its prose guidance on which token to use for which transition (e.g., "emphasized for hero transitions") could not be quoted. Values come from Google's own token source code instead.
- The exact M3 Emphasized path control points were truncated in the fetched doc.
- I found no official ms values for M3 Expressive springs expressed as durations. The settle times above are derived.
- The Fluent 2 docs page gives no numbers. The values come from the `@fluentui/tokens` source.
- The SwiftUI `.bouncy` base bounce was not confirmed (commonly cited as 0.3; unverified).

---

## 3. Choreography and stagger (sequencing, simultaneous elements, focal point)

### Takeaway
No major design system publishes a hard numeric stagger value or a maximum number of simultaneously moving elements. The guidance is qualitative: keep stagger offsets short, give hierarchy through duration, and keep motion on the focal element. Implementation examples cluster around **~30–80 ms per item** (Flutter's official cookbook uses 50 ms). Cognitive research says simultaneous tracking capacity is small and depends on speed (the folk "4–5 objects" figure is contested).

### Cited Findings
- [GUIDE] Fluent 2: stagger softens the entry of large sets or directs the eye. Keep offsets short, and skip stagger for very large groups where it would take too long. Important elements get more prominent motion and longer durations, and less significant ones are synchronized — [Fluent 2 Motion](https://fluent2.microsoft.design/motion)
- [GUIDE] Carbon: product teams own the choreography of how components enter, exit and interact. Large transitions should keep continuous elements to guide the eye — [Carbon Motion](https://carbondesignsystem.com/elements/motion/overview/)
- [OFFICIAL example] Flutter cookbook "staggered menu animation" uses a 50 ms stagger between items, a 250 ms slide per item and easeOut, with an extra delay before the final button — [Flutter docs](https://docs.flutter.dev/cookbook/effects/staggered-menu-animation) (via search summary)
- [THUMB] A third-party guide derived from Emil Kowalski's skills repo puts typical stagger at 30–80 ms and says longer delays feel sluggish. Stagger must not block interaction — [instagit summary](https://instagit.com/emilkowalski/skills/how-to-implement-stagger-animations-list-items.md)
- [OFFICIAL] Material container transform: the incoming content fades in during the first 0–25% of the transition, and on return over 60–90%. This is a sequencing rule *within* one transition — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- [OFFICIAL] Material shared axis and fade through are both 300 ms. Fade is 150 ms in and 75 ms out, i.e. out = 50% of in — [MDC-Android Motion.md](https://raw.githubusercontent.com/material-components/material-components-android/master/docs/theming/Motion.md)
- [GUIDE] Exits 50–100 ms shorter than entrances — [Atlassian](https://atlassian.design/foundations/motion/applying-motion)
- [Research] Multiple-object-tracking capacity "varies widely with display parameters". The common belief of 4–5 objects is disputed (Holcombe 2023), and capacities range from 1 to 6 targets depending on the task (Oksama & Hyönä 2004; Meyerhoff & Papenmeier 2020). Faster objects are harder to track. Pylyshyn & Storm (1988) were the first formal demonstration — [Wikipedia: Multiple object tracking](https://en.wikipedia.org/wiki/Multiple_object_tracking)
- [Research] Temporal crowding: people failed to track 3 targets when distractors revisited a target's path more than ~3 times/s (Holcombe & Chen 2013) — [Wikipedia: Multiple object tracking](https://en.wikipedia.org/wiki/Multiple_object_tracking)
- [Research] Animate motion captures visual attention (Pratt et al. 2010, *Psychological Science* 21:1724–1730, cited by NN/g). This supports "one focal motion at a time" — [NN/g](https://www.nngroup.com/articles/animation-duration/)

### Inferences
Candidate rules (all heuristics; no official numeric standard exists):

| Rule | Threshold | Basis |
|---|---|---|
| Same-frame starts | warn if >3 independent elements begin spatial motion on the exact same frame without being grouped (same parent/transform). Groups count as 1 | MOT capacity is low and speed-dependent; Fluent's "synchronize less significant" |
| Stagger interval | 30–80 ms per item (1–2 frames at 24/30 fps; 2–5 frames at 60 fps). Error if <1 frame (it reads as simultaneous) or >150 ms (it reads as separate events) | Flutter 50 ms; third-party 30–80 ms |
| Stagger regularity | Within one sequence, the coefficient of variation of inter-item offsets should be ≤20% unless easing-based (e.g., a decelerating stagger) | heuristic; nothing published |
| Total cascade length | (n−1)·stagger + item duration ≤ ~1 s for UI-like lists. For long lists cap the staggered items (e.g., first 6–8) and bring the rest in together | Fluent: skip stagger when it "would take too long" |
| Focal point | At most 1 element with "emphasized" motion (largest displacement or expressive easing) per beat. Other moving elements use effects-only (opacity) or ≤50% displacement | Thomas & Johnston staging; Pratt 2010; Fluent hierarchy |
| Speed of concurrent movers | If ≥2 elements move simultaneously, warn when any exceeds the camera-pan speed limit in Section 4 (≥1 frame width per ~7 s), because tracking fails faster at speed | MOT speed limits; RED pan rule |
| Exit vs enter | exit duration ≤ enter duration; typical exit/enter ratio 0.5–0.87 | MDC fade 75/150; M1 195/225; Atlassian |

### Gaps
- No published Material 3 stagger value was found. M3 pages were unreadable, and the commonly quoted "20 ms" Material stagger could not be sourced.
- No design system publishes a maximum count of simultaneously animating elements.
- Issara Willenskomer's "Offset & Delay" principle may contain numbers, but it was not reachable.

---

## 4. Video-specific timing: frame rates, shutter/motion blur, camera-move speed, safe areas

### Takeaway
Broadcast and cinema give hard numbers for safe areas (SMPTE: 93% action / 90% title; EBU R95: 3.5% / 5% margins per side) and a widely used pan-speed rule (≥7 s per full frame width at 24 fps with a 180° shutter, from RED). Social 9:16 UI safe zones are published only as moving third-party approximations (Meta ~14% top / ~35% bottom). Motion-graphics conventions for title reveals and holds have no standards body. Those should be derived from reading-time rules (Section 5).

### Cited Findings
- [GUIDE] RED: pan "no faster than a full image width every seven seconds". This assumes 24 fps theatrical viewing with a 180° shutter and holds regardless of lens or sensor. It is a starting point: 3 s per width shows clear judder, while 7 s is noticeably smoother. Swish pans (intentional full blur) are exempt — [RED: Camera panning speed](https://www.reddigitalcinema.com/red-101/camera-panning-speed)
- [GUIDE] RED: higher frame rates (48/60 fps) reduce judder without slowing the pan. Shooting at a high rate and playing back at 24/30 smooths fast moves — [RED: Camera panning speed](https://www.reddigitalcinema.com/red-101/camera-panning-speed)
- [GUIDE] RED: a 180° shutter is the most common cinema setting, ≈1/48 s at 24 fps. Larger angles look more smeared, smaller angles more stuttered. Angles well below 180° look like 1950s newsreels — [RED: Shutter angle](https://www.reddigitalcinema.com/red-101/shutter-angle-tutorial)
- [OFFICIAL] Apple HIG: a consistent 30–60 fps is smooth for games — [Apple HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] SMPTE ST 2046-1:2009: Safe Action Area = 93% of width and height and Safe Title Area = 90% of width and height, both centered in the production aperture. Covers 1920×1080, 1280×720, 720×576 and 720×480 — [SMPTE ST 2046-1 (GlobalSpec record)](https://reference.globalspec.com/ref/11004475/st-2046-1-2009); [SMPTE doc](https://pub.smpte.org/doc/st2046-1/20091123-pub/st2046-1-2009.pdf) (via search snippet; PDF not downloaded)
- [OFFICIAL] SMPTE RP 2046-2 covers 16:9 images shown on 4:3 and 16:9 displays and defines 90%/90% safe areas. The legacy CRT-era safe areas are "not reflective of current practice" — [NAB TV Tech Check 2010-03-15](https://nab.org/xert/scitech/2010/TVTechCheck/TV031510.asp) (via search snippet)
- [OFFICIAL] EBU R 095 v1.1 (June 2017): action safe = 3.5% margin on each side (7% total), graphics safe = 5% margin on each side (10% total). Clarification is taken from ITU-R BT.1848 — [EBU R95](https://tech.ebu.ch/publications/r095)
- [THUMB] Meta Reels/Stories 9:16 (1080×1920): keep text out of the top ~14% (~270 px) and bottom ~35% (~670 px), plus a bottom-right icon zone. These are third-party figures that claim Meta publishes percentages — [Hopper HQ](https://www.hopperhq.com/blog/instagram-reel-size/)
- [THUMB] Conflicting third-party safe areas for Reels: a central 1080×1420 (250 px clear at top and bottom); 880×1420 ([ContentStudio](https://contentstudio.io/blog/instagram-reel-size)); 1010×1440 ([Outfy](https://www.outfy.com/blog/?p=3850))
- [OFFICIAL] Netflix forced narratives (burned-in or on-screen text events): in/out times sit halfway through any fade, and if the text stays for the whole shot, out-time is 2 frames before the shot change — [Netflix Subtitle Timing Guidelines](https://partnerhelp.netflixstudios.com/hc/en-us/articles/360051554394-Timed-Text-Style-Guide-Subtitle-Timing-Guidelines)
- [OFFICIAL] Netflix shot-change rules (24 fps basis: 0.5 s = 12 f; 30 fps = 15 f; 60 fps = 30 f):
  - Text that starts within 0.5 s after a cut snaps to the cut
  - An out-time within 0.5 s before a cut extends to the cut, keeping a 2-frame gap
  - Otherwise the out-time sits 2 frames before the cut, or ≥12 frames after it
  — [Netflix Subtitle Timing Guidelines](https://partnerhelp.netflixstudios.com/hc/en-us/articles/360051554394-Timed-Text-Style-Guide-Subtitle-Timing-Guidelines)

### Inferences
- **Camera pan/move rule (derived from RED):** at 24 fps with a 180° shutter, horizontal content velocity ≤ 1 frame width / 7 s ≈ **14.3% of frame width per second** (≈275 px/s at 1920 wide, ≈11.4 px/frame). Warn between 14.3% and 33%/s (the 3 s-per-width judder zone). Error above 33%/s unless the move is a whip/swish pan with motion blur. The limit can scale roughly with frame rate (60 fps tolerates ≈2.5× more). That scaling is my extrapolation; RED gives no formula.
- **Motion blur rule:** for rendered motion blur, a 180° equivalent means blur over 50% of the frame interval (1/48 s at 24 fps, 1/60 s at 30 fps, 1/120 s at 60 fps). Only the 24 fps figure is in the source; the others are derived.
- **FPS conventions:** 24 fps (cinematic, but judders on fast pans), 30 fps (web/social standard), 60 fps (UI-like smoothness, recommended for fast motion graphics and screen recordings). Apple's 30–60 fps supports 30 as the floor for UI-heavy content. No single standard mandates fps for explainer video.
- **Safe-area lint:** for 16:9 deliverables, text bounding boxes must sit inside title-safe (SMPTE 90% / EBU 5% per side) and key action inside 93% / 3.5%. For 9:16 social: text inside the vertical band 14%–65% of frame height and away from the right-hand ~15% icon column (Hopper HQ approximations; treat as configurable per platform).
- **Cuts and text:** apply Netflix's on-screen-text rules to motion-graphic text. Text in/out must not fall 1–11 frames (at 24 fps) away from a scene cut. Either align it with the cut (±2 f) or keep it ≥0.5 s away.

### Gaps
- School of Motion and Motion Design School guidance on title reveal and hold durations could not be searched (search budget exhausted). I found no standards-body source for title-card durations.
- TikTok and YouTube Shorts official safe-zone numbers were not found, and Meta's own help page was not reached. All 9:16 figures are third-party.
- I found no source for the "7-second rule" expressed in degrees/s or as an fps-scaling formula; RED itself says it gives none.
- Ofcom's own current guidance page was not reachable (403), so only the PDF figures quoted in search snippets were used (see Section 6).

---

## 5. On-screen text: reading time, size, contrast

### Takeaway
Hard caption standards give reading-rate ceilings: **Netflix ≤20 characters/s for adults and ≤17 for children; BBC 160–180 wpm; DCMP 130–160 wpm** for educational content. Netflix sets a minimum of **5/6 s (20 frames at 24 fps) and a maximum of 7 s** per event, and DCMP 1⅓ s to 6 s. Average adult silent reading is **238 wpm** (non-fiction; Brysbaert 2019). Since motion-graphic text competes with moving visuals, the subtitle ceilings, not the raw reading rate, are the right lint limits. Contrast: WCAG 4.5:1 for normal text and 3:1 for large text, with APCA Lc 60–90 as a stricter size-aware alternative. No standard defines a minimum on-screen type size for video as a % of frame height.

### Cited Findings

**Netflix [OFFICIAL]**
- English (USA) Timed Text Style Guide: reading speed up to **20 characters per second** for adult programs and up to **17 characters per second** for children's programs. Max **42 characters per line**, max **2 lines** — [Netflix English (USA) TTSG](https://partnerhelp.netflixstudios.com/hc/en-us/articles/217350977-English-USA-Timed-Text-Style-Guide)
- General Requirements: minimum duration is 5/6 s per event (20 frames at 24 fps). Maximum is **7 s per event**. Text is center-justified at the top or bottom and should avoid overlapping on-screen text — [Netflix TTSG General Requirements](https://partnerhelp.netflixstudios.com/hc/en-us/articles/215758617-Timed-Text-Style-Guide-General-Requirements)
- Timing Guidelines: minimum **2-frame gap** between events at any frame rate. Gaps of 3–11 frames (at 24 fps) must be closed to 2 frames, so a gap is either 2 frames or ≥0.5 s. Minimum duration is 20 frames, and only for 1–2-word events. In-time is on the first frame of audio (±1–2 frames). Out-time lands ≥0.5 s after the audio ends when nothing follows — [Netflix Subtitle Timing Guidelines](https://partnerhelp.netflixstudios.com/hc/en-us/articles/360051554394-Timed-Text-Style-Guide-Subtitle-Timing-Guidelines)

**BBC [GUIDE]** (bbc.co.uk was not fetchable; figures come from a third-party summary)
- 160–180 wpm, or 0.33–0.375 s per word. A rule of thumb of ~0.3 s per word gives a 4-word subtitle 1.2 s. Max line width is 68% of a 16:9 frame (90% for 4:3). 2 lines are recommended, and 3 only if no important picture is obscured. Gaps between subtitles during speech pauses: "a second and a half" per this summary, but another summary says at least 1 s, so the sources conflict — [Clevercast: BBC Subtitling Guidelines](https://clevercast.com/bbc-subtitling-guidelines)
- The current BBC guideline version is uncertain. Search-result summaries reported both v1.2.5 (March 2026) and v1.2.3, and I could not tell which third-party page said which. The canonical page is [BBC Subtitle Guidelines](https://www.bbc.co.uk/accessibility/forproducts/guides/subtitles/) (not fetchable from this environment)

**DCMP Captioning Key [GUIDE]** (US educational media)
- Presentation rate: lower-level educational ≤ **130 wpm**, middle-level ≤ **140 wpm**, upper-level ≤ **160 wpm** — [DCMP Presentation Rate](https://dcmp.org/learn/601-captioning-key---presentation-rate)
- Caption duration: minimum **40 frames (1 s 10 f ≈ 1.33 s at 30 fps)**, maximum **6 s**. Prefer ≤2 lines — [DCMP Captioning Key: Text](https://dcmp.org/learn/597)
- 32 characters per line, including spaces (secondary source; JMU allows 32–36) — [3Play Media on DCMP](https://www.3playmedia.com/blog/dcmp-closed-captioning-standards/); [JMU](https://www.jmu.edu/accessibility/digital-accessibility/guides/captioning/caption-editing-guidelines.shtml)
- Background music under 5 s is not captioned — [DCMP Elements of Quality Captioning](https://dcmp.org/learn/602-captioning-key---elements-of-quality-captioning)

**Reading-speed research [Research]**
- Brysbaert (2019), *Journal of Memory and Language* 109:104047, a meta-analysis of 190 studies (18,573 participants). Adult English silent reading averages **238 wpm for non-fiction** and **260 wpm for fiction**. Most adults fall in 175–300 wpm (non-fiction) or 200–320 wpm (fiction). Oral reading averages 183 wpm. Rates are lower for children, older adults and L2 readers — [Brysbaert 2019 (doi)](https://doi.org/10.1016/j.jml.2019.104047); [BPS Research Digest](https://www.bps.org.uk/research-digest/most-comprehensive-review-date-finds-average-persons-reading-speed-slower)

**Contrast [OFFICIAL]**
- WCAG 2.2 SC 1.4.3 (AA): text needs **4.5:1**, and large text (≥18 pt = 24 CSS px, or ≥14 pt bold ≈ 18.67 px) needs **3:1**. Ratios are not rounded (4.499:1 fails). The criterion applies to images of text. Logotypes and incidental text (including text in a picture with significant other visual content) are exempt. SC 1.4.6 (AAA) requires 7:1 — [WCAG 2.2 Understanding 1.4.3](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)
- APCA (the candidate contrast method for WCAG 3, still draft), by Lc value:
  - **Lc 90**: preferred for body text (e.g., 18 px/300, 14 px/400)
  - **Lc 75**: minimum for body text (24 px/300, 18 px/400, 16 px/500, 14 px/700)
  - **Lc 60**: minimum for other content text (24 px/400, 16 px/700, 48 px/200)
  - **Lc 45**: headlines and large text (36 px normal, 24 px bold)
  - **Lc 30**: absolute minimum for any text (placeholder, disabled) and for solid icons
  - **Lc 15**: minimum for non-text elements; anything lower is treated as invisible
  - Sizes assume x-height 0.52 and CSS px — [APCA in a Nutshell](https://git.apcacontrast.com/documentation/APCA_in_a_Nutshell.html)

### Inferences
**Reading-time lint (core rule):**
- `min_hold_s = max(0.833, chars / CPS)`, where CPS = **17** by default (Netflix children's ceiling, which is safer for text competing with motion) and **20** as the hard error ceiling (Netflix adult). Count characters including spaces. Equivalent word-based check: ≥0.33–0.375 s/word (BBC 160–180 wpm).
- `max_hold_s = 7` for a single caption-like text block (Netflix). Longer holds are allowed for titles or persistent labels, but flag them for a "pause/hide" check if they exceed 5 s alongside other moving content (WCAG 2.2.2; see Section 6).
- For a "read twice" or comfort margin, the Brysbaert mean of 238 wpm ≈ 0.25 s/word is the *fastest* defensible assumption for silent reading of static text. Captions run at 160–180 wpm because viewers split attention. Motion-graphics text that animates in should start its reading clock only after the text is ≥90% legible (fully in, opacity ≥0.9), not at the first keyframe. That last point is my proposal, consistent with Netflix's "halfway through any fade" convention.
- Rule-of-thumb check: for a 6-word headline (≈35 characters), 35/17 ≈ **2.1 s** minimum hold. At 180 wpm, 6 words = 2.0 s. The rules agree.

**Line-length lint:** ≤42 characters per line (Netflix), or ≤32 for accessibility-first or educational output (DCMP). ≤2 lines per text block. Text block width ≤68% of a 16:9 frame (BBC, via secondary source).

**Gap/flicker lint:** when one text block replaces another, the gap must be either ≤2 frames or ≥0.5 s. Never 3–11 frames at 24 fps (Netflix). This avoids "flashing" text swaps.

**Contrast lint:** compute WCAG contrast on the rendered frame (text vs the background pixels sampled behind the glyphs, worst case over the hold). Error <4.5:1 for text under 24 px-equivalent and <3:1 for large text. Optionally, warn using APCA Lc 60 for body-like text and Lc 45 for headlines. Since 1.4.3 exempts "text in a picture with significant other visual content", explainer overlays should still meet it as best practice.

**Minimum type size (derived, no official source):** fitting 42 Netflix characters inside 68% of 1920 px gives ≈31 px per character advance. That corresponds to roughly a 55–62 px font at 1080p (≈5–6% of frame height), assuming a sans-serif average advance of ~0.5–0.55 em. So caption-like text below ~3.5–4% of frame height (≈40 px at 1080p) is likely too small on mobile. Treat this as a heuristic to be calibrated, not a standard. APCA's 14–24 px web minimums apply to ~0.5 m viewing of a desktop screen, not to a video frame.

### Gaps
- I could not access the BBC Subtitle Guidelines directly (fetch blocked), so its font-size rule (reportedly expressed relative to video height) and exact gap rule are unverified.
- I found no official standard for minimum on-screen text size in video (% of frame height or pt at 1080p). The FCC caption-quality rules were not reached (search budget exhausted).
- I found no source for motion-graphics rules of thumb such as "read it twice" or "0.3 s/word + 1 s" (search budget exhausted). The Netflix/BBC/DCMP numbers are the defensible substitute.
- Netflix's maximum characters per second for other languages, and children's rules beyond 17 cps, were not collected.

---

## 6. Accessibility motion rules: flashing, pause/stop/hide, reduced motion, vestibular triggers

### Takeaway
Flashing has hard, testable numbers: **no more than 3 general or red flashes in any 1 s window**, where a general flash is an opposing luminance change of ≥10% (WCAG relative luminance, darker state <0.80) or ≥20 cd/m² (ITU-R BT.1702, darker state <160 cd/m²). Small areas are exempt (≤0.006 sr ≈ 25% of a 10° field; 341×256 px at 1024×768). Moving or blinking content that starts automatically and lasts more than 5 s alongside other content needs pause/stop/hide (WCAG 2.2.2). Vestibular risk comes from large-scale motion, zoom, parallax, mismatched direction and large spinning content. No numeric thresholds exist for those, so the linter should implement them as reduced-motion variants and heuristics.

### Cited Findings
- [OFFICIAL] WCAG 2.2 SC 2.3.1 (Level A): pass if there are ≤3 general flashes and/or ≤3 red flashes in any 1 s period, *or* the flashing area is below threshold — [WCAG 2.2 Understanding 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html) (page updated 2025-09-17)
  - General flash: a pair of opposing changes in relative luminance of ≥10% of maximum (1.0), where the darker image's relative luminance is <0.80
  - Red flash (new definition in WCAG 2.2): any pair of opposing transitions involving a saturated red, where R/(R+G+B) ≥ 0.8 and the state difference is >0.2 in CIE 1976 UCS (Δu′v′ = √((u′₁−u′₂)²+(v′₁−v′₂)²))
  - Area: the combined concurrently flashing area must be ≤0.006 steradians within any 10° visual field (≈25% of the field). For 1024×768 this is approximated as a 341×256 px rectangle = 87,296 CSS px
  - Fine balanced patterns (white noise, checkerboards with squares <0.1° per side) are exempt
- [OFFICIAL] ITU-R BT.1702 (cited by WCAG): for SDR, and HDR with a darker state <160 cd/m², a general flash is a luminance change of ≥20 cd/m². For HDR with a darker state ≥160 cd/m², it is a Michelson contrast ≥1/17 — [WCAG 2.2 Understanding 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)
- [OFFICIAL] Current version: ITU-R **BT.1702-3 (11/2023)**, "Guidance for the reduction of photosensitive epileptic seizures caused by television". Superseded versions: -2 (10/2019), -1 (07/2018), -0 (02/2005) — [ITU-R BT.1702](https://www.itu.int/rec/R-REC-BT.1702/en)
- [OFFICIAL, UK broadcast] Ofcom guidance note on flashing images (ITC-derived):
  - A harmful flash is an opposing luminance change of ≥20 cd/m², and only counts when the darker image is <160 cd/m²
  - Regular patterns are restricted when stationary stripes cover >40% of the screen, or when changing, oscillating, flashing or contrast-reversing stripes cover >25%
  - The figures were obtained via search snippet; the PDF was not downloaded — [Ofcom gn_flash](https://www.ofcom.org.uk/__data/assets/pdf_file/0021/16248/gn_flash.pdf)
- [Draft] An earlier W3C WCAG 2.0 draft barred stationary stripes with >5 light-dark pairs covering >40% of a 355×268 px area. This was a draft rule, not in the final WCAG — [W3C mailing list, 2004](https://lists.w3.org/Archives/Public/w3c-wai-gl/2004JanMar/0306.html) (via search snippet)
- [OFFICIAL] WCAG 2.2 SC 2.2.2 Pause, Stop, Hide (Level A): moving, blinking or scrolling content that (1) starts automatically, (2) lasts **more than 5 seconds** and (3) is presented in parallel with other content needs a pause/stop/hide mechanism unless it is essential. Blinking usually occurs below 3 times per second, and anything faster also falls under the flash rules — [WCAG 2.2 Understanding 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)
- [OFFICIAL] WCAG 2.2 SC 2.3.3 Animation from Interactions (AAA): motion animation triggered by interaction can be disabled unless essential.
  - "Motion animation" means added steps that create an illusion of movement. Color, blur and opacity changes that don't alter perceived size, shape or position don't count
  - Named triggers: parallax scrolling, decorative horizontal motion during vertical scroll, and page-flip transitions
  - Techniques: C39 / SCR40 (`prefers-reduced-motion`)
  - No numeric thresholds — [WCAG 2.2 Understanding 2.3.3](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)
- [GUIDE] Val Head (A List Apart, 2015, updated 2020):
  - Vestibular triggers: large-scale motion such as full-screen wipes, 3D zoom transitions, parallax, scrolljacking, motion opposite to the scroll direction, uncontrollable auto-advancing carousels, and large spinning content (a small 3D rotation is probably fine)
  - Opacity, color and blur changes are "unlikely to be problematic"
  - No numeric thresholds are given — [A List Apart: Designing safer web animation](https://alistapart.com/article/designing-safer-web-animation-for-motion-sensitivity/)
- [OFFICIAL] Apple HIG: make motion optional; don't make it the only channel for information. For visionOS: avoid motion at the edges of the field of view, keep a stationary frame of reference, use fades instead of moving large objects, and avoid ~0.2 Hz sustained oscillation — [Apple HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [GUIDE] Fluent 2: provide a "no motion" setting, avoid flashes and jarring or sudden motion, and convey animated information through other means — [Fluent 2 Motion](https://fluent2.microsoft.design/motion). Carbon: provide reduced or static alternatives — [Carbon Motion](https://carbondesignsystem.com/elements/motion/overview/)

### Inferences
- **Flash lint (deterministic; WCAG 2.3.1 / BT.1702):** per frame, compute the relative-luminance map (sRGB → linear → Y). Over any sliding 1 s window (30 frames at 30 fps), count opposing transition pairs where ΔY ≥ 0.10 and min(Y) < 0.80, over a connected area larger than 25% of a 10° field. Error if there are more than 3 flashes (more than 6 opposing transitions). Repeat for saturated red (R/(R+G+B) ≥ 0.8 with Δu′v′ > 0.2). Mapping the 10° field to a video frame needs a viewing-distance assumption. A conservative proxy is 341×256 out of 1024×768 ≈ **11.1% of frame area** (derived), so a frame-scaled check would treat ≥~11% of the frame changing as "large". Also flag regular stripe patterns covering >25% (moving) or >40% (static) of the screen (Ofcom).
- **Hard limit on scene-wide luminance pulses:** full-frame white flashes, strobe-style beat-sync cuts or rapid black/white alternation faster than 3 per second are errors, regardless of aesthetic intent.
- **Pause/stop/hide:** in a linear video the player provides pause, so 2.2.2 mainly applies to *embedded loops* (e.g., a hero loop on a web page). The linter can flag loops longer than 5 s of motion intended for web embedding.
- **Reduced-motion variant:** every render should be able to emit a reduced-motion version. Replace translate/scale/zoom/parallax/camera moves with opacity crossfades, which per 2.3.3 do not count as motion animation.
  - Vestibular heuristic warnings: full-frame zooms (scale change >2× in <1 s), parallax with layer speed ratio >2:1, rotation of elements larger than ~25% of the frame, and camera moves exceeding the Section 4 pan limit. These are heuristic thresholds only; no source gives numbers.

### Gaps
- I could not open the Harding FPA test methodology or the current Ofcom web guidance page (403). Ofcom numbers come from a search snippet of the older PDF.
- I found no numeric vestibular thresholds (zoom rate, parallax ratio, rotation speed) in any official source. WCAG, Apple and Val Head are all qualitative, apart from Apple's visionOS 0.2 Hz oscillation note.
- The exact viewing-distance mapping of the 10° field for full-screen video is not specified by WCAG for video; the 11% proxy is derived.

---

## 7. Research on perceived quality of animation (easing preference, perceived duration, progress bars)

### Takeaway
Hard quantitative findings were mostly not retrievable. The citable conclusions are: linear motion reads as unnatural (NN/g), animate motion captures attention (Pratt et al. 2010), people perceive time non-linearly so progress or animation curves change perceived duration (Harrison et al. 2007, 2010), and Nielsen's 0.1 / 1 / 10 s perception limits. Numeric effect sizes (e.g., "% faster perceived") need the papers themselves.

### Cited Findings
- Harrison, Amento, Kuznetsov & Bell, "Rethinking the Progress Bar", UIST '07, pp. 115–118. An experiment classified progress behaviors (acceleration, deceleration, pauses) that perceptually speed up or slow down a process, because people don't perceive time linearly. No numbers on the project page — [Harrison: Progress Bars](https://www.chrisharrison.net/index.php/Research/ProgressBars)
- Harrison, Yeo & Hudson, "Faster Progress Bars: Manipulating Perceived Duration with Visual Augmentations", CHI '10, pp. 1545–1548. Head-to-head comparisons of visual styles against a solid bar. No numbers on the project page — [Harrison: Progress Bars 2](https://www.chrisharrison.net/index.php/Research/ProgressBars2)
- Pratt, Radulescu, Guo & Abrams (2010), "It's Alive! Animate motion captures visual attention", *Psychological Science* 21:1724–1730 (cited) — [NN/g](https://www.nngroup.com/articles/animation-duration/)
- Nielsen (1993): 0.1 s instantaneous, 1 s flow, 10 s attention — [NN/g](https://www.nngroup.com/articles/response-times-3-important-limits/)
- Linear motion is perceived as unnatural, and slow-start exits feel unresponsive — [NN/g](https://www.nngroup.com/articles/animation-duration/)
- Multiple-object tracking degrades with object count and speed (Holcombe 2023; Holcombe & Chen 2012/2013) — [Wikipedia: MOT](https://en.wikipedia.org/wiki/Multiple_object_tracking)

### Inferences
- For product explainers, "progress-like" animations (bars, counters, loaders) should use accelerating or ease-out-late curves rather than linear fills when the goal is perceived speed (Harrison 2007's direction of effect; magnitudes unverified).
- Perception thresholds give a linter a floor and a ceiling: the floor is any visible state change ≥100 ms (Nielsen 0.1 s, NN/g 100 ms feedback), and the ceiling is single transitions ≤1 s (Nielsen's flow limit; M3 extraLong4 = 1000 ms).

### Gaps
- Chang & Ungar (1993) could not be retrieved (ACM 403), so their principles and any measurements are unverified here.
- The numeric effect sizes from Harrison et al. 2007/2010 (e.g., the widely repeated claim that backwards-moving ribbing is perceived ~11% faster) could not be verified from primary text. Do not cite that number without checking the CHI '10 paper.
- I found no controlled studies on viewer preference among easing curves (e.g., M3 emphasized vs standard) with numeric outcomes, partly because the search budget ran out. Google's M3 Expressive research claims (e.g., user-study results behind "Expressive") were not reached.
