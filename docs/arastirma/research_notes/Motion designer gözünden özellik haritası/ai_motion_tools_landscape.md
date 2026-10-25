# AI-assisted motion graphics / motion design tools: competitive landscape (as of 2026-10-25)

Scope: motion-graphics-specific competitors and adjacent tools (Higgsfield itself is covered by another researcher). Research date: 2026-10-25. Older facts carry their date. Most "traction" numbers are vendor self-reports; most third-party reviews found are vendor/competitor blogs (eesel.ai, ChatCut, Sorceress), so they are flagged where used. Independent motion-designer opinion (Reddit, r/MotionDesign, YouTube) was hard to surface via search; what was found is listed under "What users say".

## 1. Prompt-to-motion-graphics tools (Hera, Claude Motion, Google Vids, Canva, startups)

### Takeaway
The prompt-to-motion-graphics category consolidated fast in 2025–2026 around one idea: the AI writes structured, editable animation (code, layers or parameters), not pixels. The biggest new entrant is Anthropic's **Claude Motion** (beta, Oct 8 2026), which is code-based, MP4-only, Team/Enterprise only and short-form. **Hera** (YC S25) is the most visible dedicated startup, with an API/MCP and multi-format output, but its editor gets weak reviews. A long tail of smaller players (Motion by Mosaic, Cracked, ChatCut, Clueso, open-source text-to-lottie, Motionly) shows the pattern is now widely copied.

### Cited Findings

**Claude Motion (Anthropic): direct, highly relevant adjacent product**
- Launched in beta on **October 8, 2026** for Claude **Team and Enterprise** plans, with Runway as a launch partner. It turns a prompt into a short animated explainer built from your own text, charts, shapes and images; "Claude writes the code that animates the content"; you can adjust it in the editor, revise through conversation, or download MP4 — [Runway announcement](https://runway.com/ko/news/company-news/runway-claude-motion)
- Official help center: makes short animations "built from the Motion template, such as explainers, animated charts, and product walkthroughs"; edit by chat (e.g. slow a scene, update a number) or directly in an editor; "Because each animation is code, changing one detail leaves the rest unchanged"; export **MP4 only**; saved in the Artifacts tab; private by default with Share; it "doesn't use a video generation model, so it doesn't create realistic footage or people"; usage counts toward plan limits, and longer or more complex animations use more — [Claude Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion)
- On by default for Team; off by default on Enterprise until an owner enables it under Organization settings > Artifacts; Enterprise can restrict it to groups with custom roles — [Claude Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion)
- Entry points: chat, `/motion`, the Output > Motion option, or a template in the Artifacts tab. Anthropic lists **Adobe, Descript, HeyGen, Higgsfield, invideo, Luma AI and Runway** as places to continue a Motion animation, with **Canva and Captions "coming soon"** — [eesel.ai (citing Anthropic)](https://eesel.ai/blog/claude-motion)
- Launched alongside Claude Dashboards; Docs, Slides and Design left beta the same day. Anthropic did not publish maximum clip length, resolution, aspect ratios or frame rate — [eesel.ai](https://eesel.ai/blog/claude-motion); [borncity (German press)](https://borncity.com/news/anthropic-startet-claude-motion-30-sekunden-clips-aus-geschaeftsdaten/), which describes the output as "30-second explainer clips"
- Pricing per eesel's reading of Anthropic's pricing page: not on Free/Pro/Max; Team Standard about $20/seat/month annual ($25 monthly); Enterprise $20/seat/month plus usage at API rates. No per-animation cost is published — [eesel.ai](https://eesel.ai/blog/claude-motion)
- Runway's suggested follow-on uses include reformatting a 16:9 explainer into vertical or square versions and localizing voiceovers *inside Runway*. This implies Motion itself does not market multi-format or localization — [Runway](https://runway.com/ko/news/company-news/runway-claude-motion)

**Hera (hera.video): dedicated AI motion-design startup**
- Positioning: "Your AI Motion Designer"; "Turn any idea or prompt into polished, editable animation"; "Prompt to change anything"; edit "scene by scene"; "hundreds of templates"/"100+ templates"; backed by Y Combinator; Product Hunt "Top Post" badge — [hera.video](https://hera.video)
- YC profile: launched May 2025, "100k waitlist signups in 8 weeks", "doubling revenue monthly" (self-reported) — [YC via search summary](https://ycombinator.com/companies/hera-video). Company: founded 2025, San Francisco, ~$500K raised, 3 FTEs, 448K web traffic (period unstated) — [Airframe analysis, Sep 26 2026](https://www.airframe.ai/product/hera-video/analysis). Funding figures conflict across aggregators — [extruct](https://www.extruct.ai/hub/hera-video-funding); [Preqin](https://www.preqin.com/data/profile/asset/hera-video--inc-/769925)
- API/MCP (official docs): `create_video` takes a prompt, **1–10 output configs per job** (format `mp4`/`prores`/`webm`/`gif`; aspect `16:9`/`9:16`/`1:1`/`4:5`; fps 24/25/30/60; resolution 360p–**4k**), `duration_seconds` 1–120, up to 5 reference images, a reference video, a `style_id` "for consistent branding", a `parent_video_id` (video or template as base) and uploaded assets (images, video, audio, fonts, CSV up to 10 MB). There is a one-line Claude Code MCP install — [Hera MCP docs](https://docs.hera.video/mcp-server.md); [Hera docs index](https://docs.hera.video/llms.txt)
- Per eesel (Oct 2026): Hera uses "AI-generated code", you edit scene by scene or re-prompt, pricing is not published (shown after sign-up), and there is "No Lottie or After Effects export yet" — [eesel.ai alternatives](https://www.eesel.ai/blog/claude-motion-alternatives)
- Earlier directory summaries: accepts images for inspiration, custom SVGs and CSV for graphs; exports MP4, GIF and transparent MOV; brand kits (saved colors, fonts, logos) — [extruct](https://www.extruct.ai/hub/hera-video/); [Software Advice](https://www.softwareadvice.com.au/software/662455/Hera-Your-AI-Motion-Designer)
- Criticism: "Multiple public reviewers report editability problems and unreliable basic controls, including an alignment issue"; "Some reviewers call outputs amateur or outdated in style"; waitlists and slow responses; no SOC 2/SSO; small Trustpilot sample "predominantly negative" (not representative) — [Airframe](https://www.airframe.ai/product/hera-video/analysis). Precise spacing and alignment may still need a timeline editor — [everydev.ai](https://www.everydev.ai/tools/hera)

**Other 2025–2026 prompt-to-motion startups and tools**
- **Motion by Mosaic** (Product Hunt May 19 2026, hunted by Garry Tan, 194 upvotes, #6 of the day): a "video agent for tasteful motion design" that takes prompts plus links, X threads, videos and references, then researches, storyboards and creates explainers, launch videos and logo animations. You edit elements directly (resize, drag, modify) or by chat "without regenerating whole scenes". Early access; export formats and pricing not stated — [hunted.space mirror of PH](https://hunted.space/product/motion-8)
- **Cracked (YC S24)**: "AI motion graphics copilot": create animations from text and keep refining — [innolope](https://innolope.com/pulse/startups/69158ac5f915b3ab4c71aeeb)
- **Lottielab Magic Animator** (beta since Jul 9 2025; beta 2.0 Oct 2025): one-click animation generation *from Figma files*, described as "the first AI tool that generates editable animations directly from your Figma files"; exports GIF, Lottie, MP4 — [hunted.space](https://www.hunted.space/product/lottielab/launches/magic-animator-beta); [AlternativeTo, Oct 2025](https://alternativeto.net/news/2025/10/lottielab-launches-magic-animator-beta-2-0-on-figma-with-speed-and-ui-upgrades)
- **ChatCut** (an AI video editor with a motion-graphics module): titles, lower thirds, callouts, charts and diagrams from templates or a description; "Design Styles" guide colors, fonts, logos and motion; graphics are structured and editable on the timeline (exposed properties editable on Desktop 0.3.13+); export each graphic as ProRes 4444 `.mov` with alpha (Pro); Premiere/DaVinci XML and CapCut draft handoff — [ChatCut blog, Apr 29 2026, reviewed Oct 14 2026](https://chatcut.io/blog/ai-motion-graphics-generator)
- **Clueso**: motion graphics with a Properties panel (duration, timing, background) plus an "Ask AI to edit" box — [Clueso docs](https://help.clueso.io/elements/motion-graphics.md)
- **text-to-lottie (diffusion.studio, YC F24)**: open-source (MIT) agent skill (`npx skills add diffusionstudio/lottie`). The agent writes per-scene Lottie JSON, and a local player live-reloads it. Exports JSON or imports to After Effects. Created Jun 4 2026, about 5.6k stars. Limits: needs a skills-capable coding agent, quality depends on grounding with assets, defaults expose only background color controls, bounded by Lottie's feature set — [GitTrend](https://gittrend.io/repo/diffusionstudio/lottie)
- **Motionly** (open source, PH Jul 23 2026, 87 upvotes): AI produces structured, "editable, diffable" `.motion` files you refine in a visual timeline or in code; relation to Lottie unanswered — [hunted.space](https://hunted.space/product/motionly)
- **Remotion + Claude Code**: Remotion ships official Agent Skills that encode its best practices for coding agents. One source says the hosted MCP is superseded by skills — [mer.vin, May 2026](https://mer.vin/2026/05/remotion-agent-skills-install-remotion-dev-skills-for-claude-code-and-cursor/); [horadecodar](https://horadecodar.com.br/?p=44180). Remotion licensing per eesel: free for up to 3 people, $25/seat/month for teams of 4+, plus a terminal and coding agent — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)
- **Motion Canvas**: third-party agent skills let an agent control a project through a Vite plugin, seek frames and take screenshots (early 2026) — [skills.sh](https://skills.sh/videozero/skills/motion-canvas-agent)
- **Research precedents**: LogoMotion (arXiv 2024), "visually-grounded code synthesis" for creating and editing logo animation — [arXiv](https://arxiv.org/html/2405.07065v2); OmniLottie (CVPR 2026), which generates vector animation from Lottie tokens (research code) — [cnb.cool](https://cnb.cool/ai-models/OmniLottie)

**Canva (Magic Animate, Video 2.0, Cavalry into Affinity)**
- Magic Animate analyzes a design and applies motion and transitions across the whole design in one step. It is mainly for presentations and slides — [Sorceress (competitor blog, secondary)](https://sorceress.games/blog/canva-ai-animation-generator-for-game-ready-motion). Canva's own page returned 403 to fetch.
- Canva's "Create a Video Clip" text-to-video is powered by Google Veo 3, capped at 8 s with synced audio (secondary source) — [Sorceress](https://sorceress.games/blog/canva-ai-animation-generator-for-game-ready-motion). "Video 2.0" (Oct 2025) is a reimagined editor that works from templates or generates from a prompt — [PCWorld](https://www.pcworld.com/article/2958139/canva-integrates-ai-infused-creative-operating-system-across-its-lineup.html)
- **Feb 23 2026: Canva acquired Cavalry** (2D motion tool; to extend Affinity with motion editing, "a complete professional suite spanning photo, vector, layout, and now motion editing") **and MangoAI** (RL for video ad performance, ex-Netflix founders). Affinity has had 5M+ downloads since its free relaunch. Canva closed 2025 at $4B annualized revenue, 265M+ users and 31M paid — [TechCrunch](https://www.techcrunch.com/2026/02/23/canva-acquires-startups-working-on-animation-and-marketing/)
- Canva Create 2026 (Apr 16, LA): "Canva AI 2.0" (conversational design) and Affinity integration — [libecity (Japanese blog)](https://library.libecity.com/articles/01KPDX49MA96AT6EHJ5Z878QV8). A LinkedIn post claims an Affinity–Claude integration that builds reusable scripts from a task description (unverified) — [LinkedIn](https://pe.linkedin.com/in/kuro-pe). Canva released its first image generation model on Oct 22 2026 — [TechCrunch headline](https://techcrunch.com/2026/10/22/canva-releases-its-first-image-generation-model)
- Per eesel: Canva Pro $144/year; "Preset motion applied to designs, plus hand-drawn paths"; "Presets don't redraw data the way coded charts do" — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)

**Google Vids / Flow**
- The only Vids-specific motion data found is from **May 2025**: Veo 2 in Vids, output capped at 720p, 24 fps, 16:9 and 8 s — [AlternativeTo, May 2025](https://alternativeto.net/news/2025/5/google-vids-adds-deepmind-veo-2-video-generation-with-new-editing-tools). Veo in early 2026 gained Lite/Fast/Quality tiers, Scene Extension, 4K upscaling, native audio and first/last-frame control — [deeka.ai (secondary)](https://deeka.ai/blog/veo-ai-in-2026-google-s-video-generator-explained-features-pricing-how-to-use-it). These are generative-pixel features, not editable motion graphics.

### Inferences
- The "code-as-the-animation" idea that aurmotion is built on is now validated *and* contested. Anthropic itself ships it (Claude Motion), and so do Hera ("AI-generated code") and the OSS agent-skill crowd (text-to-lottie, Remotion skills, Motion Canvas skills). Being code-based is no longer a differentiator by itself. What differs is *quality of motion*, *editing UX* and *what the code is grounded in* (constraints, tokens, measurement).
- Claude Motion's scope (short business explainers and charts, MP4 only, enterprise seats, Artifacts editor) leaves the craft and pro end open: kinetic type, logo reveals, brand systems, multi-format, alpha/ProRes and editable exports. Its launch-partner handoff list (Runway, Higgsfield, Adobe and others) shows Anthropic treats Motion as a *front end* that hands off to finishing tools, not as a pro motion tool.
- Hera's API surface (multi-output per job, `style_id`, `parent_video_id`, 4K, 4:5 and 9:16) is the closest public spec to a "brand-consistent motion factory". Its reviews point to editor reliability and taste as the weak points, which are exactly aurmotion's stated strengths.

### Gaps
- Kapwing: no 2025–2026 motion-graphics AI information was found in this pass.
- Google Vids / Flow 2026 motion-graphics features: not found. Only 2025 Vids limits and generic Veo info.
- Hera pricing (unpublished; /pricing returns 404), and confirmation of Lottie/AE export status beyond eesel's claim.
- Claude Motion: max length, resolution, aspect ratios, fps and editor controls are unpublished. No professional motion-designer review found yet (only about 2.5 weeks old).
- Fable (fable.app): the domain did not resolve on 2026-10-25 (`getaddrinfo ENOTFOUND`). A Lottielab post from Oct 2024 says Fable was shutting down — [Lottielab](https://lottielab.com/blog/fable-alternatives) — while cached "Prism" pages describe an AI motion studio with "Lenses" and influence sliders — [fable.app/prism (search snippet)](https://fable.app/prism). Current status unresolved.

## 2. Pro motion tools adding AI (After Effects, Cavalry, Jitter, Rive, LottieFiles, Linearity, Figma, Spline, Theatre.js)

### Takeaway
Every serious pro tool now has an in-app agent. The agents differ in *what they write*. After Effects: expressions and project organization, plus Firefly generation (beta). Rive: Luau scripts with diffs. Figma: keyframes grounded in components and tokens. LottieFiles: full layered Lottie animations plus state machines and themes. Jitter: reusable custom effects. The pattern is "AI drafts, human finishes on a real timeline". Canva bought Cavalry and made it free, which reshapes the pro 2D procedural tier.

### Cited Findings

**Adobe After Effects (v26.x, 2026)**
- AI Assistant (beta): natural-language requests carried out inside the project from a prompt bar. It can read an expression back in plain English, write one from a description, and explain errors. It can organize folders, work with compositions and text layers, and "generate images and video with Adobe Firefly and partner models". Help pages updated mid-Aug 2026 — [Adobe HelpX overview](https://helpx.adobe.com/after-effects/desktop/work-with-after-effects-ai-assistant/after-effects-ai-assistant-overview.html); [Use AI Assistant](https://helpx.adobe.com/after-effects/desktop/work-with-after-effects-ai-assistant/use-after-effects-ai-assistant.html)
- IBC 2026 (blog dated Sep 8 2026): the assistant reorganizes entire projects, repairs broken expressions and "Create[s] new expression rigs with natural language – no code writing required", working across the whole project, not just the active comp. Premiere's beta "Generative Media Tool" generates video, SFX, soundscapes and music on the timeline — [ProVideo Coalition](https://www.provideocoalition.com/adobe-video-ibc-2026-announcements/amp/)
- 26.3 (June 2026): Depth of Field in Advanced 3D, copy/paste Illustrator and SVG, updated Mask Tracker, Curl Noise, "Find variable fonts by axis", Frame.io V4 panel. In beta: editable text from Illustrator files, Contour Paint, Object Matte disk caching and others — [ProVideo Coalition AE Portal Aug 2026](https://www.provideocoalition.com/after-effects-portal-august-2026/). Object Matte (AI rotoscoping) arrived in 26.2; 26.5 (Sep 2026) is mainly performance; 2026 also brought parametric 3D meshes and variable font animation — [CGChannel (search summary)](https://www.cgchannel.com/?p=178609)
- Third-party AE agents exist: the "Atom app", a "Claude/Higgsfield extension" and a custom agent by Davey Design — [ProVideo Coalition](https://www.provideocoalition.com/after-effects-portal-august-2026/). Per eesel: AE single app $22.99/month, and "Adobe's Claude connector doesn't cover After Effects" — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)

**Cavalry (now Canva)**
- Cavalry 2.7 (Apr 16 2026): joined Canva in Feb 2026; "paid Professional features are now free"; Canva account sign-in required; legacy accounts stop at 2.6.1. Cavalry 2.6 (Feb 2026): V8 12.4 JS engine, Backdrops and Mini-Map in the dependency graph, soft-body and concave collision shapes, a Mesh solver for organic growth — [Cavalry 2.7 notes](https://cavalry.studio/docs/tech-info/release-notes/2.7/2-7-0-release-notes/); [2.6 notes](https://cavalry.studio/docs/tech-info/release-notes/2.6/2-6-0-release-notes/)
- No Cavalry AI features found in release notes through 2.7.

**Jitter**
- AI Brainstorm (Nov 25 2025): pick a mood (playful, bold, soft, elegant, cinematic) to generate a draft — [Jitter changelog](https://jitter.video/changelog/2025-11-25-ai-brainstorm/)
- "Animate with AI" (May 13 2026): select a layer or group, describe an effect (examples: dithering, pixelated, fluted glass, ripple, glitch transition, 3D rotation, card flip), and Jitter builds a reusable "creative tool". Refine by re-prompting or by manual parameters, reuse across files, share with team. The output type (code, shader or keyframes) is not disclosed — [Jitter changelog](https://jitter.video/changelog/2026-05-13-animate-with-ai/); [search summary](https://thomas.jitter.video/changelog/2026-05-13-animate-with-ai/)
- Per eesel, Jitter "runs on Claude Opus 5.5 inside the tool" (unverified against Jitter) — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)
- Pricing tiers Free/Pro/Max/Ultra/Enterprise, per editor. Free: 720p/30fps, Video/GIF/Lottie, limited AI credits. Pro: 1080p/60fps, ProRes, WebM. Max: transparent, frame-by-frame, batch, 4K/120fps, Brand Kits, 2x Pro AI credits. Ultra: 3x Max AI credits. Enterprise: SSO/SCIM. Real-time collaboration and comments on all tiers; Figma import on all tiers. Prices were not rendered on the page — [Jitter pricing](https://www.jitter.video/pricing). eesel cites Pro at $15/editor/month annual — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)

**Rive**
- Scripting launched Jan 13 2026: Luau inside the editor with typed protocols (Node, Converter, Layout, Test, PathEffect). It enables procedural animation (particles, noise, springs, physics), custom drawing, custom layouts and data/View Models. The open-source C++ runtime ships to web, iOS, Android, Unity and Unreal — [Rive blog](https://rive.app/blog/scripting-is-live-in-rive)
- AI Coding Agent: generates scripts, responsive layouts, data models "and even animation", shows inline diffs with accept/reject, and runs on credits ($1 credit = $1 usage; Voyager includes $20/seat/month, Enterprise $40/seat/month). Zero data retention with the LLM provider. Docs say "Always review code generated by the AI Coding Agent" — [Rive AI agent docs](https://rive.app/docs/editor/ai-agent); [Rive blog](https://rive.app/blog/scripting-is-live-in-rive)

**LottieFiles: Lottie Creator 2.0 + Motion Copilot**
- Motion Copilot builds an editable animation (shapes, colors, gradients, shadows, keyframes) as "real layers on a timeline, not a locked video". Also: Prompt to Vector, Prompt to State Machines, Prompt to Themes (dark, light and branded variants in one dotLottie), and Lottie Creator MCP / Web MCP so external AI tools can build and edit. Graph editor, spring curves, physics simulator, motion paths. Export Lottie JSON, dotLottie, GIF, MP4, MOV, WebM. Motion Tokens (data binding), Motion System (shared presets, easing, colors, fonts), real-time cloud collaboration. Free tier: 5 exports (page schema elsewhere says 50; conflicting). Vendor-claimed "16 million+ designers and developers from over 280,000 companies" — [Lottie Creator page](https://lottiefiles.com/lottie-creator)
- Lottie Creator 2.0 on Product Hunt Jul 28 2026: "After Effects for the web, built on Lottie", 382 upvotes, #3 Product of the Day — [Product Hunt / search summary](https://www.producthunt.com/p/lottiefiles/lottie-creator-2-0)

**Figma Motion (Config, Jun 24 2026)**
- A Motion mode on the canvas: timeline, independent keyframes (position, scale, rotation, opacity), auto-keyframing, presets (fade, move, scale) that stack or sequence; custom styles "coming soon". Time-based comments. Animated components carry motion across files; **motion variables (e.g. easing) with modes** update every referencing animation; shader properties are keyframable — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/)
- Figma agent: "describe the motion you want, and the agent builds keyframes grounded in components and tokens"; several prompts run at once; the agent "can critique work" (e.g. an animated banner). Bezier and spring easing per keyframe; spring stored as normalized bounce 0–1 in the API — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/); [Figma Motion page](https://www.figma.com/motion/); [Figma plugin API (beta)](https://developers.figma.com/docs/plugins/api/Motion/)
- Export MP4, GIF, SVG, WEBM. Dev Mode copies code as CSS, JSON, React or motion.dev, and MCP shares full motion context with coding agents. **No Lottie mentioned.** Open beta: Starter gets limited exports; design-system integration and the motion agent require paid plans. 3D z-axis transforms "coming soon" (waitlist) — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/)
- Code layers (early access July 2026) turn any layer into an interactive code layer by click or prompt — [CMSWire](https://www.cmswire.com/digital-experience/figma-launches-code-layers-motion-at-config-2026/)

**Linearity Move**
- Auto Animate (artboards as keyframes, marketed as one-click static-to-animated) is now **deprecated and no longer available**, per Linearity's own user guide — [Linearity Academy](https://www.linearity.io/es/academy/move/mac/user-guide/animate-mode/auto-animate/); [launch-era press claims](https://siliconcanals.com/linearitys-ai-motion-graphics-tool/)

**Spline (Omma)**
- Omma (Mar 24 2026): an AI canvas that turns prompts into interactive 3D websites and apps. Parallel agents handle code, 3D mesh (`/3d` produces an optimized GLB) and images, and everything stays editable in Spline tools. Spline claims 3M+ designers. Pricing conflicts ($29 vs $39 Pro) — [createwith](https://www.createwith.com/tool/spline/updates/spline-launches-omma-for-ai-built-3d-websites-and-apps); [abduzeedo](https://abduzeedo.com/node/89194); [rar.design, Jul 2026](https://rar.design/posts/spline-omma-ai-complete-guide)

**Theatre.js**
- No 2026 status found. A 2024 mirror said development moved private pending 1.0; the latest public version seen is 0.7.2 — [docs](https://docs.theatrejs.com/); [gitee mirror](https://gitee.com/DannyJones/theatre)

### Inferences
- The agent's *output target* is the strategic choice. AE targets expressions (it automates the old tool). Rive targets typed scripts with diffs (it treats code as a design material). Figma targets keyframes bound to tokens (motion as part of the design system). LottieFiles targets full layered Lottie (a portable runtime format). aurmotion's equivalent (intent document + constraints + code primitives) sits closest to Figma's token-grounding and Rive's typed scripts, but adds a timing solver none of them describe.
- Inline diffs with accept/reject (Rive) and "critique" (Figma agent) are emerging review primitives. Figma's motion variables with modes are the nearest public analogue to aurmotion's motion tokens.
- Figma Motion's lack of Lottie export, and Hera's lack of Lottie/AE export, suggest interchange is still an unsolved seam. LottieFiles leans into it (MCP, dotLottie themes and state machines).
- Canva making Cavalry free and putting it under Affinity removes price as a barrier for procedural 2D motion. Any paid pro-tier competitor must win on AI and craft, not on price.

### Gaps
- Adobe MAX 2025 / MAX 2026 motion-specific announcements were not retrieved. MAX 2026 timing relative to this date is unconfirmed.
- No evidence that Cavalry has shipped inside Affinity, or that Cavalry has AI features.
- Jitter's actual prices (page placeholders) and the model behind Jitter AI (eesel claim only).
- No independent quality benchmarks of any in-app motion agent.

## 3. Generative video tools with motion-design-relevant features (Runway, Kling, Seedance, Pika)

### Takeaway
Generative video tools touch motion design mainly as *finishers* (adding footage, restyling, reframing) and as *handoff targets* for code-based tools such as Claude Motion. No evidence was found that they produce brand-accurate typography, logos or editable graphics. Text and logo fidelity remains their known weak spot.

### Cited Findings
- Runway Aleph is an in-context video model: add, remove or replace objects, change environments, apply reference style, new camera angles, background removal. Reported weak points are consistency across shots and fast motion. Aleph 1 was deprecated Jul 31 2026 in favor of Aleph 2 (video-to-video restyle) — [atlabs review](https://www.atlabs.ai/blog/runway-aleph-review); [Runware](https://runware.ai/models/runway-aleph); [layer.ai](https://www.layer.ai/models/runway-aleph2)
- Runway positions itself as the place to *extend* Claude Motion animations: add generated video and images, edit clips by description, and assemble a longer cut with Runway Agent — [Runway](https://runway.com/ko/news/company-news/runway-claude-motion)
- Kling 3.0 Motion Control transfers movement from a reference video onto a still image (no text-only mode) — [MindStudio](https://www.mindstudio.ai/models/kling-v3-0-motion-control). Kling 2.x "struggles with text generation consistency" — [Fuser docs](https://docs.fuser.studio/docs/nodes/video/kling-3-0-motion)
- A vendor guide draws the category line: "AI video generators (Runway, Pika, Seedance) output a fixed video file you can't modify after the fact. AI motion graphics generators output a structured animation" — [ChatCut via search summary](https://chatcut.io/blog/ai-motion-graphics-generator); also eesel: generative video means "fixing a detail usually means regenerating the clip" — [eesel.ai](https://eesel.ai/blog/claude-motion)
- Luma AI (per eesel) is a finisher for Motion clips: "Reframes to other aspect ratios and exports HDR and EXR"; Plus $30/month — [eesel.ai](https://www.eesel.ai/blog/claude-motion-alternatives)

### Inferences
- For aurmotion, generative video is complementary (plates, textures, B-roll), not a competitor on brand graphics. The Claude Motion launch makes the "code-based graphics → generative finisher" pipeline an official, industry-endorsed pattern.

### Gaps
- Pika effects and Seedance motion control for text and logos: no reliable 2026 source found.
- No tested evidence of logo or letterform fidelity for Kling 3.0 or Aleph 2.

## 4. Editable output vs. flat video, and how revisions are handled

### Takeaway
The market has split cleanly. Pro and design tools (AE, Cavalry, Rive, Lottie Creator, Figma, Jitter) output editable layers, keyframes or code. Generative video outputs pixels. The new AI-native middle (Claude Motion, Hera, Mosaic, ChatCut) claims "editable" but mostly exports flat MP4/ProRes, with editability living only inside their own app. Revision handling ranges from "re-prompt the scene" to "change one value, rest unchanged". Nobody publicly *verifies* that untouched parts stayed identical.

### Cited Findings

**Competitive map (editing model / export / AI / pricing / target)**

| Tool | Editing model | AI features | Export | Pricing (as found) | Target user |
|---|---|---|---|---|---|
| Claude Motion | Code (inside a Claude artifact); chat or editor | Prompt → coded explainer from your data | MP4 only | Team/Enterprise only (~$20–25/seat) | Business teams, non-designers — [Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion); [eesel](https://eesel.ai/blog/claude-motion) |
| Hera | "AI-generated code"; scene-by-scene editor + re-prompt | Prompt/template → motion; API/MCP | MP4, ProRes, WebM, GIF; 16:9/9:16/1:1/4:5; up to 4K | Unpublished | Creators, small marketing teams — [Hera MCP docs](https://docs.hera.video/mcp-server.md); [Airframe](https://www.airframe.ai/product/hera-video/analysis) |
| Motion by Mosaic | Element-level editing + chat | Research → storyboard → motion | Not stated | Early access | Founders/creators — [PH mirror](https://hunted.space/product/motion-8) |
| Lottie Creator 2.0 | Real layers and keyframes | Motion Copilot, prompt → vector/state machine/themes, MCP | Lottie, dotLottie, GIF, MP4, MOV, WebM | Free create, 5 exports free | Product/UI designers, devs — [LottieFiles](https://lottiefiles.com/lottie-creator) |
| Figma Motion | Timeline keyframes, tokens/variables | Agent builds keyframes from text; critique | MP4, GIF, SVG, WebM; CSS/JSON/React/motion.dev code | Open beta; agent on paid plans | Product designers — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/) |
| Jitter | Layered canvas, timeline | AI Brainstorm, Animate with AI (custom effects), Image→Video | Video, GIF, Lottie, ProRes, WebM, transparent, 4K/120 | Free–Ultra per editor (~$15 Pro per eesel) | Designers, marketing — [Jitter pricing](https://www.jitter.video/pricing) |
| Rive | State machines + Luau scripts | Coding agent with diffs | Rive runtime (web, iOS, Android, Unity, Unreal) | Credits; $20–40/seat included | Interactive/product teams — [Rive docs](https://rive.app/docs/editor/ai-agent) |
| After Effects | Layers, keyframes, expressions | AI Assistant (beta): expressions, rigs, organization, Firefly gen | Full pro pipeline | $22.99/mo single app (eesel) | Pro motion designers — [Adobe HelpX](https://helpx.adobe.com/after-effects/desktop/work-with-after-effects-ai-assistant/after-effects-ai-assistant-overview.html) |
| Cavalry | Procedural 2D, JS | None found | Pro pipeline | Free (Pro features free since 2.7) | Pro procedural motion — [Cavalry 2.7](https://cavalry.studio/docs/tech-info/release-notes/2.7/2-7-0-release-notes/) |
| text-to-lottie (OSS) | Lottie JSON written by agent | Agent skill | Lottie JSON (→ AE import) | MIT | Developers — [GitTrend](https://gittrend.io/repo/diffusionstudio/lottie) |
| Remotion (+skills) | React code | Agent skills | Rendered video | Free ≤3 people; $25/seat 4+ (eesel) | Developers — [eesel](https://www.eesel.ai/blog/claude-motion-alternatives) |
| ChatCut | Structured graphics on a video timeline | Templates/description → graphics; agent revisions | ProRes 4444 alpha per graphic; XML | Pro for alpha | Video editors — [ChatCut](https://chatcut.io/blog/ai-motion-graphics-generator) |
| Runway / Kling / Luma | Pixels; regenerate or restyle | Generative video, motion control | Video | $12–30+/mo | Video creators — [eesel](https://www.eesel.ai/blog/claude-motion-alternatives) |

**Revision handling evidence**
- Claude Motion: "Because each animation is code, changing one detail leaves the rest unchanged"; chat edits such as "slow down the second scene" — [Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion); [eesel](https://eesel.ai/blog/claude-motion). eesel cites "update the date and swap the logo" as a two-minute request — [eesel review](https://www.eesel.ai/blog/claude-motion-review)
- Hera: "Prompt to change anything", edited scene by scene; `parent_video_id` lets a job build on a prior video or template — [hera.video](https://hera.video); [Hera MCP docs](https://docs.hera.video/mcp-server.md)
- Mosaic: change selections "without regenerating whole scenes". PH commenters asked how single-asset edits are isolated "without unintended changes elsewhere", whether version control or revert exists, and whether "taste" comes from a style library. One suggested a "style-memory panel" retaining brand notes and corrections — [hunted.space](https://hunted.space/product/motion-8)
- Figma agent: "adjust easing and timing, add properties, or redo an animation" — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/)
- Rive: inline diffs, accept/reject agent edits — [Rive blog](https://rive.app/blog/scripting-is-live-in-rive)
- Jitter: refine by re-prompt or manual parameters — [Jitter changelog](https://jitter.video/changelog/2026-05-13-animate-with-ai/)
- Lottie Creator: retime keyframes, adjust curves, restyle elements after Copilot; "preview matches the rendered output" — [LottieFiles](https://lottiefiles.com/lottie-creator)

### Inferences
- "Editable" is now a marketing table stake, but three levels exist. (1) Editable only by re-prompting inside the vendor (most AI-native tools). (2) Editable layers or params in the vendor's editor (Hera, Jitter, Mosaic). (3) Editable *portable* source (Lottie JSON, Rive file, AE project, React/CSS code). Few AI-native tools reach level 3.
- Precise, verifiable local revision ("make the logo 10% bigger and change nothing else"), with proof, is unclaimed. Claude Motion asserts it but publishes no mechanism. Mosaic's users explicitly ask for it, along with versioning. aurmotion's determinism and hash contract plus operation log could be marketed directly against this.

### Gaps
- No tool publicly documents numeric-precision revisions (e.g. "10% bigger", "slower ease") or before/after verification. Not confirmed absent, just not found.
- Hera's internal format (code vs params) is from secondary sources only.

## 5. Brand kits, templates, format resizing, localization, data-driven variants, collaboration

### Takeaway
Brand kits, templates and real-time collaboration are standard. Multi-aspect output exists (Hera natively, others via finishing tools). Data binding exists in runtime formats (Lottie Motion Tokens, Rive View Models, Hera CSV). Localization and true layout-aware reflow across formats are weakly covered: most tools either output fixed ratios or delegate reframing to a generative tool.

### Cited Findings
- **Brand kits/styles**: Jitter Brand Kits on Max+ — [Jitter pricing](https://www.jitter.video/pricing); Hera `style_id` "for consistent branding" and font upload — [Hera MCP docs](https://docs.hera.video/mcp-server.md); ChatCut "Design Styles" (colors, fonts, logos, motion) — [ChatCut](https://chatcut.io/blog/ai-motion-graphics-generator); Lottie Creator "Motion System" (shared presets, easing curves, colors, fonts) and Prompt to Themes (branded variants in one file) — [LottieFiles](https://lottiefiles.com/lottie-creator); Figma motion variables with modes and animated components — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/)
- **Templates**: Hera 100+ templates, "Use as template" — [hera.video](https://hera.video); Jitter released templates made with Animate with AI — [Jitter changelog](https://jitter.video/changelog/2026-05-13-animate-with-ai/)
- **Format resizing**: Hera outputs 16:9, 9:16, 1:1 and 4:5, up to 10 outputs per job — [Hera MCP docs](https://docs.hera.video/mcp-server.md); Claude Motion relies on Runway to reformat 16:9 into vertical or square — [Runway](https://runway.com/ko/news/company-news/runway-claude-motion); Luma reframes to other aspect ratios — [eesel](https://www.eesel.ai/blog/claude-motion-alternatives); Jitter's pricing page mentions no resize feature — [Jitter pricing](https://www.jitter.video/pricing)
- **Localization**: Claude Motion → Runway to localize voiceovers — [Runway](https://runway.com/ko/news/company-news/runway-claude-motion). No motion-graphics tool found advertising text localization with re-layout.
- **Data-driven**: Lottie Motion Tokens expose text, color, position and opacity for real-time data binding, and State Machines respond to data/events — [LottieFiles](https://lottiefiles.com/lottie-creator); Rive scripts fetch data into View Models — [Rive blog](https://rive.app/blog/scripting-is-live-in-rive); Hera accepts CSV for charts — [Hera MCP docs](https://docs.hera.video/mcp-server.md); Claude Motion builds from attached reports and data — [Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion); Jitter Max has batch export — [Jitter pricing](https://www.jitter.video/pricing)
- **Collaboration/review**: Figma time-based comments — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/); Jitter real-time collaboration and comments on all tiers — [Jitter pricing](https://www.jitter.video/pricing); Lottie Creator real-time cloud projects and private preview links — [LottieFiles](https://lottiefiles.com/lottie-creator); AE Frame.io V4 panel — [PVC](https://www.provideocoalition.com/after-effects-portal-august-2026/); Claude Motion sharing with up to 50 external invites per artifact (per eesel) — [eesel](https://eesel.ai/blog/claude-motion)
- **Admin/enterprise**: Jitter SSO/SCIM on Enterprise — [Jitter pricing](https://www.jitter.video/pricing); Rive ZDR and admin toggle — [Rive docs](https://rive.app/docs/editor/ai-agent); Claude Motion group restrictions — [Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion); Hera lacks SOC 2/SSO evidence — [Airframe](https://www.airframe.ai/product/hera-video/analysis)

### Inferences
- "Brand kit" in current tools means stored colors, fonts and logos. Figma's motion variables and Lottie's Motion System extend it to *motion* (easing, presets). A brand *motion signature* (measured timing, signature move, rhythm) enforced by the engine, which aurmotion's motion tokens and signature motion aim for, is not offered by anyone.
- Multi-format today is either fixed per-ratio rendering (Hera) or AI reframing of pixels (Runway, Luma). Constraint-based re-layout of the same intent across 16:9, 9:16 and 1:1 (re-flowing type, not cropping) appears unaddressed.

### Gaps
- Whether Hera's multi-aspect outputs re-layout or crop/letterbox is not documented.
- No source on localization (string swap + re-time + re-layout) in any motion tool.

## 6. What users (especially working motion designers) say

### Takeaway
Independent motion-designer sentiment is thin in searchable sources. What exists is consistent. AI is welcomed for grunt work (roto, expressions, organization, cleanup). Fully generated motion still "looks obviously AI-generated". Editability and control are what people praise in new tools. "Taste" is seen as the scarce asset. Early Claude Motion reactions are mostly about plan access, plus a worry about overused easing.

### Cited Findings
- r/MotionDesign: generated videos "are not that good" but improving; the commenter uses Claude for project management and code and Runway for greenscreen and roto; another says good AI video creators use After Effects to clean up mistakes (paraphrased) — [r/MotionDesign mirror](https://reddit.birdcat.cafe/r/MotionDesign/comments/1kqlo1w/aí_in_motion_design)
- A 2026 post seeking AI-assisted explainer motion graphics says everything tried "still ends up looking pretty obviously AI-generated" (paraphrase from search summary) — [reddit snapshot](https://reddit.sentinel-team.org/posts/1uidfej/snapshots/2026-07-02T21%3A43%3A35.23287Z)
- A C4D motion designer on LinkedIn worries the flood of AI tools creates "hyper-bespoke workflows that no one else can step into", and notes features usually reach existing tools within months — [LinkedIn](https://lv.linkedin.com/in/kristapsgriva)
- School of Motion's end-of-2025 review: as polished visuals get cheaper, "taste" is the most valuable asset — [School of Motion EOY 2025](https://schoolofmotion.com/blog/eoy2025)
- Vendor admission: "the gap between what AI can generate and what motion designers need is where most frustration lives" — [Magic Hour blog](https://magichour.ai/blog/ai-tools-for-motion-designers)
- Claude Motion early reactions on X: "@yevloop: wait so the animation is just code? ppl are gonna ship pitch decks that are 90% easing curves lol"; several requests for Max-plan access; a LinkedIn comment values editability and data verification; eesel notes Motion is "bad at inventing the creative idea" and works best with a clear brief — [eesel review](https://www.eesel.ai/blog/claude-motion-review)
- Reddit u/gutster_95 (on driving AE via a custom Claude MCP): AI handles repetitive edits well but struggles to "come up with its own ideas" — [eesel](https://eesel.ai/blog/claude-motion)
- Hera: Trustpilot sample mostly negative (editor usability, hard basic edits, low output quality, access issues); outputs called "amateur or outdated in style" — [Airframe](https://www.airframe.ai/product/hera-video/analysis)
- Motion by Mosaic PH: element-level editing called "the unlock everyone's been waiting for"; open questions about edit isolation, versioning and where "taste" comes from — [hunted.space](https://hunted.space/product/motion-8)
- Lottie Creator 2.0: 382 upvotes, 99 comments, #3 of the day — [Product Hunt](https://www.producthunt.com/p/lottiefiles/lottie-creator-2-0)
- A third-party AE AI-assistant observer: "designed to feel like a conversation", likely to matter "in the long run" — [PVC](https://www.provideocoalition.com/after-effects-portal-august-2026/)

### Inferences
- The recurring complaint ("looks AI-generated", "amateur/outdated style", "90% easing curves") is the slop problem aurmotion's philosophy targets. Tools that make generation easy without a taste or quality gate get this criticism. An explicit, measurable anti-slop layer (linters, critic, measured references) is a credible wedge with pros.
- Motion designers value AI that removes drudgery but keeps authorship and control. Element-level editing and diffs are praised, and "AI picks the idea" is distrusted.

### Gaps
- No direct r/AfterEffects or r/MotionDesign threads on Hera, Claude Motion, Figma Motion or Jitter AI were retrieved. No YouTube reviews (School of Motion, Ben Marriott) of these AI tools were found in this pass.
- No G2 review data retrieved for any of these tools.
- No 2026 School of Motion survey found (the latest real survey is 2019) — [SoM 2019 survey](https://schoolofmotion.com/blog/2019-motion-design-survey)

## 7. Synthesis: table stakes, differentiators, white space

### Takeaway
By late 2026, table stakes are: prompt-to-draft, editable result in an in-app editor, chat revisions, templates, brand kit, MP4/GIF/alpha export, common aspect ratios, and real-time comments. Differentiators are: portable editable source (Lottie, Rive, code), token/design-system grounding, data binding, diff-based review, API/MCP, and multi-output jobs. White space: verifiable local revisions, a measured motion-quality layer, constraint-based timing and layout reflow across formats, a brand *motion* signature, typography-grade kinetic type, audio-synced motion, and a pro-grade native desktop AI tool.

### Cited Findings
- Table-stakes evidence: prompt → editable draft (Hera, Claude Motion, Lottie Creator, Figma, Jitter, Mosaic) — [hera.video](https://hera.video); [Help Center](https://support.claude.com/en/articles/17454997-get-started-with-claude-motion); [LottieFiles](https://lottiefiles.com/lottie-creator); [Figma blog](https://www.figma.com/blog/introducing-figma-motion/); [Jitter](https://jitter.video/changelog/2026-05-13-animate-with-ai/); [Mosaic](https://hunted.space/product/motion-8). Brand kits/styles (Jitter, Hera, ChatCut) — [Jitter pricing](https://www.jitter.video/pricing); [Hera MCP](https://docs.hera.video/mcp-server.md); [ChatCut](https://chatcut.io/blog/ai-motion-graphics-generator). Collaboration and comments (Jitter, Figma, Lottie Creator) — sources above.
- Differentiator evidence: portable source (Lottie JSON/dotLottie, Rive runtime, CSS/React/motion.dev code from Figma) — [LottieFiles](https://lottiefiles.com/lottie-creator); [Rive](https://rive.app/blog/scripting-is-live-in-rive); [Figma blog](https://www.figma.com/blog/introducing-figma-motion/). Token-grounded agent (Figma) — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/). Diffs with accept/reject (Rive) — [Rive blog](https://rive.app/blog/scripting-is-live-in-rive). API/MCP with multi-output jobs (Hera), MCP (Lottie Creator, Figma) — [Hera MCP](https://docs.hera.video/mcp-server.md); [LottieFiles](https://lottiefiles.com/lottie-creator). Agent critique (Figma) — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/). Physics/spring tooling (Lottie Creator physics simulator, Rive scripts, Figma springs) — sources above.
- White-space signals: users ask for edit isolation, versioning and style memory — [Mosaic PH](https://hunted.space/product/motion-8). Output "looks obviously AI-generated" — [reddit snapshot](https://reddit.sentinel-team.org/posts/1uidfej/snapshots/2026-07-02T21%3A43%3A35.23287Z). "90% easing curves" worry — [eesel review](https://www.eesel.ai/blog/claude-motion-review). Claude Motion and Hera lack AE/Lottie export and rely on others for reframing and localization — [eesel](https://www.eesel.ai/blog/claude-motion-alternatives); [Runway](https://runway.com/ko/news/company-news/runway-claude-motion). Figma custom styles and 3D transforms still "coming soon" — [Figma blog](https://www.figma.com/blog/introducing-figma-motion/). Linearity's auto-animate was withdrawn — [Linearity](https://www.linearity.io/es/academy/move/mac/user-guide/animate-mode/auto-animate/)

### Inferences

**(a) Table stakes (a "great AI motion studio" is not credible without these)**
- Prompt → first draft in seconds, from text *and* attached material (data/CSV, images, SVG, logo, fonts, reference video).
- An editable result: select an element, then nudge, retime or restyle, plus chat revisions ("slow scene 2").
- Template/remix library and a brand kit (colors, fonts, logos).
- Export: MP4 (H.264), GIF, transparent (ProRes 4444 / alpha MOV / WebM), 1080p minimum and 4K at the paid tier, 24–60 fps.
- Aspect ratios 16:9, 9:16, 1:1, 4:5.
- Share links and time-stamped comments. Basic team workspace.

**(b) Differentiators (present in one or two leaders, not universal)**
- Portable, editable source out (Lottie/dotLottie, Rive, AE-importable, CSS/React code). Hera and Claude Motion lack it.
- Agent grounded in the design system: motion variables and tokens with modes (Figma), Motion System presets (LottieFiles).
- Review primitives for AI edits: inline diff with accept/reject (Rive); agent critique (Figma).
- Data binding and runtime interactivity (Lottie Motion Tokens and state machines, Rive View Models).
- API/MCP and batch/multi-output generation (Hera: 10 outputs per job; Jitter batch export).
- Reusable AI-generated effects or tools shared across a team (Jitter Animate with AI).
- Handoff ecosystem into finishing tools (Claude Motion's partner list).

**(c) White space (nobody does it well yet, based on what was found)**
1. **Verifiable local revisions**: "logo 10% bigger, nothing else changes", with proof (pixel/hash diff, before/after, op-log history). It is claimed (Claude Motion) and requested (Mosaic users), but no tool shows a mechanism. This maps directly to aurmotion's determinism, hash and operation-log contract.
2. **Measured motion quality / anti-slop gate**: no tool exposes motion linters, reference-measured timing or a critic that blocks generic easing. Figma's "critique" is the closest. User complaints ("obviously AI", "outdated style", "easing curves everywhere") show demand.
3. **Timing as constraints**: hug/fill/fixed, sequence/parallel, beat-snapping, solver-resolved retiming when text length or duration changes. No competitor describes a timing solver. Everyone exposes raw keyframes or opaque code.
4. **Layout-aware multi-format reflow and localization**: one intent rendered to 16:9, 9:16 and 1:1, and to other languages, with type re-flowed and re-timed rather than cropped or AI-reframed. Today this is fixed outputs (Hera) or pixel reframing (Runway, Luma).
5. **Brand motion signature**: brand kits stop at colors, fonts and logos. Nobody captures and enforces a brand's measured motion personality (signature move, rhythm, spring character) across outputs. Figma motion variables are a primitive step.
6. **Typography-grade kinetic type**: AE added variable-font animation and axis search. No AI-native tool markets serious type craft (variable axes, optical sizes, per-glyph motion with licensing hygiene). Unverified as absent; nothing found.
7. **Audio-aware motion**: Adobe generates SFX and music in Premiere (beta). No motion-graphics AI tool found that times motion to audio beats or derives SFX from motion events.
8. **Pro-grade, native desktop AI motion tool**: nearly all AI-native entrants are browser or chat artifacts (Hera, Claude Motion, Jitter, Lottie Creator, Figma, Mosaic). The desktop pro tools (AE, Cavalry) bolt AI on. A native macOS AI-first studio with a deterministic GPU renderer appears unoccupied.
9. **Round-trip with pro tools**: AI-native output that opens as an editable AE/Lottie/Rive project, and re-imports, is rare (text-to-lottie → AE is the main OSS example).

**Competitive-threat notes for aurmotion**
- Claude Motion is the most strategically important new fact. Anthropic now ships a first-party "Claude writes motion as code" product, with Higgsfield and Runway as handoff partners. aurmotion must clearly beat it on craft, editability, formats, brand and verifiable revisions, rather than on the core idea.
- Canva owning Cavalry (free) plus Affinity, and possibly Claude integration (unverified), could make a free, AI-assisted pro motion tool under Canva distribution (265M users).
- Figma Motion brings token-grounded motion to every product designer, which threatens UI-animation use cases specifically.

### Gaps
- Pricing for Hera, Jitter (exact), Lottielab (conflicting $12 vs $20), and Spline Omma (conflicting $29 vs $39) — [vijaytalksai](https://vijaytalksai.com/lottielab-pricing-explained/); [toolradar](https://toolradar.com/tools/lottie-lab/pricing); [rar.design](https://rar.design/posts/spline-omma-ai-complete-guide)
- No third-party quality benchmark comparing AI motion tools on the same brief. Any "who is best" claim would be inference.
- Kapwing, Pika and Google Vids/Flow 2026 motion features were not covered with reliable sources.
