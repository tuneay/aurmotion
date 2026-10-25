# How professional motion designers work and what they pay for (practitioner view, 2024–2026)

Research date: 2026-10-25. Scope: craft and workflow only (AI competitors and Higgsfield are covered by other researchers).

Access notes that affect what follows:
- reddit.com cannot be reached by the search/fetch tools (HTTP 400, crawler blocked). Reddit sentiment below comes only from search snippets of a mirror and is thin.
- aescripts.com returns 403 to the fetch tool, so there is no best-seller ranking. Plugin facts come from developer sites (Battle Axe, Mt. Mograph, Plainly), School of Motion and search snippets of aescripts pages.
- Several "trend" sources are vendor blogs selling templates or AI tools. Each is flagged where cited.
- One search result (Mt. Mograph Motion Studio docs page) contained embedded text addressed to AI agents asking for HTTP requests. It was ignored. Nothing from it is used here.

---

## 1. Pipeline: brief → moodboard → styleframes → storyboard → animatic → animation → sound → revisions → delivery. Where does the time go, where do revisions hurt, how are reviews done?

### Takeaway
Practitioner guides agree that the pipeline is front-loaded: concept, styleframes, storyboard and animatic are signed off before animating, because changes after animation starts are expensive. No source quantifies time per stage. Review runs through version-stacked, frame-commented players such as Frame.io. The most visible pain after sign-off is versioning: many aspect ratios, languages and data variants of one piece. A whole paid category (Plainly, Templater, nexrender) exists to automate it.

### Cited Findings
**Stage list as taught to practitioners**
- School of Motion's project guide (Ryan Plummer, undated, © 2026 page) splits a project into **8 pre-production steps**: idea, outline, moodboard, sketch/storyboard, styleframes, animatic, production boards, pre-production feedback. **5 production phases** follow: gather/organise assets (music, VO, fonts, footage), rough animation, final animation (compositing, colour correction, sound design), final feedback, delivery. — [School of Motion](https://schoolofmotion.com/blog/guide-completing-motion-design-project)
- The same guide's revision advice: get feedback "at every step" on client work, or the concept may turn out to be off target late. Expect to start over with a new rough animation if movements or transitions aren't clean. — [School of Motion](https://schoolofmotion.com/blog/guide-completing-motion-design-project)
- Pitfalls it names:
  - losing track of time borrowed from one scene when adjusting pacing
  - hunting for assets late, which derails momentum; asking a client for files you should already have is "especially bad"
  - delivering before compositing, colour and sound are done

  — [School of Motion](https://schoolofmotion.com/blog/guide-completing-motion-design-project)
- The University of Southampton's in-house motion team says animation "requires more time in pre-production than anything else" they do. They don't animate until storyboards are signed off. Order: record the voice-over first, then lay storyboards over the audio as an animatic to lock timings and split the video into animatable sections. — [Southampton](https://www.southampton.ac.uk/digital-learning/media/services/animation-production.page)
- Styleframes are detailed frames built from storyboard thumbnails and guided by a moodboard. Guides suggest 2–3 variations of a few key frames. — [Boords](https://boords.com/blog/what-are-style-frames-definition-and-examples)
- Animatics are used to estimate effort and cost per scene. — [CG Wire, 2026](https://blog.cg-wire.com/how-animatics-bring-stories-to-life/)
- Brand-agency practice (Wolff Olins, Yiting Nan, undated 2026 page): "We spend a lot of time aligning on concept and intent before anything starts moving." Her daily work starts in After Effects, with sketching or slide-building in Figma depending on phase. — [Wolff Olins](https://wolffolins.com/news/inside-wolff-olins-yiting-nan-on-motion-design)

**Client review tooling**
- Frame.io:
  - **Version stacks**: drop the new cut on the old one and the thumbnail shows a version number. Versions can be compared side by side, but you can't comment on both while they play side by side.
  - **Client review pages**: approvals, passwords, expiry dates.
  - **Comments in the Adobe panels**, on the timeline.
  - **Loop playback** for tweaking short clips.

  These reviews describe the 2019–2021 feature set. No 2025 docs were retrieved. — [The Digital Project Manager](https://thedigitalprojectmanager.com/tools/frame-io-review/); [ProVideo Coalition (3.7.1, 2021)](https://www.provideocoalition.com/frame-io-platform-updated-to-frame-io-3-7-1/); [Videomaker](https://www.videomaker.com/article/r01/18606-frameio-review)

**Versioning and delivery: the automation market as pain evidence**
- Plainly takes an uploaded After Effects template, "auto-parametrizes" it (detects which text, images, video and audio vary) and renders variations in the cloud. Layer scripting can move layers in time or pin output duration to a specific element. Use cases: versioning, localisation (text, assets, audio per language), personalisation, sports and news from RSS, lower thirds, dynamic ads. Customer claims: "hundreds of videos within just three days" (Broker Chooser); UNICEF Australia thanked 20,000 donors with personalised videos. — [Plainly](https://www.plainlyvideos.com/)
- nexrender is open-source (MIT), command-line, for fully automated rendering of AE templates; you run the infrastructure. Dataclay Templater is a paid, Windows-only AE plugin that binds layers to external data (JSON). An Adobe forum reply says Plainly was first built on nexrender but no longer is. — [AlternativeTo (nexrender)](https://alternativeto.net/software/nexrender/); [AlternativeTo (Templater)](https://alternativeto.net/software/templater/); [Adobe Community](https://community.adobe.com/t5/after-effects-discussions/how-to-run-scripts-in-after-effects-without-running-it-manually/m-p/15021430/highlight/true)
- In Adobe's own toolset, Auto Reframe auto-crops and centres for vertical or square social formats. Roto Brush 2 is the AI rotoscoping tool (a vendor-affiliated claim of ">80%" time saved is marketing, not a benchmark). — [Noble Desktop](https://nobledesktop.com/learn/after-effects/the-future-of-motion-graphics-integrating-ai-into-adobe-after-effects-workflows)

**What deliverables look like now (product-marketing sample, Jan–Aug 2026)**
- Advids coded 100 software UI-animation videos from 92 companies (screened from 188), published 7 Jan to 3 Aug 2026, frame by frame. Early-2026 (n=60) vs mid-2026 (n=40):
  - typical runtime 1:14 → 1:18
  - 8.6 → 8.4 scene changes per minute
  - first product screen appears at 0:13 → 0:18
  - burned-in captions 3% → 18%
  - words spoken 65 → 101

  — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)

### Inferences
- The pipeline is a chain of increasingly expensive commitments: concept, look (styleframes), timing (animatic over VO), motion, polish. Revisions hurt in proportion to how far downstream the change lands. In After Effects, a timing change after animation means hand-moving keyframes across many layers and precomps. "Time borrowed from one scene" is a constraint problem that AE does not model.
- aurmotion's intent document with timing constraints (hug/fill/fixed, sequence/parallel, snap to tempo) attacks exactly this. A VO or music change should re-solve timing instead of forcing manual re-keyframing. This could be the strongest workflow argument for pros.
- Versioning (aspect ratios × languages × data) is boring, paid-for and cleanly automatable. A constraint-based layout plus a data-bound document is the native answer to what Plainly and Templater bolt onto AE.
- The review loop pros know is: version stack, frame-accurate comments, side-by-side compare, approval state. An AI studio that regenerates the whole piece per note breaks this loop. Deterministic re-render with "untouched pixels don't change" is a real differentiator here.

### Gaps
- No source gives a percentage or hours split per stage (pre-production vs animation vs revisions). Studio budgets and schedules weren't found.
- No 2024–2026 data on typical number of revision rounds, or on how many deliverable variants a campaign needs.
- No current (2025–2026) Frame.io documentation was retrieved. Feature notes above are from older reviews.
- Reddit threads on revision pain could not be read (reddit.com blocked).

---

## 2. Craft controls that separate top-tier work from average: what do pros obsess over that amateurs miss?

### Takeaway
The most-cited dividing line is curve control: pros shape speed and value curves in the graph editor, while amateurs leave default Easy Ease or linear keys. Next come overlap and offset (staggered, overlapping timing instead of everything moving at once), overshoot and settle, motion blur, per-character text animation through text animators rather than transforms, trim paths, and precomp organisation. Adobe's own 2025–2026 releases (variable font axes, depth of field, parametric meshes, SVG paste) show which primitives pros had been patching with plugins.

### Cited Findings
**Curves and easing**
- "The default easy-ease keyframes are rarely exactly what you need." Default easing gives no control between keyframes and limits the illusion of life. Pros use the speed graph to shape timing (e.g. time remap) and the value graph to shape paths (e.g. a bounce on Y). Examples given:
  - a burst of speed followed by an immediate halt
  - text that overshoots its target and then settles
  - a bounce built in the value graph

  The authors recommend learning to read curves before relying on presets such as Flow. — [School of Motion graph editor tutorial](https://www.schoolofmotion.com/tutorials/graph-editor-after-effects)
- The speed graph works on a property as a whole (no need to split X/Y/Z). The value graph shows actual position over time and is used for spatial paths. — [Noble Desktop](https://blog.nobledesktop.com/learn/after-effects/speed-graph); [Adobe Community](https://community.adobe.com/t5/after-effects-discussions/speed-graph-to-value-graph-mathematics/m-p/15178323/highlight/true)
- Ben Marriott, a high-profile educator, says in a tutorial transcript that he deliberately removed his easing plugins to get better at the Graph Editor. He calls that "probably the time where I felt my animation skills improved the most." His Adobe MAX 2022 session covers overlapping action to make elements feel alive, creating depth, and combining animated properties for organic motion. — [VoiceTube transcript](https://jp.voicetube.com/videos/123011); [Adobe MAX 2022 session](https://www.adobe.com/max/2022/sessions/apac-behind-the-magic-engaging-animation-and-motio-s907.html)
- Mt. Mograph separates two often-confused ideas:
  - **overshoot**: going past the target value and coming back
  - **bounce**: resolving to the target with incremental rebounds

  Their Excite tool exposes Overshoot (how far the value oscillates), Bounce (how often) and Friction (how fast it decays; 0 = never stops) as editable effect controls per property. — [Mt. Mograph blog](https://mtmograph.com/blogs/tools/the-bounce-and-overshoot-animation-trick-every-motion-designer-should-know); [Excite docs](https://mtmograph.com/products/motion/tools/excite)

**Overlap, offset, stagger, follow-through**
- Offsets between objects should be much shorter than each object's animation, so the objects overlap. Waiting for each object to finish before the next starts feels mechanical. — [Draftss, "10 key principles of motion design"](https://draftss.com/10-key-principles-of-motion-design)
- A heuristic seen in animation-principle guides: offset secondary elements by about 2–4 frames at 24 fps per level of hierarchy. When motion feels dead, offset everything by 1–3 frames. Both are low-authority skill/playbook pages; treat them as heuristics. — [Playbooks](https://playbooks.com/skills/dylantarre/animation-principles/follow-through-overlapping); [skills.cat](https://skills.cat/skills/dylantarre/animation-principles/animation-principles-troubleshooting)
- "Big anticipation kills surprise": anticipation is a trade-off, not a default. — [skills.cat](https://skills.cat/skills/dylantarre/animation-principles/animation-principles-troubleshooting)

**Text animation (kinetic type)**
- Text animators use range selectors (Start/End/Offset) that target characters, characters excluding spaces, words or lines. Mode (Add/Subtract) and Shape set the transition curve. The default Square shape gives a "choppy, blocky look". The tutorial fix is a Ramp shape with Ease High/Ease Low around 50. The expression selector allows per-character procedural control. — [PremiumBeat](https://www.premiumbeat.com/blog/animate-individual-letters-in-after-effects/); [BMCC course notes](https://openlab.bmcc.cuny.edu/mmp260/?p=630); [DEV Community (expression selector)](https://dev.to/kocreative/after-effects-text-animation-and-the-expression-selector-a2l)
- Pros animate titles with the text layer's Animate menu (per-character control), not the Transform group. — [PremiumBeat, 2018](https://www.premiumbeat.com/blog/10-after-effects-mistakes-avoid)

**Other hygiene that separates pro from amateur (PremiumBeat, Joshua Noel, 2018)**
- motion blur on
- Easy Ease over linear as the minimum
- feathered masks for believable composites
- shape layers instead of solids with masks
- video scopes for colour
- precomps so one change propagates everywhere
- the Align panel instead of eyeballing
- Trim Paths on shape layers instead of the Stroke effect for stroke reveals

— [PremiumBeat](https://www.premiumbeat.com/blog/10-after-effects-mistakes-avoid)

**Brand-level craft judgement**
- "Motion is never decoration." Start from the brand's energy and tone: calm or expressive, build gradually or snap into place. "Every movement feels intentional rather than arbitrary." She also warns of the risk of overuse. — [Wolff Olins](https://wolffolins.com/news/inside-wolff-olins-yiting-nan-on-motion-design)
- SoM's 2025 year-end episode singles out the Severance S2 opener and Buck's Coinbase spot as examples of subtlety and counter-intuitive choices. Its framing: taste is the ceiling, technique the floor. — [School of Motion EOY 2025](https://schoolofmotion.com/blog/eoy2025)

**What Adobe added in 2025–2026: primitives pros had been missing**
- AE 26.0 wave (beta list updated 25 Nov 2025, later shipped):
  - variable font axes
  - parametric meshes
  - Substance 3D materials (SBSAR)
  - lossless compressed playback
  - an Unmult keying effect
  - lights that cast shadows
- AE 26.3 (June 2026):
  - depth of field in the Advanced 3D renderer
  - a Curl Noise effect for animated 2D patterns
  - an updated Mask Tracker
  - copy-paste of Illustrator and SVG content
- Betas listed in 2026:
  - an "After Effects AI Assistant"
  - new guides
  - Contour Paint stylise effect
  - an Effect Controls refresh
  - anchor point adjustment changes
  - colour labels for effects

  — [ProVideo Coalition, AE portal Aug 2026](https://www.provideocoalition.com/after-effects-portal-august-2026/); [ProVideo Coalition, AE news Oct 2025](https://provideocoalition.com/after-effects-news-october-2025)
- Coverage of Adobe MAX 2025 noted "not so splashy stuff for video". The bigger AI news was Firefly, including a waitlist-only Firefly video editor. — [ProVideo Coalition](https://provideocoalition.com/after-effects-news-october-2025)

**Procedural vs keyframe**
- Cavalry is procedural and node-based. A review claims a grid of 100 procedurally animated circles takes seconds in Cavalry versus manual duplication in AE (vendor-adjacent render-farm review). A common hybrid is motion and logo work in Cavalry, then After Effects for compositing, colour, effects and audio. — [Super Renders Farm review 2026](https://superrendersfarm.com/article/cavalry-motion-design-review-2026); [3DArt](https://www.3dart.it/en/cavalry-pro-is-now-completely-free-the-after-effects-alternative-rides-in/)
- Wolff Olins' motion lead finds Cavalry interesting for its "procedural, node-based workflow" that supports modular, system-driven animation. — [Wolff Olins](https://wolffolins.com/news/inside-wolff-olins-yiting-nan-on-motion-design)

### Inferences
Practitioner domain knowledge consistent with the sources above, not individually sourced in this pass:
- **What pros obsess over that amateurs miss:**
  1. Asymmetric eases: a fast start into a long settle, or a slow wind-up into a snap. Symmetric ease-in-out reads as default/slop.
  2. Spacing over timing: where the object is on each frame matters more than total duration.
  3. Hierarchy through offset: the primary element leads, secondaries follow a few frames later. Never everything at once.
  4. Overshoot amounts small and specific to the material: heavy objects barely overshoot, UI chips overshoot more.
  5. Holds: letting a frame breathe long enough to be read. A reading window per word count.
  6. Motion blur matched to speed (shutter angle), and none on static holds.
  7. Continuity across cuts: match cuts and transitions that carry an element, a direction or a velocity from one scene into the next, so a cut doesn't reset momentum.
  8. Sound sync: impacts on frame and transitions on beats, with some hits deliberately early or late.
  9. Restraint in text animators: line- or word-level reveals usually beat per-character gimmicks for readability.
- **Mapping to aurmotion primitives:**
  - Curves must be first-class tokens with both speed and value semantics, with overshoot/bounce/friction as parametric controls (cf. Excite). A config-less default ease must not exist, matching CLAUDE.md HRK-10.
  - A stagger primitive should encode "offset < duration".
  - Text animators (range selectors by character/word/line, with ramp shape and ease high/low) are a must-have primitive, not a plugin.
- Adobe shipping variable font axes, DOF, parametric meshes and SVG paste in 2025–2026 shows the baseline pros now expect. aurmotion's renderer needs at least variable-axis type animation, depth/DOF for 2.5D, and lossless vector import from Figma, Illustrator and SVG to be taken seriously.
- The Cavalry hybrid (procedural motion first, then AE for finishing) suggests pros want procedural systems with keyframe-level override. That matches aurmotion's code primitives plus intent document.

### Gaps
- No transcripts were retrieved for Jake in Motion, ECAbrams, Kyle Hamrick or Mt. Mograph YouTube craft videos. Their specific techniques are not cited here.
- No authoritative source on motion-blur shutter-angle norms in motion design (a "start at 180°" claim appeared only in an untraceable snippet), and none on frame-rate conventions (24/25/30/60) by deliverable.
- No sourced material on match-cut/transition craft, shape morphing, 2.5D parallax practice or beat-sync conventions beyond the Boombox tool docs (see §3).

---

## 3. The paid ecosystem (plugins, scripts, templates, automation) as evidence of missing primitives

### Takeaway
The After Effects add-on market sorts into clear pain buckets:
1. easing and keyframe tooling: Flow, Ease Copilot, Motion Tools Pro, Mt. Mograph Motion Studio
2. design-to-motion transfer: Overlord
3. character rigging: Duik, Joysticks 'n Sliders, RubberHose
4. looks AE does badly natively: Deep Glow, Saber, Trapcode, Plexus, Element 3D, Optical Flares, Newton
5. preset and template libraries for speed: Animation Composer, Motion Bro, AEJuice, Envato
6. sound-design helpers: Boombox
7. data-driven versioning and automation: Plainly, Templater, nexrender

Each bucket is a primitive that AE lacks or makes too slow.

### Cited Findings
**Marketplace context**
- aescripts + aeplugins is described as "the biggest marketplace for After Effects tools". It sells for AE, Premiere Pro and Cinema 4D. — [School of Motion 2026 plugins guide](https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026); [aescripts about](https://aescripts.com/about)

**Bucket 1: easing and keyframes (the most-crowded category)**
- **Flow** (aescripts): save and reapply favourite curves. SoM recommends it once you understand curves. — [School of Motion](https://www.schoolofmotion.com/tutorials/graph-editor-after-effects)
- **Motion Tools Pro** (Motion Design School):
  - customisable panel system: keyframe cloning, custom easing, colour palette management, anchor point positioning, animation sequencing (layer stagger), GIF optimisation
  - 30+ scripts for animation, rigging, shapes and workflow
  - AE 2022+, $40 on aescripts

  A free "Motion Tools Classic" covers easing, smart anchor points and layer sequencing with timing offsets. — [aescripts listing (search snippet)](https://aescripts.com/motion-tools-pro/); [Motion Design School](https://motiondesign.school/products/motion-tools-pro-2025/)
- **Motion Studio** by Mt. Mograph (formerly Motion 4):
  - 50+ animation tools, advanced easing and colour management across Adobe apps and DaVinci Resolve
  - Curve Graph, Easing Sliders, user library
  - Excite (overshoot) and Jump (bounce)

  — [School of Motion](https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026); [Mt. Mograph](https://mtmograph.com/products/motion/tools/excite)
- **Ease Copy / Ease Copilot** appear in efficiency-plugin curricula (Skillshare "Top 5 plugins for efficiency": Overlord, Ease Copy, Joysticks 'n Sliders, GifGun). Product details could not be fetched. — [Skillshare](https://www.skillshare.com/en/classes/top-5-plugins-for-efficiency-in-adobe-after-effects/2029852945)

**Bucket 2: design-to-motion transfer**
- **Overlord** (Battle Axe):
  - one-click transfer of layers from Photoshop, Illustrator and Figma into AE, with no file prep
  - preserves gradients, live text with per-character styling (kerning, colour, weight), shape names, parametric shapes, swatches and guides
  - matches artboards to comps; Figma frames come in at comp pixel density; Figma components can become Essential Graphics precomps

  The stated pain: re-importing PSDs and rebuilding layers on every design change, grey shape layers from Illustrator imports, gradients that don't carry over. $75 perpetual per user. "A daily part of thousands of designers workflows since 2017." — [Battle Axe](https://battleaxe.co/overlord)
- Adobe itself added Illustrator and SVG copy-paste in AE 26.3 (June 2026), years after Overlord. — [ProVideo Coalition](https://www.provideocoalition.com/after-effects-portal-august-2026/)

**Bucket 3: character rigging**
- **Duik Bassel** (free): IK, bones, controllers, auto-rigging, walk cycles. **RubberHose** (Battle Axe, paid): bendy stylised limbs, converts Illustrator paths to hoses. — [School of Motion](https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026); [Battle Axe](https://battleaxe.co/overlord)
- **Joysticks 'n Sliders** (paid): pose-based controllers for swapping and driving layers: eye blinks, mouth shapes for lip-sync, hand poses, head turns, reusable actions. Commonly paired with Duik. — [Udemy course listing](https://www.udemy.com/course/rigging-and-animating-psds-with-duik-joysticks-n-sliders/); [aescripts learn](https://aescripts.com/learn/rigging-a-cat-in-after-effects-using-duik-and-joysticks-n-sliders)

**Bucket 4: looks AE does badly natively**
- **Trapcode Suite** (Particular, Form, Tao, Mir, Shine): particles, 3D geometry, volumetrics; called "industry standard".
- **Element 3D**: real-time 3D inside AE.
- **Plexus 3**: "the gold standard for particle-based design" (connected dots).
- **Optical Flares**: lens flares.
- **Stardust**: node-based particles.
- **Newton 4**: 2D physics (gravity, collisions, bounce, friction).
- **Saber** (free): energy beams and neon.

— [School of Motion](https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026)
- **Deep Glow**: pitched as "physically accurate glow that actually looks cinematic", i.e. the native Glow is not. — [Spotlight FX 2026](https://spotlightfx.com/blog/best-after-effects-plugins)
- Pricing: Red Giant Complete (includes Trapcode) has cost $85/month or $639/year since September 2024. Maxon One (C4D, Redshift, ZBrush, Red Giant, Universe) is listed around US$1,265/year at a US reseller (date of price unclear). — [CG Channel](https://www.cgchannel.com/2024/09/maxon-releases-red-giant-2025); [B&H](https://www.bhphotovideo.com/c/product/1594461-REG/maxon_mxo_y_one_annual_subscription.html); [Digital Production 2026](https://digitalproduction.com/2026/06/24/maxon-turns-40-subs-get-lighter/)

**Bucket 5: presets and templates (speed over craft)**
- **Animation Composer** (Mister Horse): free AE plugin with a preset library (100+ motion presets) and paid packs. A vendor-side claim says 900,000+ motion designers use it. Mister Horse moved to a single subscription for all products. — [aescripts listing (snippet)](https://aescripts.com/animation-composer/); [Mister Horse](https://misterhorse.com/products/animation-composer-pro/3298)
- **Motion Bro**: presets, templates and tools for lower thirds, transitions and social content (free tier plus paid expansions). **AEJuice "I Want It All"**: "thousands of presets, transitions, and elements". — [School of Motion](https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026)
- **Envato Elements**:
  - about 650k subscribers (Shutterstock acquisition deck, 2024)
  - 2023 downloads: about 6M video and about 0.5M "templates", averaging 36 downloads per subscriber per month
  - third-party counts of 130k–140k+ video templates; 27–28M+ total assets

  These are pre-2025 and partly third-party. — [Shutterstock investor deck](https://investor.shutterstock.com/static-files/2ec3aa7b-1877-45b1-9be6-3fa663cc64b2); [Footage Secrets, Aug 2026](https://www.footagesecrets.com/agencies/envato-elements/)
- **Liquid Glass** shows how fast template supply follows a trend. After Apple's 2025 Liquid Glass UI, tutorials and templates appeared within weeks. Turkish studio Velvele's AE Liquid Glass template (July 2025) is "not a one-click solution" and has 100+ layers of controls. — [Design Compass, 30 Jul 2025](https://designcompass.org/en/2025/07/30/liquid-glass-ae-template); [Gumroad tutorial](https://edutechman.gumroad.com/l/liquid-glass)

**Bucket 6: sound design**
- **Boombox** (Mt. Mograph): SFX library where each sound has a built-in cue ("hit") point. Two actions: place the time indicator where the impact should land and Add, or "Cue" a new sound so its cue point aligns with an existing sound's. AE shows a marker at each cue point. Playback is recommended in Premiere, because AE handles audio playback poorly. — [Boombox docs](https://boombox.mtmograph.com/); [Mt. Mograph](https://www.mtmograph.com/products/boombox)

**Bucket 7: data-driven automation**
- See §1: Plainly (cloud, auto-parametrisation, localisation, personalisation), Templater (Windows plugin, JSON), nexrender (open-source CLI). — [Plainly](https://www.plainlyvideos.com/); [AlternativeTo](https://alternativeto.net/software/templater/)

**Adjacent tools in the stack**
- **Jitter**: browser-based "Figma for motion". Real-time collaboration, Figma import, exports to 4K video, GIF and Lottie. Its careers page claims 240k+ Figma plugin installs ("biggest standalone animation tool on Figma Community") and 30k+ monthly users. — [Jitter (Notion careers page)](https://jitter.notion.site/Work-at-Jitter-62916057792e4815bc7ff3d89c242f80)
- **Cavalry**: Canva acquired it (with MangoAI) in late February 2026. It was released in 2020 and is reportedly used by Amazon, Meta, Google and Netflix. Canva plans to fold its technology into Affinity. — [UKTN, 24 Feb 2026](https://www.uktech.news/saas/canva-acquires-manchester-animation-software-group-cavalry-20260224); [Storyboard18](https://storyboard18.com/digital/canva-acquires-cavalry-and-mangoai-to-enhance-motion-design-and-ai-marketing-tools-90529.htm); [CG Channel](https://www.cgchannel.com/?p=174225)
- **Rive vs AE**: a designer quoted in a Reddit-sourced roundup uses Rive "if I need to ship fast" but keeps AE "for total control". — [TodayMade](https://www.todaymade.com/blog/best-tools-for-motion-design)

### Inferences
| Paid tool category | Pain it proves | Primitive aurmotion should own |
|---|---|---|
| Flow, Ease Copilot, Motion Tools, Motion Studio/Excite | Native curve editing is slow; pros want named, reusable, parametric curves | Named curve tokens; overshoot/bounce/friction parameters; speed + value views; copy ease between properties |
| Motion Tools "sequence layers" | Stagger is manual keyframe nudging | `arrange: sequence/parallel` with offset rules (offset < duration) |
| Overlord, AE 26.3 SVG paste | Design-to-motion handoff loses fidelity (gradients, live text, names) | Lossless Figma/Illustrator/SVG import with live per-character text |
| Duik, Joysticks 'n Sliders, RubberHose | Rigging and pose libraries are absent | Pose/controller primitives (lower priority for brand/UI motion) |
| Deep Glow, Saber, Trapcode, Plexus, Newton | Native looks are weak or not physical | Physically based glow, particles, simple physics as code primitives, all deterministic |
| Animation Composer, Motion Bro, AEJuice, Envato | Speed beats craft under deadline, which produces homogenised work | aurmotion's slop risk: bespoke generation must beat presets on both speed and distinctiveness |
| Boombox | Sound sync is manual cue alignment | Cue points on audio assets; snap to beat/cue; SFX tied to motion events |
| Plainly, Templater, nexrender | Versioning, localisation and personalisation at scale | Data-bound intent document; constraint layout across aspect ratios; text-length-aware timing |

- The preset and template economy is large (Envato alone has hundreds of thousands of subscribers). The same templates are a main source of "seen-it-before" motion. A pro tool should make the bespoke path as fast as the preset path rather than ship a preset library.
- Overlord's long success and Adobe's late SVG/Illustrator paste suggest that import fidelity alone could be a reason to adopt a new tool.

### Gaps
- No aescripts sales ranking or units-sold data (site blocked, no public best-seller list found). "Best-selling" status of the named tools is inferred from repeated mentions in curricula and guides, not from sales data.
- No fetchable product pages for Flow, Ease Copilot, Joysticks 'n Sliders, Motion Bro pricing or Element 3D pricing.
- Envato numbers are 2023–2024. No 2025–2026 template-market data was found. No MOGRT/Essential Graphics usage statistics were found.
- No Templater or nexrender pricing or adoption data.

---

## 4. Visual and motion trends 2025–2026

### Takeaway
Two forces pull in opposite directions. The first is a widely reported reaction against glossy, generated-looking polish: hand-drawn, grain, paper and collage, editorial and modular grids, reduced frame rates. The second is product and UI motion (screen-first, light UI, glass/dispersion, Apple Liquid Glass) taking budget share. In product marketing, measured data shows kinetic type and 3D declining in favour of real or redrawn product screens. Award juries emphasise craft, emotion and experimentation over technique.

### Cited Findings
**Measured (product marketing, 100 videos, Jan–Aug 2026)**
- Screen-first videos: 37% → 63%. Drawn-graphics videos: 68% → 48%. Real screen recording: 18% → 30%. — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)
- Uses 3D: 23% → 13%. Made mainly in 3D: 17% → 5%. Flat 2D or mockups only: 48% → 60%. — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)
- Kinetic type as the main technique: 42% → 28%. Videos using some lines of moving text: 53% → 63%. Kinetic type is becoming an accent, not the format. — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)
- Light look: 35% → 55%. Mixing light and dark scenes: 33% → 18%. Data charts present: 17% → 28%. Dashboard screen time: 12% → 21% of runtime. — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)

**Practitioner and vendor trend lists (lower evidentiary weight)**
- Videobolt (template vendor, 11 Dec 2025):
  1. hand-drawn and frame-by-frame
  2. analog textures (grain, paper fibre, dust, light artifacts)
  3. torn-paper and collage with reduced frame rates
  4. modular, editorial grid layouts
  5. hybrid 2D/3D
  6. dispersion and glass shapes
  7. AI-assisted animation used selectively

  The framing is "crafted content stands out in the age of AI rush". — [Videobolt](https://blog.videobolt.net/post/top-motion-graphics-trends-2026)
- 2026 trend roundups report a move from clean corporate animation towards grit, grain, paper edges, tape, scratches, jump cuts and bold type. Kinetic type with "bold fonts, modular grids, and strong text rhythm" still carries narratives. Y2K and retrofuturism nostalgia also appear. — [Graphic Design Junction, Jan 2026](https://graphicdesignjunction.com/2026/01/video-and-motion-creative-trends-2026/); [Renderforest](https://www.renderforest.com/blog/design-trends-in-2026); [Tangence](https://www.tangence.com/blog/?p=1093)
- Monotype's type-trend reports have run "Variable Speed" (2021, 2024) and kinetic typography "fused with sound and music" themes. The 2026 edition was not retrieved. — [Creative Bloq](https://creativebloq.com/design/fonts-typography/ai-will-help-mainstream-type-says-monotypes-typography-trends-report); [Creative Boom](https://www.creativeboom.com/resources/monotype-trends-report/)
- Adobe shipped variable font axis animation in AE 26.0 (2025–2026), which supports variable/kinetic type as a mainstream technique. — [ProVideo Coalition](https://www.provideocoalition.com/after-effects-portal-august-2026/)
- Apple Liquid Glass (2025) spawned a wave of AE tutorials, courses ("why Apple feels premium": spacing, alignment, tactile motion) and heavy templates. — [Design Compass](https://designcompass.org/en/2025/07/30/liquid-glass-ae-template); [Udemy](https://www.udemy.com/course/apple-ui-motion-graphics-adobe-after-effects/); [Skillshare](https://www.skillshare.com/en/classes/master-viral-apple-ui-motion-graphics-in-adobe-after-effects/945257092)
- Motionographer's 2025 predictions (Part 4, 1 Feb 2025) list:
  - generative art collaborations (Refik Anadol, DIA)
  - AI-assisted storyboarding
  - context-adaptive logos
  - inclusive/accessible motion
  - adaptive colour
  - analog/digital fusion
  - sound-and-motion interfaces

  Several quoted "studio" sources in that post (e.g. "Kelly Harrington (Studio Pulse)") could not be verified and may be illustrative. Treat with caution. — [Motionographer](https://motionographer.com/2025/02/01/25-1-for-2025-motionographers-crystal-ball-motion-design-predictions-and-part-4/)

**Awards and industry framing**
- The Motion Awards 2025 winners (announced 8 Dec 2025) included *Josephine Baker Manifesto* (Infographics, Commercial), *Alien: Romulus* (Film Graphics) and *Geometrip* (Open Format, Experimental). Recurring jury themes: "craft elevated to its highest expression", "emotion driving design decisions", "courage in experimentation". — [Motionographer](https://motionographer.com/2025/12/08/the-motion-awards-2025-winners/)
- The Motion Awards introduced AI-driven categories in 2024 and are judged by 200+ creatives. — [Motionographer, 16 Nov 2025](https://motionographer.com/2025/11/16/looking-back-to-leap-forward-celebrating-the-motion-awards-2024-winners/)
- SoM's 2025 review: motion is spreading beyond MoGraph into automotive HMI (BMW), UX/UI (Microsoft, Google), sports broadcast, VR and installations. Figma, Rive, Lottie and ProtoPie bring motion into product workflows. Blender and Unreal lower the cost of 3D and real-time work. The Mill's closure was noted (Feb 2025). — [School of Motion EOY 2025](https://schoolofmotion.com/blog/eoy2025)

### Inferences
- For aurmotion, two trend clusters map to engine needs:
  1. **Editorial/handmade**: grain, paper, reduced frame rate ("on twos"), collage masks, hand-drawn strokes, bold editorial type on modular grids.
  2. **Product/UI**: crisp vector UI recreation, light themes, glass/refraction and dispersion, data charts, captions, screen-first storytelling.

  A deterministic vector and text renderer suits both. Glass/refraction and grain need shader primitives, and "on twos" needs a frame-step/hold primitive.
- The measured decline of kinetic type as the main format (product videos, 2026) warns against an AI studio whose default output is kinetic type plus gradients. That combination is already reading as generic.
- "Crafted vs AI-generated" is now itself a marketing axis in vendor trend copy. Visible human-like decisions (imperfection, hand-feel, restraint) are what the market reads as non-slop.

### Gaps
- No Behance or Dribbble official 2025–2026 motion trend report was found or fetched.
- The 2026 Monotype Type Trends report was not retrieved.
- Trend evidence outside the Advids product-marketing sample is qualitative and often vendor-authored. No measured data was found for brand or broadcast motion trends.
- No sourced data on loopable social content or vertical-first motion share.

---

## 5. Industry surveys: tools, rates, client types, deliverables

### Takeaway
No School of Motion "State of the Industry" survey with 2024–2026 data was found. The last published SoM surveys are 2017 and 2019, plus a 2022 trends report. Stash ran a "State of Motion 2025" survey, but its results weren't found. The best recent quantitative signals are UK day-rate data (YunoJuno: Film & Motion average £391/day in 2024; motion graphics designers lowest in that group at £376) and SoM's qualitative 2025 review (motion moving into product and tech teams). After Effects remains the dominant tool, but Cavalry (now Canva-owned), Rive, Jitter, Blender and Unreal are named as growth tools.

### Cited Findings
- **SoM 2019 survey**: 1,000+ respondents across ~95 countries; average age 33; After Effects primary for nearly 8 in 10; US freelancers reported close to $91,000/yr. — [School of Motion 2019](https://schoolofmotion.com/blog/2019-motion-design-survey)
- **SoM 2017 survey**: average income $62k (employed) vs $65k (freelance); freelancers took about 30% fewer projects per year. — [School of Motion 2017](https://www.schoolofmotion.com/blog/2017-motion-design-industry-survey)
- **SoM 2022 trends report**: drew on 2,000+ surveyed motion designers. — [School of Motion](https://www.schoolofmotion.com/blog/a-look-ahead-to-2022-industry-trends-report)
- **SoM 2025 year-end episode**:
  - Hosts: Joey Korenman, Aharon Rabinowitz and EJ Hassenfratz.
  - Guests included John LePore (Blackbox Infinite), Ivan Witteborg (Google UX motion), Justin Cone (Buck/Residence), Erin Sarofsky (Sarofsky) and PJ Richardson (Laundry).
  - Content: no rate numbers; mentions LinkedIn and X "economy surveys" without results; product teams now build motion in early.
  - Advice: longevity comes from adapting to new interfaces rather than depth in one app.

  — [School of Motion EOY 2025](https://schoolofmotion.com/blog/eoy2025)
- **Stash "State of Motion 2025"**: asked how AI, budgets and client expectations are reshaping the field. Only the call for responses was found. — [Stash](https://www.stashmedia.tv/your-voice-matters-the-state-of-design-survey-2025/)
- **UK rates (YunoJuno platform data)**: Film & Motion average day rate £364 (2022), £375 (2023), £391 (2024, +4%, about £49/hr). Motion Graphics Designers had the lowest average in the group at £376. — [YunoJuno](https://www.yunojuno.com/freelancer-rates-report/film-motion); [YunoJuno motion graphics](https://yunojuno.com/freelancer-rates-job-role/motion-graphics)
- **UK contract adverts**: median £388/day for remote/hybrid motion designer contracts (6 months to 1 May 2025). — [ITJobsWatch](https://www.itjobswatch.co.uk/contracts/work%20from%20home/motion%20designer.do)
- **Client and deliverable mix, product marketing (2026)**: SaaS videos average about 1:15–1:18. Verticals in the sample: fintech 9, devtools 6, productivity/AI/CX/martech/enterprise 4 each, other 65. — [Advids](https://advids.co/blog/ui-animation-motion-design-trends)
- **Hiring**: job posts increasingly ask for AI-tool experience (r/MotionDesign OP, via mirror snippet). A UK agency advertised a "Generative AI Motion Designer" who can make work "better, not just faster". — [r/MotionDesign mirror](https://reddit.birdcat.cafe/r/MotionDesign/comments/1kqlo1w/aí_in_motion_design); [Prolific North](https://www.prolificnorth.co.uk/job/generative-ai-motion-designer/)
- **Brand motion at a top agency**: After Effects daily, Figma for sketching and slides; Cavalry is of interest. — [Wolff Olins](https://wolffolins.com/news/inside-wolff-olins-yiting-nan-on-motion-design)

### Inferences
- There is no fresh census. The defensible picture is that After Effects is still the default seat, with spend on top in plugins (Red Giant $639/yr; easing/import tools $40–$75) and templates (Envato subscription). A new tool competes with AE + plugins + templates + Frame.io, not with AE alone.
- UK freelance motion rates around £375–£400/day, with motion graphics at the low end of film/motion roles, suggest execution-heavy motion work is price-sensitive. Commentary (low reliability) says templated explainers, social ads, kinetic type and product teasers face price pressure first (see §6).

### Gaps
- No 2024–2026 global survey of motion designers' tools, rates, client types or deliverables was found (SoM, Motion Hatch, Stash results all missing).
- No US day-rate data for 2025–2026.
- No data on the share of work by client type (agency, in-house, broadcast, product/SaaS, social).

---

## 6. Attitudes to AI: what motion designers want automated vs. refuse to hand over

### Takeaway
The working consensus is that AI is fine for exploration, roto/greenscreen, upscaling and repetitive setup, and that generated assets are "underwhelming" for production. They are hard to make production-ready and hard to revise when the client gives notes. Taste, intent and timing decisions stay human: "taste" was SoM's 2025 headline. Broad creator surveys show high AI use (86%) together with strong concern about training on their work (69%) and unreliable output quality (34%). Industry executives expect job consolidation.

### Cited Findings
**Practitioner voices**
- r/MotionDesign thread "AI in motion design" (date not visible; mirror snippet):
  - a professional called AI "really nice when it works" but "generally underwhelming and not the magic bullet"
  - AI assets must be "made production ready", which takes time
  - client changes become harder to handle with AI assets
  - one commenter uses Runway for greenscreen and roto
  - another says most good AI video is cleaned up in After Effects
  - the OP notes job posts asking for AI-tool experience

  — [r/MotionDesign mirror](https://reddit.birdcat.cafe/r/MotionDesign/comments/1kqlo1w/aí_in_motion_design) (fetch returned 404; content from search snippet only)
- SoM 2025 review consensus: AI has made **taste** the most valuable asset. Technically polished visuals are being commoditised, while curation, refinement and emotional resonance stay human. The hosts acknowledged "fear" and "short-term turbulence". — [School of Motion EOY 2025](https://schoolofmotion.com/blog/eoy2025)
- Wolff Olins' motion lead: AI may open "new possibilities for iteration and exploration", but "the human eye and taste will still be essential." — [Wolff Olins](https://wolffolins.com/news/inside-wolff-olins-yiting-nan-on-motion-design)
- Already Been Chewed (studio tour, SoM): covers how the team handles new tools, changing client expectations, and where experience, taste and fundamentals fit. — [School of Motion](https://schoolofmotion.com/blog/already-been-chewed-next-gen-studio-tour)
- Vendor view (Magic Hour, AI tool vendor): motion designers "rarely want fully automated videos". They want help with motion exploration, background movement and repetitive setup. — [Magic Hour](https://magichour.ai/blog/ai-tools-for-motion-designers)
- Videobolt (template vendor) describes AI as "common but inconsistent", used to generate parts of a project combined with human direction and animation. — [Videobolt](https://blog.videobolt.net/post/top-motion-graphics-trends-2026)

**Survey data**
- Adobe Creators' Toolkit Report:
  - Sample: 16,000+ creators, 8 countries, Harris Poll, Sept 2025, released 28 Oct 2025. **Mostly emerging/semi-pro, Gen Z and Millennial creators, not motion pros.**
  - Adoption: 86% use creative gen AI; 60% use more than one tool.
  - Current uses: editing, upscaling and enhancement 55%; generating assets 52%; ideation 48%.
  - Wanted from agentic AI: automating repetitive tasks 51%, brainstorming 50%; 85% would consider AI that learns their style.
  - Concerns: 69% fear unpermitted training on their content; cost 38%; **unreliable output quality 34%**; unclear training 28%.
  - Adobe's framing: human-in-the-loop, with creative decisions "firmly in the creators' hands".

  — [Adobe newsroom](https://news.adobe.com/news/2025/10/adobe-max-2025-creators-survey); [Adobe PDF](https://news.adobe.com/news/downloads/pdfs/2025/10/10282025-inauguraladobecreatorstoolkitreport.pdf)
- Animation Guild / CVL Economics (survey of 300 entertainment executives, Nov–Dec 2023, published Jan 2024):
  - 75% said gen AI had supported eliminating, reducing or consolidating jobs in their division.
  - About two-thirds expect consolidation of job titles over 2024–2026.
  - Only 26% think their workforce is prepared.
  - About 203,800 US jobs face "significant disruption".
  - Sound designers and 3D modelers are named among the most vulnerable roles.

  — [AWN](https://awn.com/news/animation-guild-shares-generative-ai-economic-impact-study-results); [Cartoon Brew](https://www.cartoonbrew.com/tech/union-study-says-generative-ai-will-disrupt-204000-jobs-three-years-237495.html)

**Signals on code-generated motion (low reliability, relevant to aurmotion's approach)**
- A startup newsletter (MEAN CEO, Oct 2026) says templated explainers, social ads, kinetic type, product teasers and internal promos face price pressure first, while senior creative direction and high-concept brand work face less. It cites YouTube demos of Claude Opus 5.5 producing motion graphics as code (HTML/CSS/JS) rather than with a generative video model. This is unverified commentary. — [MEAN CEO blog](https://blog.mean.ceo/?p=10946)

### Inferences
- **Want automated** (consistent across sources):
  - roto, keying and cleanup
  - upscaling
  - resizing and reframing for formats
  - versioning, localisation and personalisation (see Plainly)
  - repetitive setup (sequencing, rig scaffolding, file import)
  - first-pass exploration (moodboards, rough boards, animatic drafts)
- **Refuse to hand over:**
  - taste and curation
  - the specific timing and feel of motion (curves, holds, offsets)
  - final say on every frame the client sees
- **The core production fear is not quality alone but revisability.** An AI asset that can't take a client note ("make the logo land 4 frames earlier, keep everything else") is a liability. aurmotion's model fits this well: an editable intent document with deterministic re-render and stable hashes for untouched parts. It turns AI output into an editable project, not a flat video. This should be the main message to pros.
- Survey sentiment pairs high usage with distrust of output quality and of training provenance. A studio that shows its sources (licensed fonts, licensed SFX) and keeps the user in control of timing addresses the two biggest stated concerns.
- The fear of commoditisation for templated explainers, social ads and kinetic type is the same segment an AI studio would serve first. Pros will judge aurmotion by whether its output is distinguishable from template and generated slop, not by speed alone.

### Gaps
- Reddit (r/MotionDesign, r/AfterEffects) and X could not be read directly. Practitioner sentiment here rests on one mirror snippet plus podcast and interview summaries. A manual pass through Reddit threads is still needed for representative quotes.
- No motion-designer-specific AI attitude survey (2024–2026) was found. The Adobe survey covers creators broadly and the CVL survey covers executives.
- The SoM 2025 episode was summarised from its show page, not its audio or transcript. No verbatim quotes were captured.
- No quantified data on how much AI is used in real motion production pipelines (which stages, what share of hours).
