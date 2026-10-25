# aurmotion internal inventory: shipped, planned, constrained, missing (as of main @ 3916500, 2026-10-25)

Scope: local repository only (`/Users/tuneay/dev/Studio`). "Source" links point to local files; line numbers are given where useful. Status words: ✅ done, ⏳ in progress, ⬜ not started (as written in the roadmap progress table). Product-flow release tags: S1 = first release, S2 = second wave, S3 = later (`docs/urun-akisi.md` header).

---

## 1. What exists today (shipped), and what a user can actually do end-to-end

### Takeaway
The deterministic engine core is real and heavily tested (document + solver + renderer + perception + desktop viewer/editor), but the user-facing "brief → finished film" loop is only a headless developer script: the brain can turn a brief into an accepted intent document and animatic (13 model calls, $2.07), the engine renders it through 9 final-video gates, and the desktop can open/play/scrub/directly edit it with version tree and hash proof. There is no AI panel yet (A7.4 running), no audio in exported video, no brand kit, no asset mastery, no raster image layers, and only ~11 primitives covering ~13 of 75 catalogued techniques.

### Cited Findings

**Overall state**
- `main` is green: 546 Rust tests; TS tests in `packages/ui` 57, `packages/sdk` 25, `directives` 29, `services/api-brain` 28(+32), `apps/desktop` 17, `apps/site` 22 — [koordinator-devir.md §3, line 40](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)
- Done phases/steps: A0; A1.1–A1.5 (A1 ✅); A2.1–A2.6 (M1 "first frame" closed 2026-10-24); A3.1, 3.1b, 3.2, 3.3, 3.3b; A4.0–A4.2; A6 design system; A7.1–A7.3; A8.2 code (live WorkOS test pending); P1, P3, P5, P6; P2 mostly; P4 partial (0008 added); P11 site first version — [koordinator-devir.md §3](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md); [yol-haritasi.md §6, lines 207–248](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- Milestones: M1 ✅; M2 (craft proof, no AI), M3 (AI proof incl. blind A/B vs Claude Motion), M4 (app with AI editing), M5 (closed beta) open — [yol-haritasi.md §1 milestones table](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

**Brief → film today (A4.2)**
- `services/api-brain` brain service: director, art director, motion designer roles, each on `claude-opus-5-5`; tool turns `compile`, `revise`, `apply`, `lint`, `telemetry`; engine core in WASM (`atelier-core`), film script runs in QuickJS sandbox; product-swap gate tested — [a4.2 report §1](/Users/tuneay/dev/Studio/docs/a4.2-duzeltme-dongusu-raporu.md); [a4.3 prompt header](/Users/tuneay/dev/Studio/docs/oturumlar/a4.3-yapay-zeka-kod-yazar.md)
- `scripts/film.ts` single command, no human in loop, route choice fixed to first route: 3 routes with typicality (`high`/`mid`/`low`), 5-shot list, product-swap gate 5/5, art director palette + identity ranges, motion designer 4 compile attempts → accepted document `d7fb2ca9…`, 14.4 s film, animatic; 13 calls, $2.07; 5 scenes, 20 layers (13 text, 5 grain gradient, 1 iris, 1 word swap) — [a4.2 report §6, lines 284–303](/Users/tuneay/dev/Studio/docs/a4.2-duzeltme-dongusu-raporu.md)
- The brain's `film-1` renders without `unsupported` and passes the final video's nine gates; finding: 338 Mbit/s at 1080p60 — [a3.3 report §1](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md)
- Agent files: `services/api-brain/src/agents/{director,art-director,motion-designer,loop,swap,structured,context}.ts` — repo listing
- Directives v1 (English): `directives/constitution.md`, `craft/{anti-slop,motion,composition,typography,sound}.md`, `roles/{director,art-director,motion-designer,editor,critic,judge}.md`, calibration harness and directive CI — repo listing; [ADR 0065/0066 index rows](/Users/tuneay/dev/Studio/docs/adr/README.md)

**Intent document and solver (A1)**
- Document stores intent and constraints; keyframes are solver output (ADR 0002); schema-bound event-sourced op log, not CRDT (ADR 0003); difference constraints + least solution (ADR 0018, 0027) — [ADR index](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Film root fields: `genre` (feature | brand), `narrative_contract`, `language` (drives `locl`, case mapping, line breaking), `canvas`, `fps`, `background` token, optional `tempo` (bpm, origin, beats per bar), `shutter`, `grain`, `timing` hug/fixed, `arrange` sequence/parallel — [spec/02-belge-modeli.md §1.1, lines 50–96](/Users/tuneay/dev/Studio/spec/02-belge-modeli.md)
- Beat snap is shipped in the solver: "greedy, forward-only snap to beat" (`crates/atelier-solver/src/snap.rs`) — [yol-haritasi.md §6 A1.3 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- Schema 2 (A1.5): `film.shutter`, `film.grain`, `table` data asset (content-hashed, typed columns, ADR 0089), spatial difference constraints `<layer>.x/y`, ten canvas lines incl. 5% safe area, `align`, `gap` (ADR 0088); explicitly "no `camera` and no `simulate`" in schema 2 (ADR 0087) — [ADR index rows 0087–0089](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Asset kinds in the spec: `font`, `image`, `video`, `audio`, `vector`, `table`; an asset without a hash is "requested but not supplied" and keeps the render gate closed (no fabrication) — [spec/02 §8, lines 283–293](/Users/tuneay/dev/Studio/spec/02-belge-modeli.md)

**Motion tokens (A1.4)**
- 12 tokens in `crates/atelier-motion/library/atelier.motion@1.json`: `spring.smooth|calm|snappy|momentum|bouncy|interactive`, `ease.glide|exit|layout|system_enter|system_exit|system_standard` — jq on the library file
- Springs use Apple's perceptual model (T, bounce): stiffness=(2π/T)², damping=(1−b)·4π/T; default `spring.smooth` T 0.5 s b 0; `bouncy` only for reward/hero, ≤1 per scene; measured beziers from 0007 (`ease.glide` cubic-bezier(0,0.25,0,0.95) ~600 ms; `ease.exit` exponential τ≈125 ms; `ease.layout` 586–700 ms) — [mimari.md §3.2](/Users/tuneay/dev/Studio/docs/mimari.md)

**Primitives (A3.3 + P5)**
- Contracts in `crates/atelier-motion/primitives/`: `solid@1`, `mark@1` (slots cover, push), `text@1` (enter/exit: T70 type-and-glide, T69 momentum exit, T17 collapse edges, T01 bridge mask), `text@2` (T05 accent settle), `word_swap@1` (swap_in/out; T13, T69, T71), `iris@1` (T14), `grain_gradient@1/@2` (T04 shader), `cursor@1` (enter/exit/move/press/turn; T06), `focus@1` (push/release; T18 adjustment layer), `burst@1` (first code-backed primitive: radial rays, T43) — repo listing + jq; [mimari.md line 229](/Users/tuneay/dev/Studio/docs/mimari.md)
- Channels drawn: translate, scale, rotate, Gaussian blur, mask (circle, rect, glyph-edge mask), color mix, opacity, content; group clip; all on the CPU reference too (ADR 0084) — [a3.3 report §1](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md); [ADR index 0084](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Every engine constant is measured from a reference clip (e.g., T70 333/67/133 ms rhythm from 0007; T06 cursor "nudge, not squash" from 0001) and shown side by side in strips; designer signature still pending — [a3.3 report §3, §8](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md)
- Code primitives: QuickJS-ng sandbox (fresh runtime per call, fuel 1,000 interrupts, 16 MiB memory, seeded `Math.random` only, poisoned clock/file/network names), TypeScript compiled at authoring time, WGSL modules validated with naga, shader node ABI with 32 value slots — [ADR index 0045–0047, 0071](/Users/tuneay/dev/Studio/docs/adr/README.md); [yol-haritasi.md §6 P5 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- Code primitive outputs today: `opacity`, `scale`, `translate`, `content` (vector drawing); `rotate`, `blur`, `mask` are `unsupported_channel` for code primitives — [p9 prompt, A3.3 note](/Users/tuneay/dev/Studio/docs/oturumlar/p9-imza-hareket-motorlari.md)

**Render (A2, A3.1)**
- Rust + wgpu + Vello (patched, vendored), linear float compositor, 16-bit PNG, H.264 (libx264) and ProRes 422 HQ via FFmpeg process, BT.709 color tagging, frame hash and hash report, CPU reference renderer, 7+ golden frames, quality gates — [ADR index 0030–0041, 0050, 0055–0057, 0060–0064](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Blue-noise dither, selective 4×4 supersampling, adaptive motion blur from `film.shutter` (no default angle), seeded film grain in linear light, shader node — [render-mimarisi.md §7–§8](/Users/tuneay/dev/Studio/docs/render-mimarisi.md)
- Shipped output formats only H.264 and ProRes 422 HQ (R0); ProRes 4444 measured, format decision with founder — [render-mimarisi.md §10.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md); [ADR 0064 row](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Frame cost: 29–72 ms at 1080p, 112–296 ms at 4K per frame — [a3.3 report §1](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md)

**Perception / linters (A3.2)**
- Render-free motion telemetry and analyzer (`atelier-telemetry` native process; 864-frame film in 11 ms), measured "motion spec" shared by planner/analyzer/critic, spec diff returned to Claude as a test report — [mimari.md §3.5](/Users/tuneay/dev/Studio/docs/mimari.md); [ADR 0081–0082 rows](/Users/tuneay/dev/Studio/docs/adr/README.md)
- L1 lint pack: document rules HRK-22, HRK-20, TYP-06, GRS-16, SRK-01; delivery/licence H.264 brand color, TYP-10; telemetry rules TYP-01, TYP-07 (WCAG and APCA), GRS-12, GRS-14, TYP-08, HRK-01 (>3 simultaneous entries = error), HRK-04, HRK-06, HRK-14, HRK-16, collision; look metrics in P6 units — [ADR 0083 row](/Users/tuneay/dev/Studio/docs/adr/README.md)

**Audio**
- `atelier-audio` (P3): MP4/AAC decode (symphonia), BS.1770 loudness, true peak, tempo and beat grid, "breath → hit" dip/rise analysis around cuts (`breath.rs`); validated on references 0001 and 0007 — [yol-haritasi.md §6 P3 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); `crates/atelier-audio/src/breath.rs` header
- No audio muxing found in the video output path: `grep audio|aac|-c:a` over `crates/atelier-media/src` and `services/render-worker/src` returns nothing (only a doc comment in `atelier-engine/src/lib.rs`) — local grep. A5 (audio engine) is ⬜ — [yol-haritasi.md line 242](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

**Desktop (A2.6, A7.1–A7.3)**
- Tauri 2 shell, single native Metal surface, React panels from `packages/ui` (React Aria); open, play, scrub; native timeline (timecode, ruler, beat grid, role-tinted clips, keyframes, selected clip's entrance curve drawn read-only, waveform) — [a7.1 report line 7, line 130](/Users/tuneay/dev/Studio/docs/a7.1-zaman-cizelgesi-ve-tuval-raporu.md)
- Direct editing: move/resize on canvas as typed records, one drag = one history entry, keyframed/aligned axes are held; text tool inserts `text@1`; project package (SQLite WAL log, content-addressed assets, snapshots); named versions, revert as one record, before/after curtain, hash report (60 frames re-rendered in 542 ms, all matched) — [a7.3 report §1](/Users/tuneay/dev/Studio/docs/a7.3-dogrudan-duzenleme-raporu.md); [ADR 0090, 0093, 0094 rows](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Drag latency p50 9.0 ms (97.4% ≤ 16 ms); click/key p50 28–33 ms — [koordinator-devir.md §3](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)
- Open usability defects: titlebar only 44.7% draggable, keyboard dies when focus is in a panel, stepwise integer scaling wastes 25–31% of area, canvas/timeline absent from accessibility tree, scrub latency p50 30.7 ms — [a7-masaustu-kullanim-bulgulari.md §1](/Users/tuneay/dev/Studio/docs/a7-masaustu-kullanim-bulgulari.md)

**Design system / site / identity**
- A6: logo, OS system font for UI only, single neutral plane, four color meanings, no uppercase, own UI motion tokens; seven screens and five feel prototypes built as gallery (placeholders for canvas/timeline) — [tasarim-sistemi.md §14.1–14.3, lines 459–486](/Users/tuneay/dev/Studio/docs/tasarim-sistemi.md)
- Marketing site `apps/site` (static Next.js + Motion; springs from tokens); ADR 0092 borrowed Higgsfield patterns ("Make one like this" per film, pricing badge) and rejected others (countdown, "Most popular", credits shown as "N films", showing prompts with placeholder films) — [ADR 0092 lines 17, 37–38](/Users/tuneay/dev/Studio/docs/adr/0092-sitenin-satis-duzeni.md)
- A8.2 identity: WorkOS AuthKit PKCE desktop login; orgs, users, memberships with roles `owner`, `editor`, `commenter` — [ADR 0079–0080 rows](/Users/tuneay/dev/Studio/docs/adr/README.md)

**Reference library (taste memory)**
- 8 references: 0001 ElevenLabs explainer (A), 0002 Numtera (B), 0003 Claude Duet (B), 0004/0005 LangEase (B), 0006 ElevenLabs feature (B), 0007 OpenAI GPT-5 launch (A, typography scope), 0008 Claude Cowork (A, narrow scope); formats product-explainer, launch-film, promo-short, feature-launch — [references/INDEX.md](/Users/tuneay/dev/Studio/references/INDEX.md)
- Formats to open when a first example arrives: `brand-ident`, `kinetic-type`, `data-story`, `tutorial`; tiers A (anchor), B (selective), C (anti-example "slop museum") — [references/README.md](/Users/tuneay/dev/Studio/references/README.md)
- Technique catalog: 75 techniques T01–T75 with families Transition, Typography, UI, Camera, Texture/Light, Meaning, Brand, Live-action, Sound, Celebration (+ Composition used in rows); status lifecycle `aday` → `primitive` → `emekli`; ⚠ marks slop-risk techniques with conditions; all 75 are still `aday` (none promoted, signature pending) — [references/techniques.md](/Users/tuneay/dev/Studio/references/techniques.md) (count via grep)
- Measurement tooling: `references/_tools/measure_look.py` (look: grain, highlight, contrast) and per-reference `motion-measurements.json`; `build_catalog.py` — repo listing; [yol-haritasi.md §6 P6 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

### Inferences
- Techniques effectively implemented in the engine (fully or partially): T01 (mask only), T04, T05, T06, T09, T12 (growth only), T13, T14, T15 (`mark@1` push), T17 (mask only), T18 (push only), T43 (`burst@1`), T69, T70, T71 — about 14 of 75; the remaining ~60 exist only as catalog entries.
- A working motion designer opening the app today could scrub, nudge positions/sizes, add text, and prove what changed — but could not edit curves/keyframes, add shapes, import images, add sound, or ask the AI for a change.
- The strongest shipped differentiators are invisible-to-user infrastructure: determinism + hash proof, measured tokens, telemetry-based linting, constraint solving (retiming ripples).

### Gaps
- Could not confirm by code reading whether raster `image`/`video` asset layers render; evidence suggests not: the coordinator notes the A3.2 telemetry test's canonical "engine cannot evaluate" example is a `photo` asset with code `unsupported_primitive` ([koordinator-devir.md §3, A3.3 merge note](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)), and `atelier-render/src/vector.rs` rejects images inside SVG.
- The "brain review: motion designer's eye" session's output `docs/beyin-motion-designer-incelemesi.md` does not exist yet (session running) — it will overlap with this research.

---

## 2. What is planned, with roadmap step IDs and status

### Takeaway
The roadmap is dense and concrete up to M4 (motion engine sequence 3.3c → 3.4 → P9/P7 → 3.5 → A4.3; product line A7.4 → 7.7), but most designer-facing "studio" features (brand kit, variation engine, review/approval, export profiles) sit in a single unexpanded line, A9, and expert features (curve editor, Lottie, marketplace) are S2/S3 product-flow items with no roadmap step at all.

### Cited Findings

**Running now** — [koordinator-devir.md §3 "Çalışanlar"](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)
- 3.3c Film camera (ADR 0096–0097): film/scene-level `camera` (framing, cuts, depth of field), camera transform for all layers incl. shader grounds, depth for parallax, new schema version; reproduces 0001's T18 (accelerating 79 px pan, cut at frame 1072, pull-out to 0.724×); `focus@1` becomes shortcut or retires; P7's physical optics stay separate — [yol-haritasi.md line 100](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- A7.4 AI panel (ADR 0098–0099): click-and-say, feel sliders, suggestion branches ("try as branch", partial accept per change with frame counts), completes M4 — [yol-haritasi.md line 144](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [a7.4 prompt task 2](/Users/tuneay/dev/Studio/docs/oturumlar/a7.4-yapay-zeka-paneli.md)
- Brain review by a "motion designer" persona (ADR 0100–0101 reserved), and hand-made golden films from 0007/0008 for the brain — [koordinator-devir.md §3](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)

**Motion line queue** (one writer, sequential): 3.3c → A3.4 → P9 and P7 → A3.5 → A4.3 (after P7, P9, P10) — [koordinator-devir.md §3 "Sırada"](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)
- 3.4 M2 trial: 0001's 54–67 s section by hand, blind comparison — line 101. 3.5 reduced motion per primitive — line 102 — [yol-haritasi.md](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- P9 ⬜ signature motion engines: shape morph (path matching, `morph@1`), secondary motion (follow, delay, drift as configured spring chains), speed ramp (time remap); demo: an ElevenLabs "II"-type logo morph by hand next to the reference — [yol-haritasi.md line 185](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [p9 prompt](/Users/tuneay/dev/Studio/docs/oturumlar/p9-imza-hareket-motorlari.md)
- P7 ⬜ light, material, physical camera (2.5D): lights as document entities, matte/glass/metal/emissive materials, SDF normals, soft/contact shadows, specular, rim light, filmic tone mapping in SDR, energy-derived bloom; first light primitives: light sweep, gobo bands (T32), lens grid (T03) — [yol-haritasi.md line 183](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [render-mimarisi.md §8.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md)
- P8 ⬜ true 3D: glTF, PBR, HDRI IBL, seeded path tracing in `final`; device tunnel (T47), dot sphere (T16); S1 vs S2 is a founder decision — [yol-haritasi.md line 184, 225](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- P10 ⬜ asset mastery v1: UI screenshot and Figma → layered animatable components, raster logo → vector + motif parts, fidelity gate, provenance; needs founder's model budget and Figma account — [yol-haritasi.md line 186](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [koordinator-devir.md §3 open decisions](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)
- A4.3 ⬜ AI writes code: brand-specific code primitives, shaders, transitions; signature-moment tournament (3–5 motif candidates from logo); winner promoted, versioned, to the brand's library — [yol-haritasi.md line 111](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- A4.4 ⬜ critics with judge protocol, champion/challenger, portfolio uniqueness guard v1, second-order default counter; A4.5 ⬜ north-star tests (≥200 comparisons per claim) — [yol-haritasi.md lines 112–113](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

**Audio** A5 ⬜: 5.1 beat grid, section detection, event-based SFX placement, peak alignment; 5.2 breath → hit, mix, ducking, loudness profiles; 5.3 SFX and music library curation with licence records — [yol-haritasi.md lines 121–123](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- Designed but not stepped: SFX by semantic event type (`type_char`, `click`, `morph`, `cut`, `reveal`, `swap`), ≥3 variants each, peak alignment; optional TTS voiceover with word timestamps and forward-looking ducking; loudness profiles web_social −14, podcast −16, broadcast −23, streaming −27 LUFS; mandatory subtitle track — [mimari.md §3.4](/Users/tuneay/dev/Studio/docs/mimari.md)

**Product line**: 7.5 accessibility scale (high contrast, UI scale); 7.6 `.app` bundle and `.aurmotion` package type; 7.7 shape and pen tools (geometric shape and path primitive, editor-authored vector asset) — [yol-haritasi.md lines 145–147](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

**Cloud** A8: 8.1 Terraform/AWS (needs founder's AWS account), 8.3 sync server + asset sync, 8.4 Temporal + GPU render farm bit-identical to local, 8.5 credit ledger + Stripe — [yol-haritasi.md lines 149–158](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)

**S1 product flows (A9 ⬜, one line)**: "brand setup, new film flow (B1–B7), variation engine, share/comment/approve, export profiles, credit flow" — [yol-haritasi.md §2 A9, line 160](/Users/tuneay/dev/Studio/docs/yol-haritasi.md). The flows are specified in [urun-akisi.md](/Users/tuneay/dev/Studio/docs/urun-akisi.md):
- Brand setup (§3, line 51): URL or files → extracted brand kit; choose a motion personality from three 5-second previews made with the brand's own logo; brand motion identity draft (curves, tempo, motif system, signature transition derived from logo) as ranges and behavior rules; sound identity; kit versioned and locked, old films stay on old version
- New film (§4, line 67): B1 brief + format/duration/aspect + optional "show a video you like" (style DNA: technique only, not identity); B2 3–5 skippable questions → narrative contract; B3 three route cards with 5-s moving previews, one deliberately unexpected, two can be mixed; B4 animatic with music and beat grid, "watch silent" button; approval gate with credit estimate; B5 production with L1–L3 badges; B6 review with L4 report; B7 export
- Editing (§5, line 86): click-and-say, direct editing, feel sliders ("more premium", "calmer"); every edit shows alternative, before/after, hash report, version commit, optional "project rule" ("this brand doesn't bounce"); AI suggestions as branches reviewed like code review
- Variation engine (§6, line 109): aspect ratio re-solve (16:9 → 9:16, 1:1, 4:5) keeping safe area and reading time; duration (60 → 30 → 15 s) by narrative priority; language (translate, re-solve layout/duration, regenerate voiceover, locale-correct casing); A/B openings; bundle presets ("LinkedIn + Instagram + YouTube")
- Collaboration (§7, line 124): share link with login-free review, time- and position-anchored comments that turn into patch suggestions, "client approved" lock, team roles — S1; live multi-user cursors — S2
- Export (§10, line 160): profiles ("Web 1080p", "Master 4K ProRes", "Social pack"), post-encode QC (banding, flash, loudness, color tags, frame rate, A/V sync), auto subtitles, stems, thumbnail, poster
- Release plan (§13, line 190): S2 = live multi-user editing, living video, expert mode + own primitive, web component + Lottie export, Windows, light web editing; S3 = primitive marketplace, performance feedback, MCP/agent access

**Render staging**: R2 real-time `draft` preview, proxies, cloud farm; R3 HDR, `master` profile, layered delivery (passes, alpha mattes), OpenTimelineIO/FCPXML handoff, web component, Lottie — [render-mimarisi.md §14](/Users/tuneay/dev/Studio/docs/render-mimarisi.md); format list incl. HEVC, AV1, ProRes 4444, WebM alpha, PNG/EXR sequences, GIF/APNG/WebP, SRT/WebVTT — [render-mimarisi.md §10.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md)

**Long-term "future doors"** (no step): motion auto-correction from telemetry/preference models; generative image/video as editable document layers (prompt + seed as layer properties); personalized video at scale (name, product, language); interactive web output; MCP server (S3) — [cekirdek-mimari.md §11, lines 210–218](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md)

### Inferences
- A motion designer's core toolset (curve/graph editor, constraint editor, shape tools, image layers, sound) arrives late: shapes at 7.7, sound at A5, curve editor only in S2 "expert mode". The early product is aimed at founders/marketers ("autopilot") and designers/agencies ("director's chair"), with the motion-designer "expert mode" explicitly S2 ([urun-akisi.md §1, line 22](/Users/tuneay/dev/Studio/docs/urun-akisi.md)).
- Many Higgsfield-like "one click → result" features (format variants, language variants, A/B openings, preset bundles) are already designed as S1 variation engine, but not yet broken into roadmap steps.

### Gaps
- No roadmap step IDs exist for: variation engine, brand center, review/comments, export profiles (all lumped into A9); voiceover/TTS; subtitles; music generation; color grading/LUT; generative layers; personalization.

---

## 3. Hard constraints and rejected options

### Takeaway
New features must live inside a strict anti-default, measured, deterministic, licence-clean, identity-respecting frame. Several adjacent categories are explicitly rejected (Remotion/intermediate renderer, GSAP, generic CRDT, offline AI, character rigging/roto/keying/tracking/VFX compositing, SF Pro in film), and the anti-slop list bans common "AI motion" tropes (decorative particles, spinning 3D, default gradients, glass without reason, uniform staggers).

### Cited Findings

**Rejected / out-of-path technologies** — [CLAUDE.md §9](/Users/tuneay/dev/Studio/CLAUDE.md); [ADR index](/Users/tuneay/dev/Studio/docs/adr/README.md)
- No general CRDT library (ADR 0003); no intermediate renderer and no Remotion (ADR 0005; Remotion licence forbids users uploading their own Remotion code, no GPU on Lambda — [mimari.md §3.3](/Users/tuneay/dev/Studio/docs/mimari.md)); no GSAP in editor or runtime (licence)
- Brain in cloud, engine on desktop; no offline AI (ADR 0008); macOS first (ADR 0007), Windows S2
- Not competing: rotoscoping, camera tracking, keying, VFX compositing, character rigging ("solved by import and plugins if needed") — [cekirdek-mimari.md line 195](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md)
- No SF Pro in film or logo (TYP-10, ADR 0024); don't spontaneously propose Inter, Space Grotesk, Instrument Serif, Playfair Display (ADR 0011: serif-focused OFL library, 16 verified families) — [CLAUDE.md §9](/Users/tuneay/dev/Studio/CLAUDE.md); [yol-haritasi.md §6 P2 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- No unlicensed fonts, music, SFX, images; videos and font files never in git (ADR 0014, 0020) — [CLAUDE.md §9](/Users/tuneay/dev/Studio/CLAUDE.md)
- No product name in code (`atelier`); no opening folders/frameworks before their step; no silent decision change without ADR; no deferred TODOs — [CLAUDE.md §9](/Users/tuneay/dev/Studio/CLAUDE.md)
- Schema 2 explicitly excludes `camera` and `simulate` (camera being added by 3.3c via a new ADR) — [ADR 0087 row](/Users/tuneay/dev/Studio/docs/adr/README.md)

**Anti-default rule**
- "No default spring": engine spring T = 0.5 s, b = 0 (HRK-10); framework/model defaults (e.g., Remotion and Core Animation ≈16% overshoot) are banned; every motion binds to a token; "a spring without config does not exist" — [CLAUDE.md §9](/Users/tuneay/dev/Studio/CLAUDE.md); [cekirdek-mimari.md §8.1, lines 150–158](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md)
- SDK has "no defaults" (16 `tsc` rejection tests), `because` mandatory on every motion — [yol-haritasi.md §6 A4.0 row](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [ADR 0058 row](/Users/tuneay/dev/Studio/docs/adr/README.md)
- Motor has no default shutter angle and no default grain (absence = off) — [spec/02 §1.1](/Users/tuneay/dev/Studio/spec/02-belge-modeli.md)
- Banning a default is not enough: "second-order defaults" must be caught (Inter → Space Grotesk) — [FELSEFE.md "AI slop" section](/Users/tuneay/dev/Studio/FELSEFE.md)

**Zero-tolerance slop list (output not shown to user if any present)** — [FELSEFE.md lines 62–105](/Users/tuneay/dev/Studio/FELSEFE.md)
- Motion: bounce > 0.15 without momentum, > 0.4 anywhere, framework default spring; > 3 independent entries per frame; motion without `cause`; transitions without a bond (slideshow feel); an edit breaking an untouched area
- Visual: default (flat, plastic, purple-blue) gradient; unjustified glass, neon, glow, glass on content layer; emoji, stock icon soup, decorative particle rain, pointlessly spinning 3D object (house rule HRK-24: >3 s with no tie to an event is a warning, [directives/craft/motion.md line 67](/Users/tuneay/dev/Studio/directives/craft/motion.md)); off-palette color; fabricated UI screen (GRS-10); graphs/numbers/dates not matching data (GRS-16); "default code video" look (GRS-06); text or logo inside generative video (GRS-17)
- Type/copy: no hierarchy (size ratio < 2, single weight); hollow copy ("Unlock the power of…"); text read too briefly (≥ max(0.833 s, chars ÷ 17)); fallback fonts; unlicensed fonts
- Access: > 3 flashes/s; text outside safe area or below contrast
- Sound: no sound decision; unrelated stock music; same whoosh on every transition; SFX > 20 ms ahead of picture; true peak > −1 dBTP; music/SFX without licence provenance
- Brand: "house slop" — film resembling another brand's film; signature moment taken from the library as-is rather than born from the brand's own motifs (MRK-03, MRK-06, MRK-09)
- Warning level: staggers with identical offset regardless of content (HRK-03, HRK-04)

**Principles that bind feature design** — [FELSEFE.md](/Users/tuneay/dev/Studio/FELSEFE.md)
- Ratchet: a new version that can't beat the champion in blind comparison doesn't ship (§1); "user never sees below L3" (quality ladder)
- "Less but right": one focus at a time, one accented motion per beat, ≤5 words per card, ≤3 independent entries per frame (§4)
- Motion carries meaning; elements are carried between scenes, not vanished (§5)
- Sound is half the picture: every visual event has an audible counterpart or deliberate silence (§6)
- Untouched pixel never changes, with proof shown to the user (§7)
- References are a measuring stick: take craft, never font/logo/motif (§8)
- Common grammar, unique voice: every film has ≥1 signature moment derived from the brand's motif; logo-covered recognition test and cross-brand similarity are L4 gates (§13)

**Process/quality rules**: every number tied to a token or measured source; determinism (no unordered iteration, wall clock, unseeded RNG, platform float paths) — [CLAUDE.md §2, §5](/Users/tuneay/dev/Studio/CLAUDE.md); judge protocol: blind, two orders, author-blind, cross-family, calibration-gated, Bradley–Terry (ADR 0053) — [ADR index](/Users/tuneay/dev/Studio/docs/adr/README.md)

**Business constraints**: credit-based pricing with our own ledger (ADR 0010); direct editing, preview, comments, sharing are free; credits reserved before expensive steps and refunded on system failure — [urun-akisi.md §12](/Users/tuneay/dev/Studio/docs/urun-akisi.md). Founder must approve push, spending (incl. paid model calls) and external data — [koordinator-devir.md §6](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md)

### Inferences
- External ideas involving generative pixels (Higgsfield's core) can only enter as (a) future "generative layers" with prompt+seed as properties and never containing text/logos (GRS-17), and (b) never replacing the deterministic vector/UI layer.
- Character animation, rotoscoping, keying and tracking proposals would contradict an explicit positioning decision; they would need a new ADR and founder approval.
- Any "effects pack" proposal (particles, glows, glass, 3D spinners) collides with the zero-tolerance list unless tied to a world-source/event with a written `cause`.

### Gaps
- No ADR found that formally rejects Rive export; Rive appears only as a technology/taste reference ([cekirdek-mimari.md line 101](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md); ADR 0001, 0025; tasarim-sistemi.md).

---

## 4. Rules that would shape a "preset gallery" or "template" feature

### Takeaway
A preset/template feature is allowed only as measured, signed, parametric grammar — named tokens, primitives with parameter ranges and when/when-not notes, and SDK "recipes" from measured techniques with every parameter required — never as finished looks reused across brands. Usage is counted and frequent choices are penalized (except brand-identity choices), signature moments belong to one brand only, and reference-driven creation ("Make one like this", "show a video you like") transfers technique, never identity.

### Cited Findings
- "Primitives are grammar, not templates": parametric and composable; the same primitive looks different with brand parameters; "signature moments do not come from the library" — [cozumler.md Y13 §3–4, lines 231–260](/Users/tuneay/dev/Studio/docs/cozumler.md)
- Each primitive ships with a senior motion designer's signature, reference clip, parameter ranges that cannot be exceeded, "when / when not" note, motif role and a "Lottie-safe" flag, visual regression test — [mimari.md §3.3, line 227](/Users/tuneay/dev/Studio/docs/mimari.md); primitive JSONs carry `when`, `not_when`, `rules`, `techniques` (e.g., `burst@1`: "one burst per beat, one ink from the brand palette, gone within 1.5 s"; not under text being read, never as decoration on every cut) — `crates/atelier-motion/primitives/burst@1.json`
- Recipes = measured techniques as SDK functions (`leadFollow`, `revealSettle`, `breathThenBeat`, `staggerByContent`), each carrying reference clip and measurement, open to constraints and slots, versioned and usage-counted — [mimari.md line 231](/Users/tuneay/dev/Studio/docs/mimari.md)
- Recipe rules: derived from a measured reference, content-derived offsets (HRK-03/04), every parameter required (SDK has no defaults), versioned, usage-counted, frequent recipes get a diversity penalty; brand signature recipes exempt and never suggested to another brand; package `packages/recipes` opens only when the first recipe is promoted (not yet) — [directives/recipes/README.md](/Users/tuneay/dev/Studio/directives/recipes/README.md)
- Second-order default counter (A4.4): font, palette relation, primitive, transition and recipe frequencies counted across all outputs; frequent choices penalized in tournaments; brand-identity choices exempt ("identity repeats, grammar doesn't"); portfolio uniqueness guard compares every new film to all past outputs on structure, motion signature, visual embedding — [ADR 0054 §Karar 3–4](/Users/tuneay/dev/Studio/docs/adr/0054-iraksama-kapisi.md)
- Template-similarity warning ("frames too close to known generic template aesthetics") is a planned later-phase gate — [cozumler.md Y3 §7, line 86](/Users/tuneay/dev/Studio/docs/cozumler.md)
- Brand package: identity, mastered components, brand-specific signature primitives, recipes, cached directive prefix as one hashed package; library grows per brand; one brand's signature is never offered to another (ADR 0029) — [mimari.md §3.2 "Marka paketi"](/Users/tuneay/dev/Studio/docs/mimari.md)
- Brand motion identity is a typed object of ranges and behavior rules (personality, brand curves, tempo, motif system, signature transition, type/color behavior, sound identity); SDK accepts values inside the identity, leaving it requires `because` and triggers a lint warning — [mimari.md §3.2](/Users/tuneay/dev/Studio/docs/mimari.md); first field test produced a 9-rule "ElevenLabs motion identity" from 0001 vs 0006; lesson: identity lives in behaviors and ranges, not values — [cozumler.md Y13](/Users/tuneay/dev/Studio/docs/cozumler.md)
- Reference anchoring: each project picks 2–3 references; a "style DNA" (palette relations, type ratios, motion tempo, copy density) is extracted and set as target — [cozumler.md Y3 §1](/Users/tuneay/dev/Studio/docs/cozumler.md); "show a video you like" extracts style DNA, "only technique is taken, identity is not" — [urun-akisi.md §4 B1](/Users/tuneay/dev/Studio/docs/urun-akisi.md)
- Site: each film is a "Make one like this" entry that starts the first film (S1's "show a video you like") — [ADR 0092 line 37](/Users/tuneay/dev/Studio/docs/adr/0092-sitenin-satis-duzeni.md)
- Routes: three divergent routes, at least one `low` typicality, one deliberately "unexpected" route card — [ADR 0054 §Karar 1](/Users/tuneay/dev/Studio/docs/adr/0054-iraksama-kapisi.md); [urun-akisi.md §4 B3](/Users/tuneay/dev/Studio/docs/urun-akisi.md)
- Text motion: "no single default" — two measured families (Apple "appear", 0007 "type and glide"); brand personality chooses — [cekirdek-mimari.md §8.1](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md)
- UX principle tension: "every question skippable; for each skipped question the system proposes a reasoned default" — [urun-akisi.md §0.3](/Users/tuneay/dev/Studio/docs/urun-akisi.md) (reasoned/measured defaults allowed; framework defaults banned)
- Designed Library screen: primitives ("the engine's seven signed primitives"), user's own references ("only craft is taken"), assets with licence roots; unlicensed asset "cannot be used in film" — [tasarim-sistemi.md §14.1, line 466](/Users/tuneay/dev/Studio/docs/tasarim-sistemi.md)
- Marketplace (S3): motion designers sell signed primitives; published only after quality gate and licence review — [urun-akisi.md §9](/Users/tuneay/dev/Studio/docs/urun-akisi.md)
- Technique catalog marks slop-risk techniques with ⚠ and usage conditions (e.g., T09 equal spacing is mechanical; T61/T62 glass only with justification; T65 Venn without labels is an "AI sparkle" cliché; T74 halftone cloud only when real background work is narrated) — [references/techniques.md](/Users/tuneay/dev/Studio/references/techniques.md)

### Inferences
- A compliant "preset gallery" would be a technique/recipe gallery keyed by T-codes and shown against the reference clip and measurement (the A3.3 strips format), parameterized by the brand identity, with usage counters feeding the diversity penalty — not a gallery of finished templates.
- A "template" in the Canva/AE-template sense (fixed layout + fixed motion + swap text) conflicts with MRK-03/06/09 and the "product swap test" (a shot still valid after swapping the product name is rejected, [ADR 0054 §Karar 2](/Users/tuneay/dev/Studio/docs/adr/0054-iraksama-kapisi.md)). A "remix this film" flow could exist only if it re-derives identity from the new brand.
- Brand-scoped presets (the brand's own curves, signature transition, motif system) are explicitly encouraged and exempt from diversity penalties.

### Gaps
- No document specifies the UI for browsing techniques/recipes, how usage counters surface to users, or how a user-authored preset would be gated (expert "own primitive" is S2 with no spec).

---

## 5. Candidate gaps: motion-designer capabilities looked for and not found (or only S2/S3)

### Takeaway
Against a working motion designer's checklist, the biggest holes today are interactive craft controls (graph editor, keyframe editing, shape/pen, masks/mattes as a user tool, generic text animators), media basics (raster/video layers, audio in export), and studio-scale features (brand kits, resizing, localization, review) that are designed but unbuilt; particles, Lottie/Rive export, data-driven batch variants and style transfer have partial foundations or only S2/S3 mentions; character rigs are explicitly out.

### Cited Findings (per capability; "not found" = absent from docs/code searched)

| Capability | Status found | Source |
|---|---|---|
| Graph/curve editor, constraint editor | S2 "expert mode" only; desktop draws the selected clip's entrance curve read-only | [urun-akisi.md §9](/Users/tuneay/dev/Studio/docs/urun-akisi.md); [a7.1 report line 130](/Users/tuneay/dev/Studio/docs/a7.1-zaman-cizelgesi-ve-tuval-raporu.md) |
| Keyframe editing in desktop | Not found: direct edit writes `x`/`y`/`size`; keyframed axes are "held and reported" | [a7.3 report §1](/Users/tuneay/dev/Studio/docs/a7.3-dogrudan-duzenleme-raporu.md) |
| Text animators (generic per-glyph range selectors) | Not found; only specific measured techniques (T70, T69, T17, T01, T05, word swap); Apple "appear" family, T70's 600 ms pre-accent pause, multi-line re-centering, second rhythm family not implemented | [a3.3 report §7](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md) |
| Shapes / pen tool | Planned 7.7 | [yol-haritasi.md line 147](/Users/tuneay/dev/Studio/docs/yol-haritasi.md) |
| Shape morph, secondary motion, speed ramp/time remap | Planned P9 ⬜ | [p9 prompt](/Users/tuneay/dev/Studio/docs/oturumlar/p9-imza-hareket-motorlari.md) |
| Masks / track mattes | Partial: circle, rect, glyph-edge masks and group clip (ADR 0084); shader layers cannot be masked (grainy rounded card impossible today); layered alpha-matte export S2/R3; no user-facing matte tool found | [ADR 0084 row](/Users/tuneay/dev/Studio/docs/adr/README.md); [a3.3 report §7](/Users/tuneay/dev/Studio/docs/a3.3-primitifler-raporu.md); [render-mimarisi.md §10.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md) |
| 3D camera | 3.3c film camera running (framing, cuts, DOF, parallax depth); P7 physical camera; P8 glTF/PBR 3D (S1/S2 undecided); camera rules: pan ≤ 14.3% frame width/s, push 1–5%, no shake, camera or product rotates, not both | [yol-haritasi.md lines 100, 183–184](/Users/tuneay/dev/Studio/docs/yol-haritasi.md); [mimari.md §3.2](/Users/tuneay/dev/Studio/docs/mimari.md) |
| Particles / simulation | Not shipped; ADR 0052 plans deterministic simulation (replay frame 0→n) as a code-primitive output; schema 2 excludes `simulate`; decorative particle rain is zero-tolerance slop | [ADR 0052 line 11](/Users/tuneay/dev/Studio/docs/adr/0052-kodlu-primitif-ciktilari.md); [oneriler §4 Ö2, line 232](/Users/tuneay/dev/Studio/docs/oneriler/2026-10-mimari-sicrama.md); [FELSEFE.md](/Users/tuneay/dev/Studio/FELSEFE.md) |
| Lottie export | S2 (product) / R3 (render); only "Lottie-safe" primitive subset; Lottie "silently drops most effects" | [urun-akisi.md §10, §13](/Users/tuneay/dev/Studio/docs/urun-akisi.md); [cekirdek-mimari.md line 90](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md) |
| Rive export | Not found anywhere as an output | grep over docs/spec/directives |
| Interactive web component | S2 / R3; "future door" | [urun-akisi.md §13](/Users/tuneay/dev/Studio/docs/urun-akisi.md); [cekirdek-mimari.md §11](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md) |
| NLE handoff (OTIO/FCPXML), layered passes | S2 / R3 | [render-mimarisi.md §10.1, §14](/Users/tuneay/dev/Studio/docs/render-mimarisi.md) |
| Brand kits / brand center | Designed (flow A, screen in A6.5 gallery), S1 under A9 ⬜; no code found | [urun-akisi.md §3](/Users/tuneay/dev/Studio/docs/urun-akisi.md); [tasarim-sistemi.md §14.1](/Users/tuneay/dev/Studio/docs/tasarim-sistemi.md) |
| Format resizing (aspect reflow) | Designed S1 variation engine under A9 ⬜; foundation shipped: spatial difference constraints, canvas lines, safe area (ADR 0088) | [urun-akisi.md §6](/Users/tuneay/dev/Studio/docs/urun-akisi.md); [ADR 0088 row](/Users/tuneay/dev/Studio/docs/adr/README.md) |
| Duration cut-downs (60/30/15) | Designed S1 variation engine; no step | [urun-akisi.md §6](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Localization | Partial: `film.language` required, `locl` shaping, Turkish casing; translation variants S1 (A9) | [spec/02 §1.1](/Users/tuneay/dev/Studio/spec/02-belge-modeli.md); [urun-akisi.md §6](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Template marketplace | S3 primitive marketplace (signed primitives, quality + licence review) | [urun-akisi.md §9](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Collaboration / review | S1 share links, time/position comments → patch, approval lock, roles (A9, A8.3); roles exist in identity model (ADR 0080); live cursors S2 | [urun-akisi.md §7](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Beat sync | Partial: tempo grid + snap in solver, beat/tempo detection and breath analysis in `atelier-audio`; SFX placement, mixing, music library A5 ⬜; no audio in exported video found | [spec/02 §1.1](/Users/tuneay/dev/Studio/spec/02-belge-modeli.md); [yol-haritasi.md lines 121–123](/Users/tuneay/dev/Studio/docs/yol-haritasi.md) |
| Music generation | Mentioned as option; licence status of AI music flagged as open risk | [mimari.md §3.4, §7](/Users/tuneay/dev/Studio/docs/mimari.md) |
| Voiceover / TTS, subtitles | Designed (mimari §3.4, subtitles "mandatory output"); no roadmap step | [mimari.md §3.4](/Users/tuneay/dev/Studio/docs/mimari.md) |
| Character rigs | Explicitly not competing | [cekirdek-mimari.md line 195](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md) |
| Rotoscoping, keying, tracking, VFX compositing | Explicitly not competing | same |
| Data-driven variants / personalization | Foundation: `table` asset (ADR 0089), data-geometry code output (ADR 0052), GRS-16 data-accuracy lint; personalization is a "future door"; no step | [ADR index 0052, 0083, 0089](/Users/tuneay/dev/Studio/docs/adr/README.md); [cekirdek-mimari.md §11](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md) |
| Preset / technique gallery | Catalog of 75 techniques in repo; Library screen designed; `packages/recipes` not opened; no user-facing gallery code | [references/techniques.md](/Users/tuneay/dev/Studio/references/techniques.md); [directives/recipes/README.md](/Users/tuneay/dev/Studio/directives/recipes/README.md) |
| Style transfer from references | Designed S1 "show a video you like" → reference ingest pipeline → style DNA (technique only); ingest pipeline (scene detection, contact sheets, OCR, audio, structured breakdown) described, not built — `references/_tools` holds only `build_catalog.py` and `measure_look.py` | [mimari.md §3.8](/Users/tuneay/dev/Studio/docs/mimari.md); repo listing |
| Raster image / video layers | Spec allows `image`/`video`; engine treats a photo asset as `unsupported_primitive`; asset mastery P10 ⬜ | [koordinator-devir.md §3](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md); [yol-haritasi.md line 186](/Users/tuneay/dev/Studio/docs/yol-haritasi.md) |
| UI rebuild from screenshot/Figma, logo vectorization, screen recording → state sequence | Designed (asset mastery); v1 = screenshot, Figma, raster logo (P10 ⬜); screen recording, photo, brand PDF, data, voiceover "later" | [mimari.md §3.9](/Users/tuneay/dev/Studio/docs/mimari.md) |
| Generative image/video layers | Future door / level S5 | [cekirdek-mimari.md §1, §11](/Users/tuneay/dev/Studio/docs/cekirdek-mimari.md) |
| Light, materials, glow from energy | P7 ⬜ | [render-mimarisi.md §8.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md) |
| Color grading / project LUT | Listed in render effects table; no ADR or roadmap step found | [render-mimarisi.md §8](/Users/tuneay/dev/Studio/docs/render-mimarisi.md) |
| Alpha / GIF / image-sequence / HEVC / AV1 export | Listed; only H.264 + ProRes 422 HQ shipped | [render-mimarisi.md §10.1](/Users/tuneay/dev/Studio/docs/render-mimarisi.md) |
| Living video (Figma source change → suggestion branch) | S2 | [urun-akisi.md §8](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Performance feedback (retention ↔ shots) | S3 | [urun-akisi.md §11](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Agent/MCP access | S3 | [urun-akisi.md §13](/Users/tuneay/dev/Studio/docs/urun-akisi.md) |
| Slop museum (C-tier references) | Concept defined; zero C-tier references in INDEX | [references/README.md](/Users/tuneay/dev/Studio/references/README.md); [references/INDEX.md](/Users/tuneay/dev/Studio/references/INDEX.md) |
| Reference formats brand-ident, kinetic-type, data-story, tutorial | Not opened (no examples yet) | [references/README.md](/Users/tuneay/dev/Studio/references/README.md) |

### Inferences
- Gaps that are "designed but unscheduled" (variation engine, brand center, review, export profiles, subtitles, voiceover) are the cheapest place to map external Higgsfield-style ideas, because the philosophy already accepts them.
- Gaps with only an infrastructure foundation (data tables → personalized batches; spatial constraints → resizing; tempo/snap → beat-synced edits) are strong candidates where external ideas can be framed as "surface what the engine can already solve."
- Interactive craft tools (graph editor, keyframe editing, masks UI) being S2 is a likely point of friction for a working motion designer judging the product.

### Gaps
- Did not inspect `services/api-brain` code for an existing feel-slider vocabulary ("his sözlüğü") or brand-identity type; A7.4 is building feel sliders now.
- Did not verify whether `atelier-media` can decode video for layers (it has `decode.rs`, used for gates); no evidence of video layers in `atelier-eval`.

---

## 6. Where new features would naturally land: unwritten or vague roadmap steps

### Takeaway
A9 (S1 flows) is a single sentence with no sub-steps or definitions of done, A10 is a bullet list, A5 has thin definitions, and every S2/S3 item (expert mode, Lottie/web export, living video, marketplace, MCP, Windows, web editing, generative layers, personalization) has no roadmap step — these are the natural landing zones for externally sourced features.

### Cited Findings
- A9 · S1 flows: one line, no table, no DoD; status ⬜ — [yol-haritasi.md lines 160–162, 247](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- A10 · closed beta: 3–5 real startups, blind tests vs studio work and Claude Motion, designer panel calibration of "suggestion" thresholds, legal checks (font/codec licences, KVKK, terms) — [yol-haritasi.md lines 163–169](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- A5 DoDs are one-liners ("cut–beat deviation window measured", "profile gates pass", "first SFX families with licence provenance") — [yol-haritasi.md lines 121–123](/Users/tuneay/dev/Studio/docs/yol-haritasi.md)
- mimari.md's own phased plan (Phase 0 foundation → 1 eyes → 2 ears → 3 surgical editing → 4 taste) and north-star tests (reproduce 0001 54–67 s; beat Claude Motion blind) — [mimari.md §6](/Users/tuneay/dev/Studio/docs/mimari.md)
- Open founder decisions blocking steps: ProRes 422 HQ vs 4444 delivery; Vello patch upstreaming; WorkOS account + local Postgres (A8.2 live test); model budget + Figma account (P10); AWS account (A8.1); P8 S1/S2; A4.3 tournament selector (user stop vs uncalibrated ranked list) — [koordinator-devir.md §3](/Users/tuneay/dev/Studio/docs/oturumlar/koordinator-devir.md); [a4.3 prompt](/Users/tuneay/dev/Studio/docs/oturumlar/a4.3-yapay-zeka-kod-yazar.md)
- Open risks: Claude Motion / Figma Motion / Canva-Cavalry commoditizing the base layer; per-video AI cost; critic sycophancy; calibration of "suggestion" thresholds needs a human panel; senior human motion designer needed early — [mimari.md §7](/Users/tuneay/dev/Studio/docs/mimari.md)
- Positioning: "code animation and one-word edits are now the baseline"; aurmotion's five measurable differences are craft ceiling, brand-system fidelity, sound, multi-shot narrative/rhythm, provable surgical editing — [mimari.md §0.1](/Users/tuneay/dev/Studio/docs/mimari.md)
- The product's stated user segments: founder/marketer (autopilot), designer/agency (director's chair), motion designer (expert mode, S2), team (workspace, roles, approval) — [urun-akisi.md §1](/Users/tuneay/dev/Studio/docs/urun-akisi.md)

### Inferences
- A feature-map report could propose concrete sub-steps for A9 (brand center, variation engine, review/approval, export profiles) and promote selected S2 items (curve/keyframe editor, Lottie-safe export) into A7.x steps if the external research shows they are table stakes for motion designers.
- Proposals must name which existing ADR they touch; per CLAUDE.md, changing an accepted decision requires a new ADR and founder approval, and the order is document → ADR → roadmap.

### Gaps
- No document defines the success metric or DoD for the variation engine, brand kit extraction (URL crawl), or review/comment flows.
- No pricing/credit cost per film yet measured (site explicitly avoids "N films" claims) — [ADR 0092 line 38](/Users/tuneay/dev/Studio/docs/adr/0092-sitenin-satis-duzeni.md).
