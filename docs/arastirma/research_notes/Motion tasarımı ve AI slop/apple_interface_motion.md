# Apple Interface-Level Motion: Principles and Numeric Parameters (springs, durations, easing, typography)

Research date: 2026-10-23. Scope: Apple HIG (Motion, Accessibility, Materials, Typography), WWDC18 803, WWDC23 10158, WWDC24 10145/10151, WWDC25 219/323, WWDC26 250/269, Apple API docs (SwiftUI, UIKit, Core Animation), plus clearly-labeled unofficial or reverse-engineered values (apple.com CSS as observed on 2026-10-23, community code, Apple Developer Forums).
Labels: **[OFFICIAL]** = Apple documentation, HIG or WWDC transcript. **[UNOFFICIAL]** = third-party, reverse-engineered, or observed in apple.com production CSS. **[DERIVED]** = my own arithmetic from official formulas. These are listed under Inferences.

---

## 1. What do Apple's HIG pages (Motion, Accessibility/Reduce Motion, Materials) say about motion?

### Takeaway
The HIG frames motion as **purposeful, brief, realistic, optional, and cancelable**. It gives almost no durations. The only numbers are 30–60 fps, 0.2 Hz (visionOS oscillation to avoid), and the 35% dimming layer for clear Liquid Glass. Reduce Motion means **tighter springs (less bounce), fades instead of x/y/z travel, no z-depth or blur-in/out animation, and gesture-tracked motion**.

### Cited Findings
**HIG › Motion** ([HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion); JSON mirror [here](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/motion.json))
- [OFFICIAL] Core rule: "Add motion purposefully, supporting the experience without overshadowing it." Gratuitous animation can distract people or cause physical discomfort. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Make motion optional.** Never use motion as the only carrier of important information. Supplement it with haptics or audio. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Use realistic motion** that follows people's gestures and expectations. Example: a view revealed by sliding down shouldn't be dismissed by sliding sideways. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Brief and precise feedback.** Brief animation feels lightweight and can convey information better than prominent animation. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Avoid motion on frequent interactions** in apps, because the system already adds subtle animations to standard elements. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Let people cancel motion.** Don't make people wait for an animation to finish, especially a repeated one. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] Animated SF Symbols are available from SF Symbols 5. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Frame rate:** a consistent **30 to 60 fps** "typically results in a smooth, visually appealing experience." — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **visionOS:**
  - Avoid motion at the edges of the field of view, and match the brightness of peripheral moving objects to their surroundings.
  - Make large objects more translucent or lower their contrast.
  - Relocate objects with a fade (fade out, move, fade in).
  - Avoid rotating the virtual world, and provide a stationary frame of reference.
  - Avoid sustained oscillation, **especially near 0.2 Hz**.
  — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **watchOS:** all layout and appearance animations have built-in easing at the start and end, and you can't turn it off or customize it. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] **Liquid Glass (intro text):** the material responds to direct touch with greater emphasis, and with a more subdued effect for trackpad input. — [HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion)
- [OFFICIAL] Motion page change log:
  - 2025-09-09: added Liquid Glass guidance
  - 2024-06-10: added game guidance
  - 2024-02-02: added visionOS peripheral-motion guidance
  - 2023-06-21: added visionOS guidance
  — [HIG Motion JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/motion.json)

**HIG › Accessibility (Reduce Motion and related)** ([HIG Accessibility JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/accessibility.json))
- [OFFICIAL] When Reduce Motion is on, the app should reduce automatic and repetitive animations. The listed practices are:
  - tighten animation springs to reduce bounce
  - track animations directly with people's gestures
  - avoid animating depth changes on the z-axis
  - replace x-, y- and z-axis transitions with fades
  - avoid animating into and out of blurs
  — [HIG Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
- [OFFICIAL] "Be cautious with fast-moving and blinking animations." Overuse can cause dizziness and, in some cases, epileptic episodes. The page gives **no numeric flash-rate threshold**. — [HIG Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
- [OFFICIAL] Respond to the **Dim Flashing Lights** setting during video playback. Don't autoplay audio or video without controls. Pause animated images when the Animated Images setting is off. — [HIG Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
- [OFFICIAL] visionOS: reduce the speed and intensity of animated objects, especially in peripheral vision, and be gentle with camera and video motion. — [HIG Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
- [OFFICIAL] Accessibility change log: 2025-03-07 "expanded and refined all guidance", 2025-06-09 Assistive Access additions. — [HIG Accessibility JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/accessibility.json)

**HIG › Materials (Liquid Glass)** ([HIG Materials JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/materials.json))
- [OFFICIAL] Liquid Glass is a functional layer for controls and navigation (tab bars, sidebars) floating above content.
  - "Use Liquid Glass effects sparingly."
  - Don't use it in the content layer.
  - Transient controls (sliders, toggles) take on the glass look only while activated.
  — [HIG Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
- [OFFICIAL] Two variants:
  - **Regular** blurs background content and adjusts its luminosity.
  - **Clear** is highly translucent, for use over media only. Add a **dark dimming layer of 35% opacity** when the content underneath is bright.
  — [HIG Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
- [OFFICIAL] Materials change log: added 2025-06-09, updated 2025-09-09. — [HIG Materials JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/materials.json)

### Inferences
- Linter rules that follow directly:
  - (a) Every scene needs a **Reduce Motion variant**: bounce → 0, translate/scale/z/blur transitions → cross-fade.
  - (b) Never encode meaning only in motion. Pair it with text, a label or sound.
  - (c) Flag sustained loops or oscillations that occupy large screen areas. The HIG's 0.2 Hz (5 s period) warning is visionOS-specific, but it is a reasonable "comfort" guardrail for full-frame video loops.
- "Let people cancel / don't make people wait" has no direct equivalent in linear video. The closest translation for product films: avoid long, blocking intro animations before information appears, and keep transitions short relative to the content's hold time.
- The HIG is deliberately qualitative. Numeric tokens must come from the API defaults (Q3–Q4), not from the HIG.

### Gaps
- The HIG Motion page contains **no recommended durations, curves or spring values**. I confirmed this in the full JSON.
- No Apple page gives a numeric flashing threshold. The WCAG "3 flashes/second" rule is not Apple guidance and was not verified here.

---

## 2. WWDC18 "Designing Fluid Interfaces" (session 803): principles, spring parameters, projection

### Takeaway
Apple's fluid-motion doctrine has four parts:
- **instant response, with interruptibility and redirection always available**
- **behavior over fixed animation** (springs, momentum, projection, rubber-banding)
- springs described in designer terms as **damping + response** instead of duration
- **100% damping as the default**, with about **80%** only when the gesture carries momentum

### Cited Findings
Source for all items: transcript at [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/). Presenters: Chan Karunamuni, Nathan de Vries, Marcos Alonso.
- [OFFICIAL] "Everything needs to respond instantly." Look for delays everywhere, including timers and latencies that creep in. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Redirection and interruption:** gestures should be fully redirectable mid-flight. Thought and gesture happen in parallel, and users layer gestures on top of each other. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Pause detection uses an acceleration spike, not a velocity-threshold timer.** The faster you stop, the faster the system detects it. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Spatial consistency:** elements leave and re-enter along symmetric paths. **Hinting:** objects grow from the initial state toward the final state, as Control Center modules do. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Lightweight input, amplified output:** a short gesture builds an inertial profile (position, velocity, force) and the system amplifies it, as in scrolling and swipe-home. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Rubber-banding:** soft boundaries signal that an edge was reached. Hand-offs use smooth curves, not hard stops. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] "It's not just about framerate. It's what's in the frames." Motion blur and motion stretching add per-frame information (the app-launch icon stretches). Fast motion strobes at **30 fps** and stays smooth at **60 fps**. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Behavior over animation:** motion is a continuing conversation, not a prescribed curve. Photos uses less "mass" and the app switcher uses more. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Seamless motion:** position curves stay unbroken with no sudden direction changes. Scrolling coasts to an "imperceptible stop" with consistent friction. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Spring vocabulary:**
  - Avoid "duration" for elastic behaviors, because the spring is always moving.
  - Use **damping** (overshoot control) and **response** (how quickly the value reaches the target).
  - The technical equivalents are damping ratio and frequency response.
  - **100% damping = no overshoot. 0% = oscillates indefinitely.**
  — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Recommended values:**
  - Start with **100% damping (no overshoot)** for most UI.
  - The Music now-playing **swipe-to-dismiss uses ~80% damping**, because the gesture carries momentum.
  - **Tap-to-present uses 100%**, because there is no momentum.
  — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Bounce must be purposeful:** overshoot fits gestures with momentum, and without it momentum can feel "broken or unsatisfying." Bounce can also hint at hidden functionality, such as the Flashlight button. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Projection:** use velocity plus a deceleration rate (`UIScrollView.DecelerationRate`) to predict where content would land. Retarget to the nearest valid endpoint from that projected position, not the current one. Projection also applies to scale and rotation. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] **Gesture numbers:**
  - Swipe hysteresis is "usually **10 points** in iOS."
  - Double-tap detection delays single taps by about **half a second**, so prefer parallel detection.
  - Tap: highlight on touch-down, confirm on touch-up, with an extra hit margin.
  — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [OFFICIAL] Teaching: pair static animations with dynamic behaviors (Safari close-tab). Use explanations sparingly. — [WWDC18 803](https://developer.apple.com/videos/play/wwdc2018/803/)
- [UNOFFICIAL, third-party re-implementation by Nathan Gitter, not an Apple presenter] Projection function:
  - `project(v, r) = (v / 1000) * r / (1 - r)`, with `r = UIScrollView.DecelerationRate.normal.rawValue`
  - Spring conversion: `stiffness = (2π / response)²`, `damping = 4π · dampingRatio / response`, `mass = 1`
  — [fluid-interfaces Pip.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Pip.swift); [Spring.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Spring.swift)
- [UNOFFICIAL] Demo values in the same repo:
  - PiP fling: damping **1.0**, response **0.4**
  - Momentum release: damping **0.8**, response **0.3**, relative initial velocity capped at **30**
  - Rubber-band drag: `offset^0.7`, then release with damping **0.6**, response **0.3**
  - Spring demo sliders: damping 0.1–1, response 0.1–2
  — [Momentum.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Momentum.swift); [Rubberbanding.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Rubberbanding.swift); [Spring.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Spring.swift)

### Inferences
- Translating to a video "motion grammar":
  - **Hinting** becomes small anticipation (the object grows toward its destination).
  - **Spatial consistency** means exits retrace entry paths.
  - **Momentum** means overshoot only on "thrown" or energetic moves. Everything else is critically damped.
  - **Seamless motion** means a linter should flag **velocity discontinuities** (C¹ breaks) at keyframe boundaries and reversals without deceleration.
- "What's in the frames" justifies **motion blur proportional to velocity** when rendering 30 fps video. At 60 fps, blur matters less.
- [DERIVED] Projection: with any r near 1, the projected distance ≈ v·r/(1000·(1−r)). This becomes an "end-of-throw" distance rule for simulated swipes in product demos.

### Gaps
- The 803 transcript gives **no numeric response values** for specific system interactions, only damping percentages (100%, 80%).
- The raw values of `UIScrollView.DecelerationRate.normal` and `.fast` are **not stated** on Apple's doc page ([normal](https://developer.apple.com/documentation/uikit/uiscrollview/decelerationrate-swift.struct/normal.md)). Community figures (~0.998 and ~0.99) were not verified in this session.
- The widely-cited UIScrollView rubber-band constant (0.55) was not verified, because the web-search budget ran out. Gitter's `pow(x, 0.7)` is a different, unofficial approximation.
- Nathan Gitter's Medium article "Building Fluid Interfaces" returned HTTP 403. Only his GitHub code was read.

---

## 3. WWDC23 "Animate with springs" (10158) and the SwiftUI spring model: duration + bounce, presets, conversions

### Takeaway
Since iOS 17, Apple's canonical spring is **(perceptual duration, bounce)**:
- bounce 0 = critically damped and the recommended default
- **0.15 = small bounce, 0.3 = noticeable**, and **>0.4 is "too exaggerated" for UI**

The presets all default to **0.5 s**: `.smooth` (bounce 0), `.snappy` (0.15) and `.bouncy` (0.3). The physics is exactly mass = 1, stiffness = (2π/duration)², damping = (1−bounce)·4π/duration, so **dampingRatio = 1 − bounce** and **response ≡ duration**.

### Cited Findings
- [OFFICIAL] A spring has two parameters: `duration` (perceptual, in seconds) and `bounce` (−1…1, shown as −100%…100%).
  - Bounce > 0 = bouncy (underdamped).
  - Bounce = 0 = smooth (critically damped).
  - Bounce < 0 = "flattened" (overdamped).
  - Bounce 100% = undamped, and its duration equals the oscillation period.
  — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] Guidance:
  - bounce **0** gives a smooth change and is the **default and "the most versatile"**
  - **~0.15** gives a small bounce with a brisker tail
  - **0.3** is noticeably bouncy
  - values **above ~0.4** "may feel too exaggerated for a UI element"
  — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] Conversion formulas, as shown in the session and verified against the doc examples below:
  - `mass = 1`
  - `stiffness = (2π ÷ duration)²`
  - `damping = (1 − bounce) × 4π ÷ duration` when bounce ≥ 0
  - `damping = 4π ÷ (duration × (1 + bounce))` when bounce < 0

  Caveat: the fetched transcript summary garbled the bounce ≥ 0 formula. The form above is confirmed numerically by Apple's own documented examples:
  - `Spring(duration: 0.5, bounce: 0.3)` → (mass 1.0, stiffness **157.9**, damping **17.6**)
  - `Spring(mass: 1, stiffness: 100, damping: 10)` → (duration **0.63**, bounce **0.5**)
  — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/); [SwiftUI Spring](https://developer.apple.com/documentation/swiftui/spring)
- [OFFICIAL] **Perceptual vs settling duration:**
  - The settling duration ("finished enough to remove") is unpredictable, so don't wait on it for user-facing changes.
  - The perceptual `duration` stays stable as other parameters change.
  - SwiftUI completion handlers use the perceptual duration.
  — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] Docs on `duration`: it "is approximately equal to the settling duration, but for very bouncy springs" it is the oscillation period. — [Animation.spring(duration:bounce:blendDuration:)](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/spring(duration:bounce:blendduration:).json)
- [OFFICIAL] **Velocity:** springs accept any initial velocity, SwiftUI tracks gesture velocity automatically, and on retarget the spring carries its current velocity toward the new target. — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] Presets are "based on spring values used in iOS". SwiftUI now uses springs as the default for `withAnimation`. — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] The same model across frameworks: `.spring(duration: 0.6, bounce: 0.2)` (SwiftUI), `UIView.animate(duration: 0.6, bounce: 0.2)` (UIKit), `CASpringAnimation(perceptualDuration: 0.6, bounce: 0.2)` (Core Animation), `Spring(duration:bounce:)` (model). — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)
- [OFFICIAL] **Exact preset defaults (API declarations):**
  - `smooth(duration: 0.5, extraBounce: 0.0)`, base bounce **0** — [smooth](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/smooth(duration:extrabounce:).json)
  - `snappy(duration: 0.5, extraBounce: 0.0)`, base bounce **0.15** — [snappy](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/snappy(duration:extrabounce:).json)
  - `bouncy(duration: 0.5, extraBounce: 0.0)`, base bounce **0.3** — [bouncy](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/bouncy(duration:extrabounce:).json)
  - `spring(duration: 0.5, bounce: 0.0, blendDuration: 0)` — [spring(duration:bounce:)](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/spring(duration:bounce:blendduration:).json)
  - `spring(response: 0.5, dampingFraction: 0.825, blendDuration: 0)` — [spring(response:dampingFraction:)](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/spring(response:dampingfraction:blendduration:).json)
  - `interactiveSpring(response: 0.15, dampingFraction: 0.86, blendDuration: 0.25)` — [interactiveSpring](https://developer.apple.com/tutorials/data/documentation/swiftui/animation/interactivespring(response:dampingfraction:blendduration:).json)
  - **`Animation.default` = spring with response 0.55, dampingFraction 1.0, blendDuration 0.0.** Before iOS 17, macOS 14, tvOS 17 and watchOS 10, it was `easeInOut`. — [Animation.default](https://developer.apple.com/documentation/swiftui/animation/default.md)
- [OFFICIAL] `Spring` properties: `response` is "an approximate duration in seconds", and `dampingRatio` is a fraction of critical damping. Initializers include `init(response:dampingRatio:)`, `init(mass:stiffness:damping:allowOverDamping:)` and `init(settlingDuration:dampingRatio:epsilon:)`. — [SwiftUI Spring](https://developer.apple.com/documentation/swiftui/spring)
- [OFFICIAL] Session code examples: `.spring(duration: 0.5)` (no bounce), `.spring(duration: 0.5, bounce: 0.15)` (small bounce), `.spring(duration: 0.5, bounce: 0.3)` (large bounce), `.snappy(duration: 0.4)`, `.snappy(extraBounce: 0.1)`. — [WWDC23 10158](https://developer.apple.com/videos/play/wwdc2023/10158/)

### Inferences
- [DERIVED] From the formulas: **dampingRatio ζ = 1 − bounce** (bounce ≥ 0) and **ζ = 1/(1 + bounce)** (bounce < 0). Response equals duration when mass = 1, so `spring(response:dampingFraction:)` and `spring(duration:bounce:)` are the same spring with bounce = 1 − dampingFraction.
- [DERIVED] Computed spring table (mass = 1). Overshoot is for a unit step from rest, = exp(−ζπ/√(1−ζ²)).

| Token (source) | duration/response s | bounce | ζ | stiffness k | damping c | ~overshoot |
|---|---|---|---|---|---|---|
| `.smooth` default | 0.50 | 0.00 | 1.00 | 157.9 | 25.13 | 0% |
| `.snappy` default | 0.50 | 0.15 | 0.85 | 157.9 | 21.36 | ~0.6% |
| `.bouncy` default | 0.50 | 0.30 | 0.70 | 157.9 | 17.59 | ~4.6% |
| `Animation.default` (iOS 17+) | 0.55 | 0.00 | 1.00 | 130.5 | 22.85 | 0% |
| `.spring(response:dampingFraction:)` default | 0.50 | 0.175 | 0.825 | 157.9 | 20.73 | ~1.0% |
| `.interactiveSpring` default | 0.15 | 0.14 | 0.86 | 1754.6 | 72.05 | ~0.5% |
| WWDC18 "momentum" (80% damping) | n/a | 0.20 | 0.80 | depends on response | | ~1.5% |
| CASpringAnimation default and Remotion default (m1, k100, c10) | 0.63 | 0.50 | 0.50 | 100 | 10 | ~16.3% |

- **Important for aurmotion (Remotion):** Remotion's `spring()` defaults are **mass 1, damping 10, stiffness 100** ([Remotion spring docs](https://www.remotion.dev/docs/spring)). That is the same as CASpringAnimation's defaults ([stiffness](https://developer.apple.com/documentation/quartzcore/caspringanimation/stiffness.md), [damping](https://developer.apple.com/documentation/quartzcore/caspringanimation/damping.md), [mass](https://developer.apple.com/documentation/quartzcore/caspringanimation/mass.md)), which equal **bounce 0.5**. That is above Apple's "too exaggerated" limit of 0.4. **The default Remotion spring is not Apple-like.**
  - Apple-like configs: `{mass:1, stiffness:157.9, damping:25.13}` (smooth 0.5 s), `{…damping:21.36}` (snappy), `{…damping:17.59}` (bouncy).
  - For a duration T: `stiffness = (2π/T)²`, `damping = (1−b)·4π/T`.
  - Remotion's `durationInFrames` *stretches* the curve ([Remotion spring docs](https://www.remotion.dev/docs/spring)), so prefer the physical config to keep Apple's perceptual timing. This assumes Remotion integrates in seconds (frame/fps), which I did not verify.
- Linter thresholds this suggests:
  - **bounce ∈ [0, 0.3]** for UI-like elements
  - **warn at > 0.3, error at > 0.4**
  - bounce > 0 only when the motion is "momentum-carrying" (WWDC18)
  - default **bounce = 0, duration 0.5 s** (0.55 s for `default`)
  - interactive or gesture-follow segments ≈ 0.15 s response
  - Reduce Motion variant: bounce → 0 (HIG Accessibility, Q1)

### Gaps
- Apple does not publish the threshold or epsilon it uses to compute `settlingDuration`. The `init(settlingDuration:dampingRatio:epsilon:)` signature exists, but no default epsilon value was found.
- The exact system springs behind "presets based on iOS values" (for example, the navigation push or sheet springs) are not published.

---

## 4. Older and lower-level defaults: SwiftUI pre-iOS 17, UIKit springs, CAMediaTimingFunction curves, keyboard curve

### Takeaway
Core Animation's default curve is **cubic-bezier(0.25, 0.1, 0.25, 1.0)**, which Apple says matches "most system animations" and which is identical to CSS `ease`. The named curves are easeIn (0.42,0,1,1), easeOut (0,0,0.58,1) and easeInEaseOut (0.42,0,0.58,1). CASpringAnimation defaults to m 1, k 100, c 10. UIKit's spring API uses a damping ratio (1 = no oscillation) and a velocity normalized to total distance per second. The keyboard and system curve is an undocumented spring. Community reverse-engineering puts it at **m 3, k 1000, c 500** (heavily overdamped).

### Cited Findings
- [OFFICIAL] `kCAMediaTimingFunctionDefault`: "The system default timing function." Use it so that animation timing matches most system animations. Control points: **(0.25, 0.1) and (0.25, 1.0)**. — [CAMediaTimingFunctionName.default](https://developer.apple.com/documentation/quartzcore/camediatimingfunctionname/default.md)
- [OFFICIAL] `easeIn` = **(0.42, 0.0), (1.0, 1.0)** — [easeIn](https://developer.apple.com/documentation/quartzcore/camediatimingfunctionname/easein.md)
- [OFFICIAL] `easeOut` = **(0.0, 0.0), (0.58, 1.0)** — [easeOut](https://developer.apple.com/documentation/quartzcore/camediatimingfunctionname/easeout.md)
- [OFFICIAL] `easeInEaseOut` = **(0.42, 0.0), (0.58, 1.0)** — [easeInEaseOut](https://developer.apple.com/documentation/quartzcore/camediatimingfunctionname/easeineaseout.md)
- [OFFICIAL] `CAAnimation.timingFunction` defaults to nil, which means linear pacing. — [CAAnimation.timingFunction](https://developer.apple.com/documentation/quartzcore/caanimation/timingfunction.md)
- [UNOFFICIAL, consistent with the above] SwiftUI's easing presets use the same control points: easeIn (0.42,0)/(1,1), easeOut (0,0)/(0.58,1), easeInOut (0.42,0)/(0.58,1). Natalia Panferova, 4 June 2026. — [Nil Coalescing: SwiftUI animation timing](https://nilcoalescing.com/blog/AnimationTimingInSwiftUI)
- [OFFICIAL] CASpringAnimation defaults:
  - **mass 1** ("default mass is 1")
  - **stiffness 100**
  - **damping 10**
  - `init(perceptualDuration:bounce:)` added alongside `bounce` and `perceptualDuration` properties
  — [mass](https://developer.apple.com/documentation/quartzcore/caspringanimation/mass.md); [stiffness](https://developer.apple.com/documentation/quartzcore/caspringanimation/stiffness.md); [damping](https://developer.apple.com/documentation/quartzcore/caspringanimation/damping.md); [CASpringAnimation](https://developer.apple.com/tutorials/data/documentation/quartzcore/caspringanimation.json)
- [OFFICIAL] `UIView.animate(withDuration:delay:usingSpringWithDamping:initialSpringVelocity:…)` (iOS 7+):
  - dampingRatio **1** gives smooth deceleration "without oscillation", and values nearer 0 oscillate more.
  - Velocity **1** = the total animation distance traversed in one second. Example: 200 pt distance and a 100 pt/s view gives **0.5**.
  — [UIView.animate spring](https://developer.apple.com/documentation/uikit/uiview/animate(withduration:delay:usingspringwithdamping:initialspringvelocity:options:animations:completion:).md)
- [OFFICIAL] `UISpringTimingParameters` computes the damping ratio as **damping / (2·√(stiffness·mass))**. It now also offers `init(duration:bounce:)` and `init(duration:bounce:initialVelocity:)`. — [init(mass:stiffness:damping:initialVelocity:)](https://developer.apple.com/documentation/uikit/uispringtimingparameters/init(mass:stiffness:damping:initialvelocity:).md); [UISpringTimingParameters](https://developer.apple.com/documentation/uikit/uispringtimingparameters.md)
- [OFFICIAL] SwiftUI `Animation.default` was `easeInOut` before iOS 17 and is now a spring (response 0.55, ζ 1.0). — [Animation.default](https://developer.apple.com/documentation/swiftui/animation/default.md)
- [UNOFFICIAL] The keyboard animation uses undocumented `UIViewAnimationCurve` raw value **7**, as noted in a source comment: "UIViewAnimationCurve doesn't expose the keyboard animation used (curveValue = 7)". — [Mozilla Focus iOS KeyboardHelper.swift](https://asuth.searchfox.org/mozilla-mobile/source/firefox-ios/focus-ios/Blockzilla/Utilities/KeyboardHelper.swift)
- [UNOFFICIAL, reverse-engineered] By printing the CAAnimations, a forum user found the keyboard curve is a **CASpringAnimation with damping 500, stiffness 1000, mass 3, duration 0.5**. With curve 7, UIView ignores the passed duration. An older approximation from a different user was a bezier **(0.38, 0.7, 0.125, 1.0)** with doubled duration. — [Apple Developer Forums thread 48088](https://developer.apple.com/forums/thread/48088)

### Inferences
- [DERIVED] Keyboard spring (m 3, k 1000, c 500):
  - normalized to m 1: k ≈ 333, c ≈ 167
  - ω ≈ 18.26 rad/s, so the "duration" 2π/ω ≈ **0.344 s**
  - **ζ ≈ 4.56** (heavily overdamped), equivalent to Apple bounce ≈ **−0.78**

  The iOS "system feel" is therefore a fast start with a long, soft, no-overshoot tail, not a symmetric ease-in-out. This rests on community data.
- [DERIVED] The CA default curve (0.25,0.1,0.25,1) is identical to CSS `ease`. Web or Remotion reproductions of "classic iOS" timing can use `Easing.bezier(0.25, 0.1, 0.25, 1)`.
- For a video token system, use **springs as primary** (iOS 17+ default) and the **CA default bezier as the fallback** for property tweens that can't be springs (color, opacity).

### Gaps
- The `CATransaction` default duration (widely cited as 0.25 s) is **not stated** on the [CATransaction](https://developer.apple.com/documentation/quartzcore/catransaction.md) or [animationDuration()](https://developer.apple.com/documentation/quartzcore/catransaction/animationduration().md) doc pages fetched.
- **Unverified:** that `.spring()`'s default response was 0.55 on iOS 13–16. The current docs show 0.5 and 0.825. My search budget ran out before I could find a primary source for the older signature.
- No Apple source publishes UINavigationController push/pop, modal sheet, or keyboard durations or springs.

---

## 5. Later WWDC motion guidance (2024–2026): zoom transitions, SwiftUI animations in UIKit, text effects, Liquid Glass motion

### Takeaway
- **2024:** interruptible **zoom transitions** (iOS 18) and **SwiftUI `Animation` values driving UIKit/AppKit**, with automatic velocity hand-off.
- **2025 (Liquid Glass):** motion becomes material behavior. Glass **flexes, energizes with light, morphs between controls, and materializes by modulating lensing instead of fading**. Reduce Motion disables its elastic properties.
- **2026:** Liquid Glass is mandatory in SwiftUI, and the design talk restates "responsive, fluid, immediate" animation as *craft*.
- Apple has published **no numeric parameters for Liquid Glass motion**.

### Cited Findings
**WWDC24 "Enhance your UI animations and transitions" (10145)**
- [OFFICIAL] The new **zoom transition** (iOS 18) morphs the tapped cell into the incoming view and is "continuously interactive". Use it when a large cell opens to detail. — [WWDC24 10145](https://developer.apple.com/videos/play/wwdc2024/10145/)
- [OFFICIAL] An interrupted push is never cancelled; it is converted into a pop. "Be ready for a new transition to start at any time." — [WWDC24 10145](https://developer.apple.com/videos/play/wwdc2024/10145/)
- [OFFICIAL] UIKit and AppKit can animate with SwiftUI `Animation` values, for example `UIView.animate(.spring(duration: 0.5))`. Velocity hand-off works by using `.interactiveSpring` on each drag event and `.spring` on release, with no manual initial-velocity math. Demo animations were shown at half speed. — [WWDC24 10145](https://developer.apple.com/videos/play/wwdc2024/10145/)

**WWDC24 "Create custom visual effects with SwiftUI" (10151): directly relevant to animated headline text**
- [OFFICIAL] Text transition (`TextRenderer`) values:
  - total **0.9 s** ("0.9 seconds feels like a good duration")
  - per-element **0.4 s**
  - per-element spring `.snappy(duration: elementDuration − 0.05, extraBounce: 0.4)`
  - per-glyph opacity = easeIn(1.4 × progress)
  - **blur from glyph height/16 → 0**
  - **y-offset springs from −descent → 0**
  - non-emphasized text fades over **0.2 s** easeIn
  - `.disablesSubpixelQuantization` prevents jitter while the spring settles
  — [WWDC24 10151](https://developer.apple.com/videos/play/wwdc2024/10151/)
- [OFFICIAL] Restraint lesson: animating every glyph felt "a little same-y". The presenter "dial[ed] it back" to animate only the **emphasized words**. "Visual effects should be pleasant to use well after the novelty has worn off." — [WWDC24 10151](https://developer.apple.com/videos/play/wwdc2024/10151/)
- [OFFICIAL] Other example values:
  - push feedback: keyframes scale **0.95** (0.2 s, `.snappy`) → **1.0** (0.2 s, `.bouncy`)
  - Twirl transition: scale 0.5, blur radius 10, opacity 0, rotation ±360°, brightness flash 1
  - ripple shader: amplitude 12, frequency 15, decay 8, speed 1200
  - scroll-transition rotation `phase.value * 2.5`°, y-offset 8, parallax `phase.value * −250`
  — [WWDC24 10151](https://developer.apple.com/videos/play/wwdc2024/10151/)

**WWDC25 "Meet Liquid Glass" (219)**
- [OFFICIAL] On interaction, glass responds by "instantly flexing and energizing with light", with "gel-like flexibility". The material illuminates from within, and the glow spreads to nearby glass. — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] "Liquid Glass dynamically morphs between the controls in each context."
  - Menus: the bubble "pops open" in place.
  - Larger glass casts deeper shadows and stronger lensing.
  — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] **Materialization:** "Instead of fading", objects materialize by gradually modulating light bending and lensing. — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] "In some cases, the lighting responds to device motion." Specular highlights move around the silhouette, for example on lock and unlock. — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] Scroll edge effect: content dissolves under the glass, with subtle dimming over dark content and a "hard" uniform style for dense UIs. Glass recedes when a window loses focus. — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] **Accessibility:**
  - Reduce Motion "decreases the intensity of some effects and disables any elastic properties".
  - Reduce Transparency makes glass frostier.
  - Increase Contrast makes it black or white with a border.
  — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)
- [OFFICIAL] The transcript gives **no numeric motion values** (durations, springs, opacities). — [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/)

**WWDC25 "Build a SwiftUI app with the new design" (323)**
- [OFFICIAL] `.glassEffect(.regular.interactive())` makes glass react by "scaling, bouncing, and shimmering", matching toolbar buttons and sliders. — [WWDC25 323](https://developer.apple.com/videos/play/wwdc2025/323/)
- [OFFICIAL] `GlassEffectContainer` plus `glassEffectID(_:in:)` gives "fluid morphing", and elements are "re-absorbed" on collapse. Glass cannot sample other glass. — [WWDC25 323](https://developer.apple.com/videos/play/wwdc2025/323/)
- [OFFICIAL] Other behaviors:
  - The tab bar minimizes on scroll (`.tabBarMinimizeBehavior(.onScrollDown)`).
  - Sheets morph out of their presenting buttons via `.navigationTransition(.zoom(...))`.
  - Toggles, segmented pickers and sliders transform into glass during interaction.
  - Partial sheets become opaque as they reach full height.
  — [WWDC25 323](https://developer.apple.com/videos/play/wwdc2025/323/)

**WWDC26 (June 2026)**
- [OFFICIAL] "Principles of great design" (250), under **Craft**: "Responsive animations that feel fluid and provide immediate, natural feedback." Delight is not "adding confetti". "Every element should earn its place." The talk contains no numeric motion values. — [WWDC26 250](https://developer.apple.com/videos/play/wwdc2026/250/)
- [OFFICIAL] "What's new in SwiftUI" (269):
  - Custom elements can be marked interactive so they respond more fluidly.
  - Inactive iPad windows dim (example opacity **0.5**).
  - `toolbarMinimizeBehavior(.onScrollDown, for: .navigationBar)`.
  - The system animates drag-reorder automatically.
  — [WWDC26 269](https://developer.apple.com/videos/play/wwdc2026/269/)
- [UNOFFICIAL, secondary] A viewing guide (15 June 2026) says "Liquid Glass is now mandatory" in SwiftUI (269). It also lists "Create UI prototypes using agents in Xcode" (227), which suggests having an agent build an animation tuning panel. — [Use Your Loaf WWDC26 guide](https://useyourloaf.com/blog/wwdc-2026-viewing-guide/)

### Inferences
- The Liquid Glass motion vocabulary translates into aurmotion primitives:
  - **morph** (shared-element shape interpolation between containers) instead of cut or cross-fade
  - **materialize** (animate blur, refraction or lens strength from 0) instead of opacity fades for glass UI
  - **press = scale-down plus a light bloom**, approximated by the 0.95 → 1.0 keyframes from 10151
  - **specular highlight drift** tied to a simulated "device tilt"
- Under Reduce Motion, keep the morphs and drop the elastic overshoot (219).
- The 10151 text recipe is the closest Apple-official template for kinetic headlines. Use a ~0.9 s total, ~0.4 s per element, blur-to-sharp starting at height/16, a small rise from the descent, and animate only the emphasized words.

### Gaps
- Apple has published **no** durations, springs or curves for Liquid Glass morphing, materialization or flex.
- The claim that WWDC26 / iOS 27 added `NavigationTransition.crossFade` came only from a search-result summary. It is unverified, with no source URL captured.
- The Meet with Apple session "SwiftUI in motion" (Feb 2026, [index](https://nonstrict.eu/wwdcindex/meet-with-apple/272/)) was found but not reviewed.

---

## 6. SF Pro typography: Text vs Display optical sizes, threshold, tracking, weights, large animated headlines

### Takeaway
- **Historically:** SF Text was used below 20 pt and SF Display at 20 pt and above.
- **Since 2020 (variable SF Pro):** the design transitions continuously from Text to Display **between 17 and 28 pt** (dynamic optical sizes), and tracking is size-specific.
- The current HIG tracking table runs from +41/1000 em at 6 pt, through about −23 to −26 at 17–20 pt, to about +8 at 48 pt and **0 at ≥80 pt**.
- Apple's own marketing web uses **SF Pro Display Semibold (600)** for headlines, with **negative tracking at ≥48 px (−0.015em at 80–96 px)**. Treat this as observed, unofficial data.

### Cited Findings
- [OFFICIAL] "SF Text for small sizes below 20 points and SF Display for 20 points and above" was the original 2015 split. With variable SF Pro there is "no hard break around 20 points anymore", and the design transitions between **17 and 28 pt**. — [WWDC20 10175 "The details of UI typography"](https://developer.apple.com/videos/play/wwdc2020/10175/)
- [OFFICIAL] Tracking must be size-specific. Apply the new tracking values between 17 and 28 pt. Tight tracking is used automatically to fit truncated strings (`allowsTightening`). Kerning normally shouldn't be modified. — [WWDC20 10175](https://developer.apple.com/videos/play/wwdc2020/10175/)
- [OFFICIAL] Leading: tight leading = **−2 pt** and loose = **+2 pt** on iOS/macOS (±1 pt on watchOS). Body 17 pt has 22 pt line height, giving 20 (tight) or 24 (loose). — [WWDC20 10175](https://developer.apple.com/videos/play/wwdc2020/10175/)
- [OFFICIAL] The HIG says system fonts support **dynamic optical sizes**, which merge Text and Display into one continuous design. Discrete optical sizes are needed only in tools without variable-font support. — [HIG Typography](https://developer.apple.com/design/human-interface-guidelines/typography)
- [OFFICIAL] Default and minimum text sizes:

  | Platform | Default | Minimum |
  |---|---|---|
  | iOS / iPadOS | 17 pt | 11 pt |
  | macOS | 13 pt | 10 pt |
  | tvOS | 29 pt | 23 pt |
  | visionOS | 17 pt | 12 pt |
  | watchOS | 16 pt | 12 pt |

  — [HIG Typography](https://developer.apple.com/design/human-interface-guidelines/typography)
- [OFFICIAL] Weights: prefer Regular, Medium, Semibold or Bold. **Avoid Ultralight, Thin and Light**, especially at small sizes. — [HIG Typography](https://developer.apple.com/design/human-interface-guidelines/typography)
- [OFFICIAL] iOS Dynamic Type at the Large (default) size, as size / leading in pt:

  | Style | Size / leading | Notes |
  |---|---|---|
  | Large Title | 34 / 41 | |
  | Title 1 | 28 / 34 | emphasized = Bold |
  | Title 2 | 22 / 28 | |
  | Title 3 | 20 / 25 | |
  | Headline | 17 / 22 | Semibold |
  | Body | 17 / 22 | |
  | Callout | 16 / 21 | |
  | Subhead | 15 / 20 | |
  | Footnote | 13 / 18 | |
  | Caption 1 | 12 / 16 | |
  | Caption 2 | 11 / 13 | |

  Emphasized weights were added on 2025-12-16. — [HIG Typography JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/typography.json)
- [OFFICIAL] The **SF Pro tracking table** (iOS, iPadOS, visionOS), as size pt → tracking in 1/1000 em (tracking in pt):
  - **6 → +41 (+0.24)**, 8 → +26, 10 → +12, **12 → 0**, 13 → −6, 15 → −16
  - **17 → −26 (−0.43)**, **20 → −23 (−0.45)**, 22 → −12, 23 → −4
  - **24 → +3**, **28 → +14 (+0.38)**, 30 → +14, **34 → +12 (+0.40)**, 36 → +10, 40 → +10
  - **48 → +8 (+0.35)**, 56 → +6, 60 → +4, 64 → +4, **72 → +2 (+0.14)**, 76 → +1
  - **80–96 → 0**

  Point sizes assume 144 ppi (@2x) and 216 ppi (@3x). — [HIG Typography JSON](https://developer.apple.com/tutorials/data/design/human-interface-guidelines/typography.json)
- [OFFICIAL] CSS generic names are `system-ui`, `ui-rounded`, `ui-serif` and `ui-monospace`. `-apple-system` is the older form. — [WWDC20 10175](https://developer.apple.com/videos/play/wwdc2020/10175/)
- [UNOFFICIAL, observed in apple.com production CSS on 2026-10-23] Marketing type scale, from the iPhone, MacBook Pro and AirPods Pro overview CSS and the homepage CSS:

  | Size (px) | Weight | Tracking (em) | Line height | Face |
  |---|---|---|---|---|
  | 96 | 600 | −0.015 | 1.0416 | Display |
  | 80 | 600 | −0.015 | 1.05 | Display |
  | 72 | 600 | −0.012 | | Display |
  | 64 | 600 | −0.009 | 1.0625 | Display |
  | 56 | 600 | −0.005 | 1.0714 | Display |
  | 48 | 600 | −0.003 (homepage: −0.002) | 1.0835 | Display |
  | 40 | 600 | 0 | 1.1 | Display |
  | 32 | 600 | +0.004 (homepage: +0.002) | 1.125 | Display |
  | 28 | 600 | +0.007 | 1.1428 | Display |
  | 24 | 600 | +0.009 | 1.1667 | Display |
  | 21 | 600 | +0.011 | 1.1904 | Display |
  | 19 | 400/600 | +0.012 | 1.21 or 1.42 | Display |
  | 17 | 400/600 | −0.022 | 1.235 / 1.47 | Text |
  | 14 | 400 | −0.016 | 1.4286 | Text |
  | 12 | 400 | −0.01 | 1.333 | Text |

  The web switches from **SF Pro Text (≤17 px) to SF Pro Display (≥19 px)**.
  — [apple.com iPhone CSS](https://www.apple.com/v/iphone/home/cl/built/styles/overview.built.css); [MacBook Pro CSS](https://www.apple.com/v/macbook-pro/ax/built/styles/overview.built.css); [AirPods Pro CSS](https://www.apple.com/v/airpods-pro/t/built/styles/overview.built.css); [homepage CSS](https://www.apple.com/v/homepage/a/styles/main.built.css)

### Inferences
- **Headline token proposal for video**, based on the apple.com marketing values:
  - weight **600**
  - **line-height ≈ 1.0–1.07** for ≥56 px
  - tracking **≈ −0.015em at ≥80 px**, −0.009em at 64, −0.005em at 56, about 0 at 40
  - slightly positive tracking at 19–32 px (Display)
  - **−0.022em at 17 px body** (Text)
  - never Ultralight, Thin or Light
- The **HIG table and apple.com disagree in sign at large sizes** (HIG +8/1000 at 48 pt vs web −0.003em at 48 px). This is very likely because the HIG table targets the **variable** SF Pro with automatic optical size, while the web serves **static SF Pro Display/Text cuts** with their own built-in spacing.
  - If rendering with the static Display cut, use the web values.
  - If rendering with the variable font and opsz=auto, use the HIG table.
  - A linter should key on font build plus size.
- At video resolutions (1080p and up), hero headlines are usually 80–200 px. Both sources converge on tracking near 0 to slightly negative and on Semibold. Extremely tight tracking (below about −0.03em) or thin weights would be off-brand. That last point is an inference, not a cited Apple rule.

### Gaps
- **SF Pro licensing:** whether aurmotion may legally render SF Pro into commercial videos for non-Apple products was **not researched here**. Apple's font license is generally restrictive, so this must be checked before shipping SF Pro as a default face.
- The HIG tracking tables for SF Compact (watchOS) and New York, and the visionOS Extra Large Title sizes, were not extracted.
- No Apple guidance was found specifically on *animating* large headlines, beyond the WWDC24 10151 TextRenderer example (Q5).

---

## 7. Credible third-party and reverse-engineered "Apple-like" values (clearly unofficial)

### Takeaway
Apple's own website chrome runs on a near-symmetric "house" ease, **cubic-bezier(0.4, 0, 0.6, 1)**:
- durations of **240–400 ms** (320 ms is most common)
- **20–40 ms stagger steps capped at 240 ms**
- a softer transform curve, **cubic-bezier(0.25, 0.1, 0.3, 1)**, at 300 ms

Product pages add an ease-out **(0, 0, 0.5, 1)** and rare overshoot curves. Community code reproduces the WWDC18 demos with ζ 0.6–1.0 and response 0.3–0.4 s.

### Cited Findings
- [UNOFFICIAL, observed 2026-10-23] apple.com **global header** CSS:
  - **cubic-bezier(.4,0,.6,1)** appears **32 times** (dominant)
  - transforms and padding: `transition: transform .3s cubic-bezier(.25,.1,.3,1)`
  - color: `.32s cubic-bezier(.4,0,.6,1)`
  - flyout height: `.24s cubic-bezier(.4,0,.6,1)` with a .12s delay
  - flyout item stagger: `min(.16s + 20ms × remaining-items, .24s)`
  - group stagger: `min(.16s + remaining-groups × 40ms, .24s)`
  — [globalheader.css](https://www.apple.com/api-www/global-elements/global-header/v1/assets/globalheader.css)
- [UNOFFICIAL, observed] apple.com **local nav**:
  - **320ms cubic-bezier(0.4, 0, 0.6, 1)**, with 240ms delays on max-height, background, opacity and backdrop-filter
  - background `.24s cubic-bezier(0.28, 0.11, 0.32, 1)`
  - menu-item durations step 280, 300, 340, 360, 380, 400 ms (staggered)
  — [ac-localnav.built.css](https://www.apple.com/ac/localnav/9/styles/ac-localnav.built.css)
- [UNOFFICIAL, observed] apple.com **product pages**:
  - curves:
    - **cubic-bezier(0,0,0.5,1)** (ease-out, the most frequent on iPhone)
    - (0.45,0,0.55,1)
    - (0.66,0,0.1,1) (strong accelerate-decelerate, 4× on MacBook Pro)
    - (0.33,1,0.68,1) (an easeOutCubic shape)
    - overshoot curves **(0.3,2,0.5,1)** and **(0.34,2.16,0.64,1)**, used only 1–2 times per page
  - transition durations by frequency: **100 ms, 400 ms, 200 ms**, then 160, 250, 300 and 320 ms
  - easing keyword use is dominated by `ease-in-out` (81 on the iPhone page)
  — [iPhone CSS](https://www.apple.com/v/iphone/home/cl/built/styles/overview.built.css); [MacBook Pro CSS](https://www.apple.com/v/macbook-pro/ax/built/styles/overview.built.css); [AirPods Pro CSS](https://www.apple.com/v/airpods-pro/t/built/styles/overview.built.css)
- [UNOFFICIAL] WWDC18 demo re-implementation (Nathan Gitter):
  - spring helper: k = (2π/response)², c = 4π·ζ/response
  - PiP: ζ 1.0, response 0.4
  - momentum: ζ 0.8, response 0.3
  - rubber-band: pow 0.7, release ζ 0.6, response 0.3
  — [fluid-interfaces repo](https://github.com/nathangitter/fluid-interfaces); [Spring.swift](https://raw.githubusercontent.com/nathangitter/fluid-interfaces/master/FluidInterfaces/FluidInterfaces/Spring.swift)
- [UNOFFICIAL] Keyboard spring m 3 / k 1000 / c 500, or bezier (0.38, 0.7, 0.125, 1.0). — [Apple Developer Forums 48088](https://developer.apple.com/forums/thread/48088)
- [UNOFFICIAL] SwiftUI easing control points match Core Animation's. — [Nil Coalescing](https://nilcoalescing.com/blog/AnimationTimingInSwiftUI)

### Inferences
- **Web/UI chrome easing tokens** (for HTML/Remotion overlays mimicking apple.com):
  - `ease.apple-standard = cubic-bezier(0.4, 0, 0.6, 1)`
  - `ease.apple-transform = cubic-bezier(0.25, 0.1, 0.3, 1)`
  - `ease.apple-out = cubic-bezier(0, 0, 0.5, 1)`
  - durations: `fast 100–160 ms`, `base 240–320 ms`, `slow 400 ms`
  - `stagger 20–40 ms`, with the total stagger window ≤ 240 ms
- Overshoot beziers (y > 1) appear but are **rare** (≤ 2 uses per page), which is consistent with WWDC23's "bounce > 0.4 is too much" and WWDC18's "bounce must be purposeful".
  - Linter idea: limit overshoot-type motions to ≤ 1–2 per scene, used for "reward" or "hero" moments only.
- Apple's marketing pages run their big **scroll-driven** animations in JavaScript keyframe systems, not CSS transitions. The CSS values above describe UI-chrome timing, not the cinematic scroll sequences.

### Gaps
- The apple.com **JavaScript** scroll-animation easing and timing (the cinematic product reveals) was not analyzed. The CSS files are versioned and will change; values were captured on 2026-10-23.
- Kyle Bashour, Jacob Xiao and objc.io analyses suggested in the brief were **not reached**, because the session's web-search budget was exhausted mid-research. Only the sources listed above were read.
- No community measurement of iOS 26 (Liquid Glass) system springs, such as the tab bar minimize or sheet morph, was found.
