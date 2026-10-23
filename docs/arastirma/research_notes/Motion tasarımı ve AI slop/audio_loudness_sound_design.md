# Audio standards and sound design for product/explainer videos (loudness, true peak, VO/music/SFX balance, ducking, sync, music, accessibility)

Research date: 2026-10-23. Scope: numbers and rules an automated audio checker in aurmotion can enforce. Research note: the session's web-search budget ran out near the end, so a few items (ffmpeg `loudnorm` defaults, Apple Music Sound Check, AES77 status) are listed under Gaps rather than verified. No files or PDFs were downloaded. Where a PDF URL is cited, the figure came from the search-engine snippet or summary of that document, not from opening it.

---

## 1. Platform loudness normalization targets and true-peak limits (2025–2026)

### Takeaway
Only a few targets are officially published: Spotify (−14 LUFS, ≤ −1 dBTP), Apple Podcasts (−16 LKFS ±1, ≤ −1 dBTP), Netflix (−27 LKFS dialog-gated ±2 LU, −2 dBTP), EBU R128 (−23 LUFS, −1 dBTP), ATSC A/85 (−24 LKFS dialog anchor) and AES TD1008 (−16 to −18 LUFS). YouTube's −14 LUFS is community-measured. YouTube does **not** publish it, and it only turns loud content **down**, never up. Meta (Instagram/Facebook), TikTok, X, LinkedIn and Vimeo publish **no** loudness targets. Every "−14 LUFS for Reels/TikTok" claim online comes from vendors or tools, not the platforms. So −14 LUFS integrated with a true-peak ceiling of about −1 to −2 dBTP is a sensible default for web and social, but it is a convention, not a platform specification.

### Loudness target table

| Platform / standard | Integrated target | Measurement / gating | True-peak ceiling | Turns quiet content UP? | Status of number | Source |
|---|---|---|---|---|---|---|
| **YouTube** (main app) | ≈ −14 LUFS reference (changed to −14 in 2019; before that, values could differ by up to 3 dB) | Integrated (BS.1770-style); shown as "content loudness" in Stats for Nerds | Not published by YouTube | **No.** It only attenuates content louder than the reference. A negative "content loudness" reading means no gain is applied | Community-measured (Ian Shepherd / MeterPlugs / Youlean); no official YouTube doc found | [Production Advice – Stats for Nerds](https://productionadvice.co.uk/stats-for-nerds/); [MeterPlugs 2019](https://meterplugs.com/blog/2019/09/18/youtube-changes-loudness-reference-to-14-lufs.html); [Youlean](https://youlean.co/?p=30813) |
| YouTube "Stable Volume" (mobile) | n/a (dynamic, per-video and between videos) | Unknown; tested on mobile in July 2023 and can be switched off | n/a | Possibly; behavior undocumented | Feature confirmed as a test. "Compressor" description is creator speculation | [TechCrunch 2023](https://techcrunch.com/2023/07/17/youtube-is-testing-a-new-stable-volume-feature-across-its-mobile-apps/); [PhoneArena](https://www.phonearena.com/news/YouTube-experiments-with-Stable-Volume-feature-to-ensure-consistent-sound-in-videos_id149005/) |
| **Instagram / Reels / Facebook** (Meta) | **No official target.** Vendor claims conflict: −10 to −12 (IG), −13 (FB); −14; −16 | Unknown | Vendors say −1 to −2 dBTP | Unknown | Unverified vendor/blog claims only | [OpusClip blog](https://opus.pro/blog/best-loudness-normalizers); [Cutscore (−14)](https://cutscore.io/blog/loudness-for-instagram-reels); [Loudfix](https://www.loudfix.com/lufs-standard-instagram-2026/); [Critical Listening Lab](https://www.criticallisteninglab.com/en/learn/loudness) |
| **TikTok** | **No official target.** Vendor claims: −10 to −12 or −14 | Unknown | Vendors say −1 to −1.5 dBTP | Unknown | Unverified | [OpusClip](https://opus.pro/blog/best-loudness-normalizers); [Sound&Go](https://soundandgo.com/loudness-analyzer-and-lufs-normalizer/) |
| **X / Twitter, LinkedIn, Vimeo** | **No official target found** | Unknown | Unknown | Unknown | Only auto-generated pages claim −14 / −1 dBTP / LRA 11 | [instagit (auto-generated, unreliable)](https://instagit.com/browser-use/video-use/loudness-normalization-targets-video-use/) |
| **Spotify** (reference) | −14 LUFS "Normal" (default); −11 "Loud" (Premium); −19 "Quiet" | ReplayGain-style track/album, integrated | ≤ −1 dBTP; ≤ **−2 dBTP if the master is louder than −14 LUFS** | **Yes.** It raises quiet masters but leaves 1 dB of headroom. The "Loud" mode uses a limiter set at −1 dB, 5 ms attack, 100 ms decay | Official | [Spotify for Artists](https://support.spotify.com/artists/article/loudness-normalization/) |
| **Apple Podcasts** | −16 LKFS **±1 dB** | ITU-R BS.1770-5; precondition before encoding | ≤ −1 dBFS true peak | Apple may apply "content-driven volume adjustments" if you are off-target | Official | [Apple Podcasters – Audio requirements](https://podcasters.apple.com/support/audio-requirements) |
| Mono files (any BS.1770 meter) | A mono file must be about **−19 LUFS** to match −16 LUFS stereo (≈3 LU offset) | — | — | — | Secondary (Podnews) | [Podnews](https://podnews.net/article/lufs-lkfs-for-podcasters) |
| **AES TD1004** (2015, superseded) | −16 to −20 LUFS range, −18 LUFS commonly cited | Integrated | −1 dBTP | — | Secondary summaries | [Production Advice](https://productionadvice.co.uk/td1008/); [Production Expert](https://www.production-expert.com/production-expert-1/aes-update-loudness-recommendations-for-audio-only-streaming) |
| **AES TD1008** (2021) "Distribution Loudness" | Speech / "assorted" / interstitials / virtual assistant: **−18 LUFS**; music: **−16 LUFS** (loudest album track ≈ −14); mixed speech+music: −17 LUFS per one summary | Integrated | Not stated in the summaries fetched | It is a distribution target, not a mastering target | Secondary summaries (AES doc not opened) | [Production Advice TD1008](https://productionadvice.co.uk/td1008/); [Production Expert](https://www.production-expert.com/production-expert-1/aes-update-loudness-recommendations-for-audio-only-streaming) |
| **Netflix** (long-form originals) | **−27 LKFS ±2 LU, dialog-gated** | ITU-R BS.1770-1 dialog gating; Atmos measured through a 5.1 re-render | **−2 dBTP**; set true-peak limiters on beds/objects at **−2.3** or lower | n/a | Official spec v1.5. Old URL now redirects to studiopartner.netflix.net, which did not render | [Netflix Sound Mix Spec v1.5](https://backlothelp.netflix.com/hc/en-us/articles/360001794307-Netflix-Sound-Mix-Specifications-Best-Practices-v1-5) |
| Netflix QC flagging (older page) | −27 LKFS **±3** dialog-gated (QC partner tolerance) | BS.1770-1 | −1 dBTP for print masters and M&E | — | Official but older, QC-only | [Netflix – Loudness and True Peaks: How to Measure](https://backlothelp.netflix.com/hc/en-us/articles/360050414014-Loudness-and-True-Peaks-How-to-Measure-and-When-to-Flag) |
| **EBU R 128** (v5.0, 21 Nov 2023) | **−23 LUFS** | BS.1770 with relative gate −10 LU; Momentary 400 ms, Short-term 3 s (EBU Mode, Tech 3341) | −1 dBTP | n/a (broadcast) | Official. Tolerance: v3.0 (2014) restricted it to ±0.5 LU. The EBU loudness landing page, as fetched, said ±0.2 LU (±1 LU live), so there is a **conflict** | [EBU R128 publication page](https://tech.ebu.ch/publications/r128); [EBU loudness page](https://tech.ebu.ch/loudness) |
| **EBU R 128 s1** (short-form / ads; 2020 version) | −23 LUFS ±0.5 LU | + **max short-term −18 LUFS** *or* **max momentary −15 LUFS** | −1 dBTP | n/a | Official (via EBU news + ZDF implementation) | [EBU news on s1](https://tech.ebu.ch/news/2014/12/10/ebu-helps-measure-the-loudness-o); [ZDF ad spec (PDF, not opened)](https://www.zdf-werbefernsehen.de/fileadmin/user_upload/zdfwerb/pdf/sonstiges/2022_07_Vorgaben_zur_lautheitsnormierten_Tonaussteuerung.pdf) |
| **ATSC A/85** (US TV; CALM Act) | **−24 LKFS** when no metadata or agreement exists; it is the long-term loudness of the **anchor element (usually dialog)** and must equal the AC-3 dialnorm | BS.1770 | Not verified this session | n/a | Trade press 2011–2012. **A/85:2026-07** (8 Jul 2026) is the first big revision since 2013. It adds a **streaming annex** and a "Loudness and True Peak Quick Reference" (values not verified). Tolerance "±2 dB" reported in trade press, not verified | [TV Tech – Normalizing dialog](https://www.tvtechnology.com/opinions/normalizing-dialog); [TV Tech – FCC CALM rules](https://www.tvtechnology.com/news/updated-fcc-issues-rules-to-calm-tv-ads); [SVG 2026 revision](https://www.sportsvideo.org/2026/07/16/atsc-releases-first-major-revision-to-a-85-audio-loudness-recommended-practice-since-2013/); [TV Tech 2026](https://www.tvtechnology.com/standards/atsc-updates-industry-audio-loudness-guidance) |

### Cited Findings
- YouTube does not raise quiet videos. For example, a "content loudness" of −3 dB means the video sits 3 dB below the reference and is left alone — [Production Advice](https://productionadvice.co.uk/stats-for-nerds/); [Youlean](https://youlean.co/?p=30813)
- YouTube quietly moved its playback reference to −14 LUFS in 2019. Before that, Stats for Nerds values could differ by as much as 3 dB — [MeterPlugs](https://meterplugs.com/blog/2019/09/18/youtube-changes-loudness-reference-to-14-lufs.html)
- To compare videos in Stats for Nerds, the volume slider must be at 100%, because it scales the "normalized" percentage — [Production Advice](https://productionadvice.co.uk/stats-for-nerds/)
- Spotify: target −14 LUFS integrated. Keep TP below −1 dBTP for lossy (Ogg/AAC) transcoding, and below −2 dBTP if the master is louder than −14 LUFS. The "Loud" (−11) mode is applied regardless of the track's true peak — [Spotify](https://support.spotify.com/artists/article/loudness-normalization/)
- Apple Podcasts: about −16 LKFS ±1 dB, TP ≤ −1 dBFS, measured per BS.1770-5, with preconditioning done before encoding — [Apple](https://podcasters.apple.com/support/audio-requirements)
- AES TD1008 renamed "Target Loudness" to "Distribution Loudness" and says it is not a mastering target for artists — [Production Advice](https://productionadvice.co.uk/td1008/)
- Netflix: −27 LKFS ±2 LU dialog-gated; peaks should not exceed −2 dBTP; limiters on beds and objects at −2.3 or lower — [Netflix spec v1.5](https://backlothelp.netflix.com/hc/en-us/articles/360001794307-Netflix-Sound-Mix-Specifications-Best-Practices-v1-5)
- A dialog-gated measurement excludes the loudest non-dialog passages, so a −27 dialog-gated mix reads higher on a full-programme meter — [Joseph Nilo blog](https://josephnilo.com/blog/dialogue-loudness-lufs-true-peak-video/) (via search summary)
- EBU R 128 v5.0 (Nov 2023) only added references to supplements s3/s4 and Tech 3401. The ±0.5 LU tolerance dates from v3.0 (2014); v4.0 (2020) "tolerances updates" — [EBU](https://tech.ebu.ch/publications/r128)
- EBU R 128 s1 for short-form: −23 LUFS ±0.5 LU, −1 dBTP, plus max short-term −18 LUFS or max momentary −15 LUFS — [EBU news](https://tech.ebu.ch/news/2014/12/10/ebu-helps-measure-the-loudness-o)
- ATSC: −24 LKFS is the fallback target when there is no metadata, and it refers to the long-term loudness of the anchor element (typically dialog) — [TV Technology](https://www.tvtechnology.com/opinions/normalizing-dialog)
- The FCC CALM order incorporated all of A/85 into the regulations (47 CFR 73.682(e)) and relies on complaint patterns rather than audits — [TV Technology](https://www.tvtechnology.com/news/updated-fcc-issues-rules-to-calm-tv-ads)
- The A/85 2026 revision adds streaming guidance for metadata- and non-metadata codecs. California has enacted a CALM-style law for streaming ads — [SVG](https://www.sportsvideo.org/2026/07/16/atsc-releases-first-major-revision-to-a-85-audio-loudness-recommended-practice-since-2013/)
- Meta, TikTok, X, LinkedIn, Vimeo: searches found no platform documentation. Vendor numbers conflict (−10 to −12 vs −13 vs −14 vs −16 LUFS) — [OpusClip](https://opus.pro/blog/best-loudness-normalizers); [Cutscore](https://cutscore.io/blog/loudness-for-instagram-reels); [Critical Listening Lab](https://www.criticallisteninglab.com/en/learn/loudness)

### Inferences
- **−14 LUFS integrated is a sound default for aurmotion's "web/social" profile.** On YouTube it gets about 0 dB of attenuation, and quieter content would not be boosted, so delivering below −14 just sounds quieter than neighbouring videos. For Meta and TikTok it matches the most common unofficial number. If those platforms do not normalize at all, the outcome depends on the uploader.
- **True peak: use −1 dBTP as the hard ceiling, but default to −1.5 to −2 dBTP for social exports.** Every platform re-encodes to lossy AAC/Opus, and Spotify's guidance plus Netflix's −2 dBTP show the industry trend toward more headroom for lossy and loud masters. At −14 LUFS a −1.5 dBTP ceiling costs almost nothing.
- **Offer delivery presets instead of one number:** `web_social` (−14 LUFS / −1.5 dBTP), `podcast_audio` (−16 LUFS ±1 / −1 dBTP), `eu_broadcast` (−23 LUFS ±0.5 / −1 dBTP / s1 short-term ≤ −18), `us_broadcast` (−24 LKFS dialog-anchored / −2 dBTP, to be verified), `netflix_like` (−27 dialog-gated ±2 / −2 dBTP).
- When exporting mono VO-only assets, account for the ≈3 LU mono/stereo offset.
- The `web_social` profile should never be described in UI copy as a platform requirement. Call it a "recommended web target".

### Gaps
- No official YouTube Help page states −14 LUFS. The value rests on measurements by Ian Shepherd/MeterPlugs and others.
- The claim that YouTube Music only attenuates above about −7 LUFS appeared in one search snippet and was not verified.
- Whether Instagram, Facebook, TikTok, X, LinkedIn or Vimeo apply any loudness normalization: no primary source and no independent controlled measurement found. A self-run test would settle it: upload known −10/−14/−20 LUFS files and measure playback.
- Current exact EBU R 128 v5 tolerance (±0.5 vs ±0.2 LU) is a conflict between sources. The R128 v5 PDF was not opened.
- ATSC A/85:2026-07 numeric values (tolerance, true peak, streaming target) were not verified. The often-quoted "−2 dBTP" ATSC peak recommendation was not confirmed this session.
- AES77 (said to be the standardised TD1008) was not confirmed. Apple Music Sound Check (commonly said to be −16 LUFS) was not verified this session.

---

## 2. Loudness range (LRA), short-term loudness, and mobile playback

### Takeaway
Do not use LRA as a pass/fail metric for 15–90 s explainers. The EBU itself advises against LRA for programmes under one minute. Use short-term (3 s) and momentary (400 ms) maxima relative to the integrated target, borrowing EBU R128 s1's offsets (short-term ≤ integrated + 5 LU, momentary ≤ integrated + 8 LU). For mobile, assume little useful output below roughly 200–500 Hz on phone speakers. Key sounds need mid-range harmonics, and the video must work fully muted with captions.

### Cited Findings
- EBU Mode meters: Momentary = 400 ms window, Short-term = 3 s window, Integrated with a −10 LU relative gate (EBU Tech 3341). EBU Tech 3342 defines Loudness Range — [EBU loudness](https://tech.ebu.ch/loudness)
- A 2020 R 128 footnote advises against using LRA for programmes shorter than one minute, because there are too few data points — [EBU R128 v4 (PDF, via search snippet)](https://tech.ebu.ch/docs/r/r128v4_0.pdf)
- R 128 s1 (short-form/ads) caps short-term loudness at −18 LUFS (= target +5 LU) or momentary at −15 LUFS (= target +8 LU) at a −23 LUFS target — [EBU](https://tech.ebu.ch/news/2014/12/10/ebu-helps-measure-the-loudness-o)
- Some social-video tools hard-code LRA 11 with −14 LUFS / −1 dBTP. This is not backed by platform documentation — [instagit (auto-generated)](https://instagit.com/browser-use/video-use/loudness-normalization-targets-video-use/)
- Phone speakers: Waves says many cell-phone speakers start dropping off around 800 Hz. It suggests checking mixes through high-pass filters at 200/400/800 Hz on the master — [Waves](https://www.waves.com/tips-for-great-mixes-on-small-speakers)
- Sonarworks measured an iPhone 7 Plus with a usable range of about 500 Hz–10 kHz (steep drop below 600 Hz). It suggests a 400 Hz–6 kHz band-pass to simulate small speakers. Push bass harmonics instead of boosting below 80 Hz, and layer the bass with sounds of different harmonic content — [Sonarworks](https://www.sonarworks.com/blog/learn/make-your-mix-sound-great-on-small-speakers)
- Phone OEM processing and EQ presets can change low-end response, so results vary by device — [Sound & Vision HTC One measurements](https://www.soundandvision.com/node/111446)
- YouTube's Stable Volume (mobile) aims to reduce volume jumps within and between videos. Commentators flagged that it could squash music; the user can turn it off — [PhoneArena](https://www.phonearena.com/news/YouTube-experiments-with-Stable-Volume-feature-to-ensure-consistent-sound-in-videos_id149005/)

### Inferences
- **Checker metric for short pieces:** relative to the chosen integrated target I, flag if max short-term > I + 5 LU, or max momentary > I + 8 LU (s1 offsets carried over). At I = −14 LUFS: max ST ≈ −9 LUFS, max M ≈ −6 LUFS. A big "hit" that breaks this will be squashed by platform limiters or YouTube Stable Volume anyway.
- **Floor check:** flag long stretches (> 3 s) of short-term loudness more than about 20 LU below I that are not intentional silences. On phones in noisy places they are inaudible. This is an inference; no source gives a floor number.
- **Mobile-translation check:** render a 400 Hz–6 kHz band-passed copy and measure. (a) The VO must stay intelligible. (b) Each SFX tagged as important (click, reveal) should keep at least about 50% of its energy in that band. Sub-only impacts (an 808 boom with no transient) should be flagged as "invisible on phones". The thresholds are inferences based on the Sonarworks/Waves ranges.
- Because LRA is unreliable under 60 s, any LRA target should be advisory only (for example, report LRA but do not fail on it).

### Gaps
- No platform publishes LRA or short-term recommendations for web or social video.
- No 2024–2026 measurement study of current phone speakers (iPhone 15–17, Pixel) was found. The Sonarworks iPhone 7 Plus data is old. The Audiokinetic smartphone frequency-response article returned HTTP 403.

---

## 3. Voice-over vs music balance, ducking depth and timing

### Takeaway
Two different quantities get mixed up. (a) **Separation:** while VO is speaking, music sits about 15–24 dB below the voice in practitioner guides, and at least 20 dB below for WCAG AAA. (b) **Duck amount:** the gain reduction applied to an already-quiet bed is typically 6–12 dB on a first pass. Common first-pass timing: attack 30–80 ms, release 250–700 ms. The VO should be the loudness "anchor", as in ATSC A/85 and Netflix, and integrated loudness should be driven by the voice.

### Cited Findings
- Narration guide: start music about **18–24 dB under the voice** while someone is speaking, with more separation for dense or educational content and less for sparse emotional music — [Overseeros](https://www.overseeros.com/blog/background-music-volume-under-voiceover)
- Another production guide puts ducked music about **15–20 dB under** talking. Attribution is from a search summary and the page was not opened — [IRPR Sound](https://sounddesign.irpr.agency/guides/how-to-mix-audio-for-youtube/)
- WCAG 2.2 SC 1.4.7 (AAA), for prerecorded **audio-only** speech content: background sounds must be at least 20 dB below foreground speech, or absent, or switchable off. Short sounds of about 1–2 s are exempt. The W3C equates 20 dB to about "four times quieter" — [W3C Understanding 1.4.7](https://www.w3.org/WAI/WCAG22/Understanding/low-or-no-background-audio.html)
- Creator ducking guide: first-pass duck of about **6–12 dB**, attack **30–80 ms**, release **250–700 ms**. Keep dialogue, VO and music on separate tracks and clean the voice before ducking. Check on phone, laptop and headphones — [CapCut guide](https://www.capcut.com/create/audio-ducking-for-clear-dialogue-in-video)
- Sidechain operator docs: default ratio 4:1 gives a "typical music-under-speech" feel; 10:1 or more gives an obvious dip. Attacks of 1–10 ms duck instantly, while longer attacks fade down but let the first syllable spill through. Default threshold is −30 dBFS — [Vindral Composer docs](https://composer-docs.vindral.com/operators/operators-sidechain-ducking.html)
- A dedicated VO-ducking plug-in exposes attack 10–1000 ms and release 100–5000 ms, which shows how wide the practical ranges are — [VoxDucker manual](https://unitedplugins.com/VoxDucker/documentation); [Sound On Sound review](https://www.soundonsound.com/reviews/soundevice-digital-voxducker?amp)
- Community LUFS heuristics (not standards): dialogue around −16 LUFS with music around −24 LUFS, summing to about −14 overall — [Shotcut forum](https://forum.shotcut.org/t/video-volume/24529); streamer guide: voice −12 LUFS integrated, music −20 LUFS or quieter — [Voxbooster](https://voxbooster.com/blog/mix-voice-with-background-music)
- In broadcast, the loudness anchor is dialog: A/85's −24 LKFS is the long-term level of the anchor element — [TV Technology](https://www.tvtechnology.com/opinions/normalizing-dialog). Netflix measures dialog-gated — [Netflix](https://backlothelp.netflix.com/hc/en-us/articles/360001794307-Netflix-Sound-Mix-Specifications-Best-Practices-v1-5)
- Sono Sanctus (Wesley Slover): simple corporate explainers can work with just basic music and VO, and not every piece needs custom sound design — [School of Motion podcast](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)

### Inferences
- **Suggested checker targets when VO is present** (derived from the above):
  - VO short-term loudness (measured on the VO stem, gated to speech regions): within ±2 LU of the integrated target. At −14 LUFS that is −16 to −12 LUFS ST.
  - Music stem short-term loudness during VO regions: **≥ 15 dB below VO** (warn) and **≥ 20 dB** (pass "accessible"). Outside VO regions the music can come back up toward I − 3 to I − 6 LU. Treat these as heuristics.
  - Ducking automation: attack 30–80 ms, starting about 50–100 ms *before* the VO word onset (aurmotion has TTS word timestamps, so this can be look-ahead rather than reactive sidechain). Release 250–700 ms, plus a hold of about 150–300 ms to bridge inter-word gaps and avoid "pumping" between words. Hold values are an inference; no source gives them.
  - Never let the bed swell inside a sentence. Only release at phrase or sentence gaps of about 400 ms or more (inference based on release times).
- **Breath → hit rule check:** a 10–20 dB dip in the music right before a big cut is consistent with the separation ranges above. It works as a 'make room' move like ducking. Keep the dip release (the rise on the cut) fast, ≤ 30 ms or a hard cut, so the hit lands on the frame. See section 4 for timing tolerances.
- Since aurmotion knows the word timestamps, it should compute ducking deterministically (gain envelope keyed to TTS segments) rather than with a reactive compressor. That avoids attack spill on the first syllable, which the Vindral docs note as a trade-off of longer attacks.

### Gaps
- No authoritative (standards-body) number for VO-to-music separation in video exists. WCAG 1.4.7 covers audio-only content, and the rest are practitioner guides.
- No source with studio-specific ducking presets (for example from Antfood or Sonic Union) was found.

---

## 4. SFX in motion graphics and explainers: sync tolerance, repetition, density, silence

### Takeaway
Audiences tolerate sound that **lags** picture much more than sound that **leads** it. ITU-R BT.1359 puts the detectability window at **+45 ms (audio early) / −125 ms (audio late)** and acceptability at **+90 / −185 ms**. Production standards are far tighter: EBU R37 allows +40/−60 ms end-to-end, and ATSC IS-191 allows +15/−45 ms. For transient UI SFX (click, tick, impact) the safe rule is: never early by more than about 15–20 ms, never late by more than about 45 ms, ideally frame-accurate. Pros favour restraint: bland, functional whooshes, subtle clicks that confirm actions, removing rather than adding, SFX blended into the music's key and texture, and variation (multiple takes plus small pitch and level jitter) to avoid the "machine-gun" effect.

### Cited Findings
**Sync thresholds**
- ITU-R BT.1359 (1998): detectability about **+45 ms to −125 ms**, acceptability about **+90 ms to −185 ms** (positive = sound leads vision). It was derived from newsreader speech clips — [ITU-R BT.1359 (via search summary; PDF not opened)](https://itu.int/dms_pubrec/itu-r/rec/bt/R-REC-BT.1359-0-199802-S!!PDF-E.pdf); [Forasoft summary](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows); [arXiv 2212.01686 on content-dependence](https://ar5iv.labs.arxiv.org/html/2212.01686)
- The sign convention varies: NTIA states the same windows with flipped signs (positive = audio lags) — [NTIA/ITS (PDF via search)](https://its.ntia.gov/publications/download/11-474.pdf)
- EBU R37: per production stage +5/−15 ms; overall to transmitter **+40/−60 ms** — [Forasoft](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows)
- ATSC IS-191 judged BT.1359 inadequate for DTV and proposed sound never leading by more than **15 ms** or lagging by more than **45 ms** — [TV Technology – Managing lip sync](https://www.tvtechnology.com/opinions/managing-lip-sync-265013)
- Dixon & Spitz (1980) detection thresholds: continuous speech about 258 ms lag / 131 ms lead; **hammer transient about 188 ms lag / 75 ms lead**. Transients are detected more tightly than speech, especially when audio leads — [Forasoft](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows)
- Temporal binding windows are asymmetric. For speech, one EEG study found visual-leading windows of about 273 ms vs auditory-leading about 198 ms (n = 20). Binding is more likely when audio lags — [Frontiers in Neuroscience 2023](https://www.frontiersin.org/journals/neuroscience/articles/10.3389/fnins.2023.1067632/pdf); [Cecere, Gross & Thut 2016 (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4915493)
- One frame at 24 fps is about 41.67 ms — [Forasoft](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows)

**Design practice, repetition, restraint**
- Sono Sanctus: build sounds from layers. Neutral elements like whooshes "are so bland and boring, but they work". In the mix, "I want to remove things more than I want to add" — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Sono Sanctus: blend SFX with the music's texture. Audition synth presets against the music and build a **project-specific library that stays in key**. Animations with many sync moments give clear anchors for sound — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Motion UI practice: a subtle click when a toggle snaps into place, gentle whooshes for screen transitions, tiny interface sounds that confirm actions "without becoming distracting" — [Motion The Agency](https://www.motiontheagency.com/blog/sound-design-examples-before-after-in-motion)
- A typical tech-explainer SFX brief asks for sounds that reinforce what happens on screen without announcing themselves — [Upwork job post](https://www.upwork.com/freelance-jobs/apply/Sound-Designer-SFX-Ambience-for-Tech-Explainer-Videos_~022083223443294000502/)
- Machine-gun effect: randomizing the **transient** and the pitched part of the **tail** (even a random pitch envelope on one sample) "drastically reduces" it. Pitch-shifting the whole sound helps less — [VI-Control thread](https://vi-control.net/community/threads/if-you-had-only-one-snare-sample.138821/)
- Round robin = several samples for the same trigger, played alternately as variations — [Steinberg HALion docs](https://steinberg.help/halion/v7/en/halion/topics/editing_programs_and_layers/sound_editor_variation_groups_section_r.html). Game-audio practice: random variant selection plus small random pitch and volume per trigger — [Bugnet footsteps guide](https://bugnet.io/blog/how-to-implement-footstep-variation-to-avoid-repetition). A predictable fixed cycle can still sound mechanical — [KVR forum](https://www.kvraudio.com/forum/viewtopic.php?p=5360528)
- Do not overdo variation; fewer variations can sound more intentional — [SoundBridge](https://www.soundbridge.io/unlocking-natural-sound-with-round-robin-sampling-in-soundbridge)
- Antfood (sonic branding for Netflix, YouTube, Instacart): Labs writing argues for context first, so sound cues improve function, evoke positive emotion and avoid unnecessary friction — [Antfood Labs](https://antfood.com/labs); [sonic.antfood.com](https://sonic.antfood.com/)

### Inferences
- **Sync rule for aurmotion** (stricter than BT.1359, because UI SFX are transients and Dixon & Spitz show transients are detected sooner):
  - Hard fail: SFX onset (transient peak, not file start) earlier than visual event by **> 20 ms** or later by **> 60 ms**.
  - Target: transient within **−0 / +1 frame** of the visual event frame (audio at or just after the frame). Audio-late errors are far more forgiving than audio-early.
  - Align to the **transient peak** of the SFX file (pre-roll for whooshes/risers), not the file's first sample. Store a `sync_offset_ms` per SFX asset.
  - The ±120 ms in the current "breath → hit" rule is fine for the **dip** (pre-cut silence) but too loose for the **hit**. The hit/impact on the cut should use the transient rule above, because +120 ms audio-early exceeds even BT.1359 acceptability (+90 ms).
- **Variation rule:** at least 3 variants per frequently used SFX class (`type_char`, `click`). No identical variant on consecutive triggers (random without immediate repeat). Pitch jitter about ±50–100 cents for clicks and ticks (more is possible for `type_char`), gain jitter about ±1–2 dB. These numeric ranges are common convention and **not** stated in the sources; tune by ear.
- **Density and silence rules** (inference; no source gives numbers): cap foreground SFX at about 3–4 per second for `type_char` bursts (thin out further during typing), at most one "hero" SFX (reveal/morph/cut impact) per roughly 1–2 s, and no overlapping hero SFX. Suppress or attenuate minor SFX (by about 6–10 dB) while VO is speaking. This follows from the "remove rather than add" ethos and keeps VO clear.
- **Key/texture rule:** tonal SFX (chimes, pitched pops, risers) should be pitched to the music bed's key (aurmotion knows the bed's key from the stem metadata), following Sono Sanctus' "library in key" practice.

### Gaps
- No peer-reviewed or industry study gives a numeric "maximum SFX per second" or "percentage of silence" for explainers. Density limits remain heuristics.
- No interviews from Sonic Union, Echolab, Q Department, Box of Toys Audio or Mutato Muzika were retrieved (the search budget ran out). Antfood's detailed Labs articles returned HTTP 500.
- The audio-visual sync literature is mostly about speech or sports. Thresholds for abstract motion-graphics events (shape morphs) have not been specifically studied in the sources found.

---

## 5. Music: cutting to the beat, phrase alignment, tempo, stingers and sonic branding, licensed vs AI-generated music

### Takeaway
Practitioner consensus: cut on beats, not mid-beat. Put major visual changes on **bar downbeats and 4-bar phrase boundaries**. Save the biggest visual for the musical section change (drop). Match the music's start and end points to key on-screen moments, and if needed edit the ending "4 bars back". Sonic logos (Netflix "ta-dum") are short, designed through many iterations, and built from tension→release. On AI music: by late 2026 the major labels have settled with Udio (UMG, WMG) and with Suno (WMG only). Licensed "v2" models with download restrictions are rolling out. ElevenLabs Eleven Music has launched with indie licences (Merlin, Kobalt) and claims broad commercial clearance. Listeners mostly cannot tell AI from human music in blind tests, but most want labelling.

### Cited Findings
**Editing to music**
- Always cut on the beat; cutting mid-beat feels jarring. Prefer full bars or phrase endings — [RouteNote](https://licensing.routenote.com/blog/?p=9560)
- In most songs four bars make a phrase, which is where the music shifts. Visual cuts should land at the start of a bar or, better, at the end of a 4-bar phrase — [RouteNote](https://licensing.routenote.com/blog/?p=9560); [Artlist](https://artlist.io/blog/how-to-add-music-to-a-video/)
- Downbeats show as waveform spikes. Never cut in the middle of the peak, because it causes a pop — [Filmdaft](https://filmdaft.com/how-to-edit-video-clips-to-the-beat-of-music-the-easy-way/)
- Cutting only on downbeats can feel predictable. A hard cut on the 1/16-note pickup before the next downbeat, or skipping to the second downbeat, can be more engaging. Pair the musical drop with the biggest visual, and shorten shots to build energy — [Artlist / Storyblocks guides via search summary](https://artlist.io/blog/how-to-add-music-to-a-video/)
- If the track's natural ending does not fit, make the edit 4 bars back so the transition sounds natural — [Artlist](https://artlist.io/blog/how-to-add-music-to-a-video/)
- Sono Sanctus starts with the music first. Pacing and tempo should match the animation, and music start and end points should line up with key on-screen moments — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Library-music prices have fallen with subscription models. Usage-based licensing still governs the top end (TV, paid ads) — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)

**Sonic branding**
- Netflix "ta-dum": Todd Yellin gave Oscar-winning sound editor Lon Bender cues like tension, release and quirkiness. Bender made 20–30 variants; a front-runner included a goat bleat. The final sound reportedly combines a wedding ring tapped on a cabinet with a backward guitar chord, and debuted in 2015 — [Twenty Thousand Hertz](https://www.20k.org/episodes/netflix); [/Film](https://slashfilm.com/netflixs-signature-launch-sound-was-almost-the-bleating-of-a-goat); [Boing Boing](https://boingboing.net/2020/08/07/ta-dum-how-the-netflix-sound.html/amp)
- Antfood expands sonic logos into "dynamic sound ecosystems" for Netflix, YouTube, Instacart and others — [sonic.antfood.com](https://sonic.antfood.com/)
- Wesley Slover frames sound as an "invisible brand layer" with outcome-first audio, covering UX sounds in software and hardware — [By The Booth](https://www.bythebooth.com/insights/creative-tangent-wesley-slover-sound-the-invisible-brand-layer)

**AI music: legal and licensing status (as of Oct 2026)**
- WMG settled with Suno on 26 Nov 2025 and partnered with it. Suno will launch licensed models in 2026 to replace current ones, with paid audio downloads and some download restrictions; terms are private — [Rolling Stone](https://www.rollingstone.com/music/music-features/suno-warner-music-group-AI-music-settlement-lawsuit-1235472868/); [Bloomberg Law](https://news.bloomberglaw.com/ip-law/warner-music-settles-lawsuit-with-ai-music-startup-suno)
- UMG settled with Udio in Oct 2025, and WMG also settled with Udio. Udio has since barred song downloads under the major-label deals — [Bloomberg Law](https://news.bloomberglaw.com/ip-law/warner-music-settles-lawsuit-with-ai-music-startup-suno); [Digital Music News](https://www.digitalmusicnews.com/2026/04/09/suno-universal-music-lawsuit-settlement-impasse/)
- As of April 2026, UMG, Sony and Suno were reported at an impasse; the sticking point is distributing generated tracks outside the service. Sony had not settled with either company — [Digital Music News](https://www.digitalmusicnews.com/2026/04/09/suno-universal-music-lawsuit-settlement-impasse/)
- Klay Vision has deals with all three majors, and ElevenLabs and Google Lyria 3 are cited as licensed offerings — [Digital Music News](https://www.digitalmusicnews.com/2026/04/09/suno-universal-music-lawsuit-settlement-impasse/)
- ElevenLabs Eleven Music launched 5 Aug 2025 with licences from Merlin (indie labels) and Kobalt (publisher), and says it is cleared for broad commercial use. Kobalt artists must opt in, with revenue sharing — [BusinessWire](https://www.businesswire.com/news/home/20250805333301/en); [ETCentric](https://www.etcentric.org/?p=195108)
- A third-party guide (updated Aug 2026) says self-serve Eleven Music plans exclude film, TV and games from commercial clearance, while Enterprise covers all uses. Not verified against ElevenLabs terms — [invideo](https://invideo.io/blog/elevenlabs-music-ai-generator/)
- Deezer/Ipsos survey (Oct 2025; 9,000 people in 8 countries): 97% could not tell fully AI-generated tracks from a human one in a 3-clip test. 80% want 100% AI music labelled, and 52% were uncomfortable not being able to tell. The test had a narrow design (rock clips) — [DJ Mag](https://djmag.com/news/97-of-people-cant-differentiate-between-ai-generated-and-human-music-study-reveals); [Gigazine](https://gigazine.net/gsc_news/en/20251207-ai-music-undetectable)

### Inferences
- **Beat-grid rules for the checker:**
  - Scene cuts and "hero" events should land on a beat; snap tolerance about ±1 frame (≤ 42 ms at 24 fps, ≤ 33 ms at 30 fps). This is an inference using frame granularity and the sync windows in section 4.
  - Section changes (new scene or chapter) should prefer bar downbeats, and the biggest reveal should align with a phrase boundary (every 4 bars) or the track's section change.
  - Allow a configurable share of cuts (for example 20–30%) on off-beat pickups (1/16 before the downbeat) to avoid predictability.
  - Music must end on a musical ending (stem tail or stinger), never a hard truncation mid-bar. If the length mismatches, edit internally at a 4-bar boundary.
- **Tempo** is chosen from scene pacing. With a beat grid, average shot length should be a whole number of beats or bars (inference).
- **Logo sting:** a short tension→release motif that is reusable across videos and kept within s1-style short-term limits (section 2), so platform limiters do not squash it.
- **Licensing policy for aurmotion:** prefer providers with explicit commercial-use terms and label licences (licensed library stems, ElevenLabs Music on a plan whose terms cover advertising/online video, or future licensed Suno and Udio models). Store per-track licence provenance (provider, plan, date, terms version) in project metadata. Because 80% of surveyed listeners want AI music labelled, consider an optional disclosure field.

### Gaps
- No quantitative study links music tempo (BPM) to explainer pacing or retention.
- ElevenLabs' own current music terms (2026) were not read. The scope of self-serve commercial use remains unverified.
- The copyrightability of AI-generated music outputs (US Copyright Office position) was not researched this session.
- No first-hand interviews from Mutato Muzika, Sonic Union or Q Department about tech product films were retrieved.

---

## 6. Principles stated by sound designers and studios for motion and tech product films

### Takeaway
The few retrievable first-hand statements share these principles. Audio is not an afterthought; music comes first; sound follows picture through sync anchors; prefer subtraction to addition; use functional, "bland" whooshes and subtle clicks; tie SFX to the music's key and texture; prototype a short (about 15 s) demo before scaling; and define the goal and feeling rather than technical terms.

### Cited Findings
- Sono Sanctus tagline: "Don't let audio be an afterthought" — [Motion Hatch ep. 013](https://motionhatch.transistor.fm/episodes/013-how-to-think-about-sound-design-music-as-an-animator-w-wesley-slover)
- Sound design is a small share of budget with a large impact ("value add of sound design dollar for dollar") — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Build a demo of about 15 seconds of animation first, because clients react better to concrete sounds than to descriptions. Gather feedback as specific likes and dislikes — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Ask what the sound should accomplish and evoke, because misused musical terms cause confusion — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Accurate monitoring and room acoustics shape every decision. Headphones catch detail but fatigue the ears — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)
- Silent loops may be "only communicating half of their full potential" — [Motionographer](https://motionographer.com/2019/04/11/soundon-with-sono-sanctus/)
- Antfood: context first, so cues improve function, evoke positive emotions and avoid friction — [Antfood Labs](https://antfood.com/labs)

### Inferences
- Encode the "music first" principle in aurmotion's pipeline: choose and analyse the bed (beat grid, sections, key) **before** the animation's timing is finalised, so scene durations can snap to bars.
- Encode "remove before add" as a post-pass that drops the lowest-priority SFX when density or masking thresholds are exceeded, instead of lowering everything.
- A "15-second demo" maps naturally to an AI flow: generate a sound treatment for the first scene, get user approval, then propagate.

### Gaps
- Most named studios (Sonic Union, Echolab, Q Department, Box of Toys, Mutato Muzika, Sound Ideas) had no retrievable principle statements in this session. Further interviews (Motionographer, A Sound Effect, LBBOnline) would be the next step.

---

## 7. Accessibility: muted autoplay, captions, WCAG

### Takeaway
Feed-based social video often plays muted. The best-known numbers (85% of Facebook video views silent; 69% of US consumers watching with sound off in public) are old, publisher- or vendor-reported, and should be treated as directional. TikTok is the counter-example: 88% of users in a TikTok-commissioned Kantar study said sound is essential. Design rule: the story must survive muted (burned-in or sidecar captions, on-screen text), and the soundtrack must reward sound-on. On the web, WCAG requires a pause/stop/volume control for audio that autoplays longer than 3 s (1.4.2, Level A). Audio description (1.2.5, AA) is not needed if the narration already conveys all important visual information.

### Cited Findings
- As much as 85% of Facebook video views happen with sound off, according to multiple publishers (not Facebook data). This is an older Digiday report; its date was not verified this session — [Digiday](https://digiday.com/media/silent-world-facebook-video/)
- Verizon Media/Publicis survey (5,616 US consumers aged 18–54): 69% view video with sound off in public places, 25% in private places, and 80% are more likely to finish a video if captions are available. This is a secondary citation; the original study was not found — [Beey](https://www.beey.io/en/captions-increase-viewership-accessibility-and-reach-23486/); [TestParty](https://testparty.ai/blog/media-accessibility-statistics)
- Facebook video ads autoplay without sound with captions forced on — [3Play Media](https://www.3playmedia.com/?p=15072)
- TikTok/Kantar (2021, vendor-commissioned): 88% of users say sound is essential to TikTok; 73% would "stop and look" at ads with audio. TikTok-reported lifts from ads with sound: +6% purchase likelihood and +9% brand attitude — [TikTok Ads blog](https://ads.tiktok.com/business/en-US/blog/evolution-of-sound-volume-1); [Social Media Today](https://www.socialmediatoday.com/news/tiktok-shares-new-insights-into-the-importance-of-sound-for-marketing-promo/601569)
- WCAG 2.2 SC 1.4.2 Audio Control (Level A): if audio plays automatically for more than 3 s, there must be a way to pause or stop it, or a volume control independent of system volume. Failure F93 covers HTML5 media that autoplays without one. Sufficient techniques include G60 (sound stops within 3 s) and G171 (play only on user request) — [W3C Understanding 1.4.2](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html)
- WCAG 2.2 SC 1.2.5 Audio Description (Prerecorded), Level AA: required for prerecorded synchronized video, but not if the audio track already conveys all important visual information. Important on-screen text that is not spoken should be described in narration pauses — [W3C Understanding 1.2.5](https://www.w3.org/WAI/WCAG22/Understanding/audio-description-prerecorded.html)
- WCAG 2.2 SC 1.4.7 (AAA): for audio-only speech content, background at least 20 dB below speech, or none, or switchable off — [W3C Understanding 1.4.7](https://www.w3.org/WAI/WCAG22/Understanding/low-or-no-background-audio.html)

### Inferences
- **Captions are mandatory output.** aurmotion already has TTS word timestamps, so it should always emit a caption track (WebVTT/SRT) and offer a burned-in caption style for feed exports. Treat "story readable on mute" as a checker item: every VO claim has a visual or caption counterpart.
- **Audio description by design:** the VO script should verbalise important on-screen text and data (numbers, product names). Then 1.2.5 is satisfied without a separate AD track. The checker can diff on-screen text tokens against VO transcript tokens and flag important on-screen text that is never spoken.
- **Website embeds:** hero videos that autoplay must start muted or offer a visible pause/mute control within 3 s (1.4.2). aurmotion's web player and embed presets should default to `muted autoplay` + captions on.
- **Sound-on platforms (TikTok):** use a stronger music/SFX identity and a hook in the first seconds. Sound-off platforms (Facebook/LinkedIn feeds): captions and on-screen text carry the message.

### Gaps
- No 2024–2026 independent measurement of the sound-off share by platform (Instagram Reels, LinkedIn, YouTube Shorts) was found. The 85% and 69% figures are about 2016–2019 era and should not be quoted as current.
- WCAG 1.2.2 Captions (Prerecorded) level was not fetched this session. It is widely known as Level A but was not verified here.

---

## 8. Concrete, enforceable checker rules for aurmotion (synthesis)

### Takeaway
The rules below turn the sourced numbers above into machine-checkable thresholds. Each rule says whether it rests on a standard (S), platform documentation (P), practitioner guidance (G) or is an aurmotion design inference (I). Default delivery profile `web_social`: **−14 LUFS integrated ±1 LU, true peak ≤ −1.0 dBTP hard (−1.5 dBTP target)**.

### Cited Findings
| # | Rule (metric → threshold) | Severity | Basis |
|---|---|---|---|
| L1 | Integrated loudness (BS.1770, gated) = profile target ±1 LU (web_social −14; podcast −16 ±1; EBU −23 ±0.5; Netflix-like −27 dialog-gated ±2) | fail | P/S — [Spotify](https://support.spotify.com/artists/article/loudness-normalization/), [Apple](https://podcasters.apple.com/support/audio-requirements), [EBU](https://tech.ebu.ch/publications/r128), [Netflix](https://backlothelp.netflix.com/hc/en-us/articles/360001794307-Netflix-Sound-Mix-Specifications-Best-Practices-v1-5) |
| L2 | Below −15 LUFS on a web_social export → warn "YouTube will not boost this" | warn | community-measured — [Production Advice](https://productionadvice.co.uk/stats-for-nerds/) |
| L3 | True peak (4× oversampled) ≤ −1.0 dBTP hard; target ≤ −1.5 (≤ −2.0 if integrated louder than −14, or for the Netflix-like profile) | fail/warn | P/S — [Spotify](https://support.spotify.com/artists/article/loudness-normalization/), [Netflix](https://backlothelp.netflix.com/hc/en-us/articles/360001794307-Netflix-Sound-Mix-Specifications-Best-Practices-v1-5), [EBU s1](https://tech.ebu.ch/news/2014/12/10/ebu-helps-measure-the-loudness-o) |
| L4 | Max short-term (3 s) ≤ I + 5 LU; max momentary (400 ms) ≤ I + 8 LU | warn | S (offsets from R128 s1) — [EBU](https://tech.ebu.ch/news/2014/12/10/ebu-helps-measure-the-loudness-o) |
| L5 | LRA reported only, never failed, for content < 60 s | info | S — [EBU R128 v4 footnote](https://tech.ebu.ch/docs/r/r128v4_0.pdf) |
| L6 | Mono stems: compensate ≈3 LU vs stereo when targeting | info | G — [Podnews](https://podnews.net/article/lufs-lkfs-for-podcasters) |
| V1 | Music stem ST loudness during VO regions ≤ VO ST − 15 dB (warn) / − 20 dB (accessible pass) | warn | G/S — [Overseeros](https://www.overseeros.com/blog/background-music-volume-under-voiceover), [WCAG 1.4.7](https://www.w3.org/WAI/WCAG22/Understanding/low-or-no-background-audio.html) |
| V2 | Duck envelope: attack 30–80 ms, release 250–700 ms; duck starts ≥ 50 ms before the first word (look-ahead from TTS timestamps) | warn | G — [CapCut](https://www.capcut.com/create/audio-ducking-for-clear-dialogue-in-video); look-ahead is I |
| V3 | No bed release inside a sentence (only at word gaps ≥ about 400 ms) | warn | I |
| S1 | SFX transient vs visual event: audio-early ≤ 20 ms, audio-late ≤ 60 ms (target 0 to +1 frame) | fail | S-derived — [ATSC IS-191 / TV Tech](https://www.tvtechnology.com/opinions/managing-lip-sync-265013), [BT.1359 / EBU R37 via Forasoft](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows) |
| S2 | VO/lip/caption sync: audio-early ≤ 45 ms, audio-late ≤ 125 ms (BT.1359 detectability) | fail | S — [Forasoft](https://www.forasoft.com/learn/audio-for-video/articles-audio/lip-sync-itu-r-bt-1359-tolerance-windows) |
| S3 | Repeated SFX class: ≥ 3 variants; no identical variant twice in a row; per-trigger pitch and gain jitter > 0 | warn | G — [VI-Control](https://vi-control.net/community/threads/if-you-had-only-one-snare-sample.138821/), [Steinberg](https://steinberg.help/halion/v7/en/halion/topics/editing_programs_and_layers/sound_editor_variation_groups_section_r.html), [Bugnet](https://bugnet.io/blog/how-to-implement-footstep-variation-to-avoid-repetition); jitter magnitudes are I |
| S4 | SFX density: ≤ 1 hero SFX per 1.5 s; no overlapping heroes; minor SFX −6 to −10 dB under VO | warn | I (from "remove > add" — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast)) |
| S5 | Tonal SFX pitched to bed key | info | G — [School of Motion](https://www.schoolofmotion.com/blog/sono-sanctus-podcast-podcast) |
| M1 | Scene cuts / hero events within ±1 frame of a beat; section changes on bar downbeats; biggest reveal on a phrase or section boundary | warn | G — [RouteNote](https://licensing.routenote.com/blog/?p=9560), [Artlist](https://artlist.io/blog/how-to-add-music-to-a-video/) |
| M2 | Music ends on a musical ending or stinger; no mid-bar truncation; length edits at 4-bar boundaries | fail | G — [Artlist](https://artlist.io/blog/how-to-add-music-to-a-video/) |
| M3 | Breath→hit: dip 10–20 dB starting before the cut; the rise or hit transient lands per S1 (not ±120 ms) | warn | I + S1 |
| M4 | Licence provenance recorded for every music asset (provider, plan, terms version, AI or human) | fail | I — see [BusinessWire](https://www.businesswire.com/news/home/20250805333301/en), [DMN](https://www.digitalmusicnews.com/2026/04/09/suno-universal-music-lawsuit-settlement-impasse/) |
| A1 | Caption track emitted when VO exists; burned-in option for feed exports | fail | G — [Digiday](https://digiday.com/media/silent-world-facebook-video/), [3Play](https://www.3playmedia.com/?p=15072) |
| A2 | Important on-screen text appears in the VO transcript (otherwise flag for audio description) | warn | S — [WCAG 1.2.5](https://www.w3.org/WAI/WCAG22/Understanding/audio-description-prerecorded.html) |
| A3 | Web embed autoplay: muted by default, or a pause/mute control within 3 s | fail | S — [WCAG 1.4.2](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html) |
| D1 | Phone-band check (400 Hz–6 kHz band-pass): VO intelligible, and hero SFX keep meaningful energy in band | warn | G — [Sonarworks](https://www.sonarworks.com/blog/learn/make-your-mix-sound-great-on-small-speakers), [Waves](https://www.waves.com/tips-for-great-mixes-on-small-speakers) |

### Inferences
- The current plan (−14 LUFS / −1 dBTP / breath→hit ±120 ms) is broadly correct on loudness. It should (a) tighten the true-peak *target* to about −1.5 dBTP with −1.0 as the hard ceiling, (b) add short-term and momentary caps (L4), and (c) split breath→hit timing into a loose dip window and a strict hit window (S1), because a 120 ms audio-early hit is beyond BT.1359 acceptability.
- Measure all loudness rules on the final mixed and encoded file (after AAC encode), not only on the pre-encode mix. Lossy encoding can raise true peaks, which is the reason Spotify and Apple cite for −1/−2 dBTP headroom.
- Per-stem measurements (VO, music, SFX) are needed for V1, S4 and M3. aurmotion's stem-based engine makes this possible, unlike platforms that only see the final mix.

### Gaps
- ffmpeg `loudnorm` defaults (commonly I = −24, LRA = 7, TP = −2) and its two-pass linear mode were **not verified**, because the search budget ran out. Check https://ffmpeg.org/ffmpeg-filters.html#loudnorm before relying on defaults in code.
- Numeric thresholds marked (I) are aurmotion design choices, not sourced standards. Validate them with A/B listening tests or retention data.
