# AI Slop in Visual Design, Video and Motion Design: Definitions, Perception, Causes, Tells, Avoidance, Measurement

Research notes for aurmotion (AI motion studio on the Claude API). Researched 2026-10-23. The web search budget ran out before every planned query was done, so some gaps below are "not searched" rather than "no evidence exists" (marked as such).

Source-type legend used below: [STUDY] = survey, experiment, or measurement with stated method; [PRESS] = news or trade reporting; [OPINION] = essay, blog, or vendor content; [GUIDE] = official design guidance or spec; [PAPER] = academic paper.

---

## 1. Definitions: how "AI slop" is defined, and how it is applied to images, video, ads, UI and motion

### Takeaway
"Slop" is now dictionary-level vocabulary. Merriam-Webster (2025) and Macquarie (2025, as "AI slop") made it their word of the year. The working definition has three parts: low quality, mass-produced with generative AI, and pushed on people who did not ask for it. Academics add "superficial competence" and "asymmetry of effort". In design, the term has shifted from "broken AI output" (six fingers, morphing) toward "competent but generic output": the purple-gradient, Inter-font, centered-hero look that Anthropic itself calls "distributional convergence".

### Cited Findings
**Dictionary and word-of-the-year definitions**
- [PRESS] Merriam-Webster named "slop" its 2025 Word of the Year. Its definition is digital content of low quality, usually produced in quantity by AI. M-W president Greg Barlow tied search spikes to public awareness of fake or shoddy content — [TechCrunch, 2025-12-15](https://techcrunch.com/2025/12/15/merriam-webster-names-slop-the-word-of-the-year/); [ABC7](https://abc7.com/post/merriam-websters-2025-word-year-is-slop/18288780/)
- [PRESS] Macquarie Dictionary (Australia) named "AI slop" both its Committee's and People's Choice Word of the Year 2025. Its definition: colloquial, low-quality content created by generative AI, often containing errors, and not requested by the user. Honourable mentions included "clanker" — [The New Daily, 2025-11-25](https://www.thenewdaily.com.au/life/2025/11/25/ai-slop-is-word-of-the-year); [Euronews, 2025-11-26](https://www.euronews.com/2025/11/26/ai-slop-macquarie-dictionarys-word-of-the-year-is-a-sad-reflection-of-modern-anxieties)
- [PRESS/wiki] Wikipedia says the American Dialect Society also selected "slop" as its 2025 Word of the Year. Only Wikipedia was checked for this claim — [Wikipedia: AI slop](https://en.wikipedia.org/wiki/AI_slop)

**Origin and popularisation**
- [OPINION, primary] Simon Willison (8 May 2024) proposed "slop" as the AI-era equivalent of "spam". Not all AI content is slop: it becomes slop when it is mindlessly generated and pushed on someone who didn't ask for it. He considers sharing unreviewed AI content with others rude, and his personal rule is "don't publish slop" — [Simon Willison's Weblog](https://simonwillison.net/2024/May/8/slop/)
- [wiki] Wikipedia's lead definition: generative-AI content that seems to lack effort, quality or meaning, usually produced in high volume for advantage, money or deception. The term circulated on 4chan, Hacker News and YouTube from 2022. Willison popularised it rather than coining it. Visual canon: the 2024 Facebook "Shrimp Jesus" images, and a six-fingered Santa in *Call of Duty: Black Ops 6*. Philosopher Jonathan Gilmore describes the style as banal and realistic — [Wikipedia: AI slop](https://en.wikipedia.org/wiki/AI_slop)

**Academic definitions**
- [PAPER] Kommers et al., "Why Slop Matters" (arXiv 2601.06060, accepted to ACM AI Letters, Dec 2025), is a position paper. It defines slop by three prototypical features: superficial competence, asymmetry of effort, and mass producibility. It names three dimensions of variance: instrumental utility, personalization and surrealism. It also argues slop has social functions and an aesthetic of its own — [arXiv 2601.06060](https://arxiv.org/abs/2601.06060v1); [Wikipedia summary](https://en.wikipedia.org/wiki/AI_slop)
- [PAPER] Shaib, Chakrabarty, Garcia-Olano and Wallace, "Measuring AI 'Slop' in Text" (arXiv 2509.19163, Sept 2025), built a taxonomy from expert interviews. Binary slop judgments are somewhat subjective, but they track latent dimensions such as coherence and relevance. Fully automated measurement remains open — [arXiv 2509.19163](https://arxiv.org/abs/2509.19163v1)

**Application to UI/web design**
- [GUIDE, primary] Anthropic's own article (12 Nov 2025, Applied AI team) uses the term "distributional convergence". Its explanation: models sample from the high-probability center of training data, where "safe" design choices dominate, which yields "AI slop". Named tells: Inter font, purple gradients on white, minimal animations, default system fonts, flat solid backgrounds, clichéd palettes, predictable layouts and component patterns — [Claude: Improving frontend design through Skills](https://claude.com/resources/articles/improving-frontend-design-through-skills)
- [OPINION] The vibe-coded landing page has a recognised fingerprint. A centered hero holds a big H1, a subhead and two buttons over a purple-to-indigo glow. Below it sit three identical feature cards with emoji or thin-line icons, an indigo/violet-on-white palette, and a fixed section order (hero, logos, 3 features, testimonial, pricing, CTA) — [Superdesign, 2026-07-13](https://superdesign.dev/blog/fix-generic-ai-landing-page). A Claude plugin page adds Inter/Roboto, Lucide icons, generic bento grids, and "the same animations everywhere" — [claudedirectory.org](https://claudedirectory.org/plugins/landing-page-design)
- [OPINION] Generative tools converge on one look: glossy, saturated, symmetrical, smooth. Audiences spot it and tune it out — [Kompozy](https://kompozy.io/guides/the-ai-design-aesthetic)

**Application to ads and video**
- [wiki/PRESS] Wikipedia's AI slop article catalogues ad cases under the slop label. Its ad examples are Coca-Cola (2024, again 2025), McDonald's Netherlands (2025), Paramount's *Novocaine* promo, A24's *Civil War* posters, Activision fake game ads, and Svedka's Super Bowl LX spot — [Wikipedia: AI slop](https://en.wikipedia.org/wiki/AI_slop)

### Inferences
- aurmotion's internal definition can combine Willison's "unrequested, unreviewed" criterion with Kommers' "superficial competence + asymmetry of effort". A video that is technically clean but interchangeable, unreviewed, or effortless to produce is slop even with no visible glitches. This matches aurmotion's framing better than a "glitch-only" definition.
- The design-world meaning has moved from failure artifacts (2022–2024: fingers, morphing) to fluent genericness (2025–2026: purple gradients, Inter, bento). aurmotion's code-based pipeline is mostly immune to the first kind and highly exposed to the second.

### Gaps
- Oxford's and Collins' 2025 choices were not checked. The American Dialect Society claim rests on Wikipedia only.
- No formal definition of "motion slop" specifically was found in dictionary or academic sources.

---

## 2. Audience perception: surveys and studies on AI-generated ads and visuals

### Takeaway
The evidence splits. Explicit attitudes are clearly negative: 45–58% would trust a brand less, and 78% prefer human-made ads. Neuro and implicit measures show weaker memory encoding and a "something is missing" feeling. Yet blind effectiveness tests (System1, Kantar) often score AI ads as well as or better than human-made ones. The penalty seems to come from (a) visible AI tells or low craft and (b) disclosure or awareness, not from AI use as such. Brand presence tends to be weaker in AI ads.

### Cited Findings
**Neuroscience and implicit measures**
- [STUDY, vendor] NielsenIQ (Dec 2024, presented at CES 2025): n > 2,000 viewers watched low- to high-quality AI ads, with EEG on about 150 of them, plus a survey. Consumers intuitively identified most AI ads and rated them less engaging, calling them annoying, boring and confusing. Even high-quality AI ads produced weaker memory activation than traditional ads; NIQ suggests a mismatch with existing memory structures. Low-quality visuals raised cognitive load and distracted from the message. NIQ also notes a possible negative halo on the brand. The press release gives no effect sizes — [NIQ press release](https://nielseniq.com/global/en/news-center/2024/niq-research-uncovers-hidden-consumer-attitudes-toward-ai-generated-ads/); [BusinessWire](https://www.businesswire.com/news/home/20241212354811/en/NIQ-Research-Uncovers-Hidden-Consumer-Attitudes-Toward-AI-Generated-Ads)
- [STUDY, vendor] Kantar's Link+ facial-coding test (Affectiva) compared Coca-Cola's 2024 "people" ad with its 2025 "animals" ad. The 2025 animals version scored stronger on most metrics. The 2024 people version provoked more surprise than smiles, which Kantar attributes to the characters' static facial expressions and lack of an emotional arc. Some viewers recognising it as AI created a disconnect. Kantar's broader analysis of 356 AI-generated ads found a performance spread similar to traditional ads. Obvious or poorly integrated AI hurts, AI ads evoke emotion but not always as intended, and brand presence tends to be weaker — [Research Live, 2025-12-17](https://www.research-live.com/article/news/effective-creative-principles-remain-the-same-whether-or-not-ads-use-ai-finds-kantar/id/5145503)
- [STUDY, vendor, older] Kantar (Nov 2023) tested 9 (partially) AI-generated ads with Link AI. Six of nine scored above average on Demand Power, and 3 of 6 fully AI ads ranked in the top 30%. Quality varied widely. The strongest cases kept a human script or director, and in Coca-Cola "Masterpiece" the product stayed the hero — [Kantar](https://www.kantar.com/inspiration/analytics/the-future-of-generative-ai-in-advertising-efficiency-without-effectiveness)
- [STUDY, vendor] System1 scored Coca-Cola's 2024 AI "Holidays Are Coming" 5.9 out of 6 stars, its maximum, in the US and UK. Respondents were not told it was AI-made. System1 argued the online backlash may be overstated — [System1](https://system1group.com/ad-of-the-week/ai-or-no-ai-coke-gets-the-christmas-love); [MediaPost](https://www.mediapost.com/publications/article/401376/not-everyone-hated-that-ai-generated-coca-cola-hol.html); [Adweek, 2024-12-17](https://www.adweek.com/creativity/how-coca-colas-ai-holiday-ad-went-from-praise-to-rage/)

**Explicit attitude surveys**
- [STUDY] YouGov Australia, 7–12 May 2026, n=1,046 adults, weighted:
  - 45% would trust a brand less if its ads were mainly AI-made (21% "much less"). 44% would be less likely to consider the brand.
  - 86% want clear disclosure, and 55% say brands should always disclose.
  - Only 34% are confident they can spot AI ads. 48% feel uneasy or sceptical about the brand behind an AI ad, and 22% enjoy AI ads as much as non-AI ads.
  - Most-accepted categories are entertainment/gaming and tech (20% each). 33% accept AI ads in no category. Gen X and Boomers are more negative than Gen Z and Millennials.
  - [YouGov](https://yougov.com/articles/54818-45-of-australians-say-ai-generated-ads-would-make-them-trust-a-brand-less)
- [STUDY, vendor] Canva State of Marketing and AI Report 2026 (published May 2026; 3,547 consumers and 1,415 marketing leaders across 7 countries):
  - 78% of consumers would rather see ads made by people, even if AI made better ones.
  - 70% say AI-made ads seem to lack something.
  - 87% believe the best advertising needs a human element.
  - References to "AI slop" rose about ninefold in media monitoring, and 41% of marketing leaders call slop a major challenge.
  - [The Next Web, 2026-05-14](https://thenextweb.com/news/canva-ai-marketing-consumer-trust-gap-report)
- [STUDY, secondary] Gartner (US, Oct 2025, n=1,539): 50% would prefer to do business with brands that do not use GenAI in consumer-facing messages, ads and content. Seen only via secondary coverage — [ContentGrip](https://www.contentgrip.com/ai-disclosure-brand-trust/); [Rolling Stone CA](https://ca.rollingstone.com/culture/brands-are-beginning-to-turn-against-ai)
- [STUDY, secondary, unverified] IAB with Sonata Insights (2026): 82% of ad executives believe Gen Z and Millennials feel positively about AI ads, but only 45% of those consumers do. Seen only via a search summary, not verified at source — [IAB](https://www.iab.com/news/iab-releases-industrys-first-ai-transparency-and-disclosure-framework-to-guide-responsible-advertising-in-a-generative-ai-landscape/)
- [STUDY, secondary, unverified] Yahoo with Publicis Media (2024, n > 1,200 US): AI ads with noticed disclosures reportedly lifted ad trustworthiness 73%. Seen only via a Substack summary, and it contradicts the label-penalty findings below — [AI Marketing Ethics Substack](https://aimarketingethics.substack.com/p/unmasking-ai-in-advertising)
- [unverified] A claimed Nielsen 2025 result (human-crafted campaigns +43% unaided recall, +37% emotional engagement) appears only in a trade-site summary — [Agency Reporter](https://www.agencyreporter.com/?p=83524)

**Audio and voice perception**
- [STUDY, vendor] Studio Resonate with CloudArmy, n=1,300 US: telling listeners they would hear AI voices lowered trust by 27%, even when the voices were human. Listeners identified AI voices at chance level — [ContentGrip](https://www.contentgrip.com/studio-resonate-ai-voice-study/)
- [STUDY, vendor] Azerion white paper (UK, n=3,000, July 2026): only 29% who heard the AI version identified it as artificial (headline: 37% fooled into thinking it human). Accented synthetic voices drove larger recommendation gains than neutral narration — [PPC Land](https://ppc.land/azerion-study-finds-ai-ad-voices-fool-37-of-listeners-into-thinking-human/)
- [STUDY, vendor] WPP Media with Choreograph and MediaScience (neuromarketing): synthetic voiceovers matched human ones on engagement and purchase intent. Respondents preferred voices they believed were human, and fewer than half could identify AI voices — [WPP Media](https://www.wppmedia.com/news/ai-voices-audio-ads)
- [STUDY, vendor] Adobe Express (2026, n=850): 58% would trust a brand less if it used AI voices in ads, and 77% trust human voices most — [Adobe](https://www.adobe.com/express/learn/blog/ai-audio-consumer-trust)

### Inferences
- The robust pattern: labels and visible tells drive the penalty, while blind quality drives effectiveness. For a code-generated motion studio, the practical goal is "no visible AI tells + strong brand presence + craft". Disclosure policy is a separate brand-trust decision.
- NIQ's "weaker memory activation even for high-quality AI ads" and Kantar's "weaker brand presence" point to the same need. aurmotion's lint should include brand-presence checks (logo or product on screen time, brand colors, distinctive brand assets) as well as anti-tell checks.
- Kantar's static-expressions finding generalises to motion: elements that hold without secondary motion or an emotional arc read as lifeless. The fix is purposeful variation over time, not more motion.

### Gaps
- No Getty, Adobe or YouGov US data on AI imagery specifically: the search budget was exhausted before these could be checked.
- No peer-reviewed disclosure experiments retrieved (search budget exhausted).
- No study found that isolates motion-design tells (easing, stagger) and their effect on viewer perception. All perception data concern AI video, imagery or voice in general.

---

## 3. Case studies of backlash: what viewers actually criticised

### Takeaway
Criticism falls into four buckets:
- Continuity and physics errors: faces change between shots, trucks gain extra wheels, robots look uncanny.
- Missing warmth or "soul", with "soulless" recurring across cases.
- Tone and concept failures (McDonald's NL).
- Meta-objection to replacing artists.

Brands learned partially: Coca-Cola 2025 dropped AI humans for animals. Yet production-side craft claims ("thousands of takes", "this was a film") did not offset the perception.

### Cited Findings
- [PRESS] Toys"R"Us, "Origin Story" (Sora, premiered at Cannes, June 2024). The protagonist (young Charles Lazarus) looked like a different person in each shot, with a glossy, uncanny AI look and trouble rendering hands. Some viewers compared it to a fever dream, and director Joe Russo called it bad. A counter-view argued consumers wouldn't notice the inconsistencies and that the real flaw was the voiceover — [Decrypt](https://decrypt.co/237017/ai-film-toys-r-us-sora-controversy); [Cointelegraph](https://cointelegraph.com/news/toys-r-us-sora-ai-generated-ad-ripped-by-critics); [eMarketer](https://www.emarketer.com/content/toys-r-us-unveils-sora-ai-ad-criticism-cmo); [The Grain AI (counterpoint)](https://thegrainai.substack.com/p/toysrus)
- [PRESS] Coca-Cola 2024, a remake of the 1995 "Holidays Are Coming". Critics, including animator Alex Hirsch, said AI sucked the warmth out of a classic. The irony of the "Real Magic" tagline was noted. System1 nonetheless scored it 5.9/6 in blind tests — [Adweek](https://www.adweek.com/creativity/how-coca-colas-ai-holiday-ad-went-from-praise-to-rage/); [Today](https://www.today.com/today/amp/rcna180647); [Wikipedia](https://en.wikipedia.org/wiki/AI_slop)
- [PRESS] Coca-Cola 2025 (Nov 2025). It avoided AI humans and featured animals instead, including off-season ones such as pandas, a sloth and seals. Viewers spotted trucks with an extra row of wheels in some shots. Comments called it "scary", "soulless" and "uninspiring". The global CMO reportedly said AI cut the timeline from about a year to about a month — [Scripps News](https://www.scrippsnews.com/business/company-news/coca-colas-new-ai-generated-reboot-of-its-classic-holiday-ad-has-some-people-outraged); [Campaign](https://campaignlive.com/article/coca-cola-reignites-ai-ad-debate-new-holiday-campaign/1938664); [RetailBoss](https://retailboss.co/coca-colas-ai-generated-holiday-campaign-and-the-backlash-that-went-viral)
- [PRESS] McDonald's Netherlands, "It's the Most Terrible Time of the Year" (45s, by TBWA\Neboko, produced by The Sweetshop). Released 6 Dec 2025 and pulled 9 Dec 2025. Criticism centred on creepy, unsettling visuals, an oddly violent tone, and a cynical, unfun concept; TechRadar's headline uses "soulless". McDonald's called it an "important learning". The Sweetshop's CEO said the team "hardly slept" for seven weeks producing thousands of takes, insisting it was a film, not an AI trick — [NBC News](https://www.nbcnews.com/world/europe/mcdonalds-ai-generated-christmas-advert-social-media-backlash-rcna248590); [TechRadar](https://www.techradar.com/ai-platforms-assistants/mcdonalds-pulls-ai-generated-christmas-ad-after-backlash-over-soulless-visuals-and-holiday-chaos); [Mediaweek](https://www.mediaweek.com.au/diabolical-mcdonalds-pulls-ai-christmas-ad-after-backlash)
- [PRESS] Svedka, Super Bowl LX (8 Feb 2026). Billed as the first "primarily" AI-generated national Super Bowl ad, with a rebuilt Fembot mascot plus a male robot in a nightclub. It was criticised as sloppy and uncanny; an early YouTube tally showed 67 likes against 276 dislikes. The CMO said ideas still come from the brand team. "Universally panned" framing comes from social comments, not a survey — [eMarketer](https://www.emarketer.com/content/svedka-bets-on-ai-super-bowl-brands-gauge-consumer-sentiment); [AOL](https://www.aol.com/articles/weird-svedka-vodka-ai-super-212120204.html); [Daily Campus](https://dailycampus.com/2026/02/11/disappointed-with-this-years-super-bowl-ads-blame-ai)
- [PRESS] The reverse also happens. Quip's 2026 ad was not AI-generated, but people were convinced it was. Apple's Quip campaign is cited as showing the human labour behind the ad — [Modern Retail](https://www.modernretail.co/marketing/quips-latest-ad-wasnt-ai-generated-people-were-convinced-it-was/); [DesignRush](https://news.designrush.com/no-ai-disclaimers-brands-consumer-trust-2026)
- [PRESS] Other brands named in coverage of AI-ad criticism: Levi Strauss; Lego (apologised for some generative AI use) — [Rolling Stone CA](https://ca.rollingstone.com/culture/brands-are-beginning-to-turn-against-ai)

### Inferences
- The recurring visual complaints map directly onto aurmotion rules:
  - Identity or continuity drift (Toys"R"Us faces, Coke wheels) maps to "no continuity between scenes".
  - Static expression and no arc (Kantar on Coke 2024) maps to holds with no life.
  - "Soulless" or "no warmth" maps to generic music, generic copy and no concept.
- McDonald's shows that craft effort does not rescue a weak or off-tone concept. aurmotion's checks need a concept/tone gate (brief-to-message fit), not only visual lint.
- Quip shows that some polished-but-generic aesthetics get read as AI even when human-made. Avoiding the "look" matters regardless of the production method.

### Gaps
- No frame-level critique, e.g. motion-design reviews analysing timing or easing in these ads, was found.
- Post-air effectiveness data for McDonald's NL and Svedka was not found.

---

## 4. Causes: why AI-generated design converges

### Takeaway
Several mechanisms reinforce each other:
1. Statistical "regression to the center" of training data. Anthropic calls this "distributional convergence".
2. Post-training mode collapse, driven by "typicality bias" in human preference data.
3. Inherited framework and tutorial defaults: Tailwind indigo, Inter, Lucide, shadcn-style cards.
4. Vague prompts with no reference, which let the model fill gaps with the average.
5. Iteration that ratchets toward the center ("improve this").
6. For code-based video, a medium ceiling: whatever a web page can render, with no real assets.

Closed AI-to-AI loops converge to about 12 generic visual motifs ("visual elevator music").

### Cited Findings
- [GUIDE, primary] Anthropic attributes this to distributional convergence. Without direction, Claude samples from the high-probability center, where safe design choices dominate. The result is safe, familiar and easy to dismiss. A second-order effect: even when told to avoid common fonts, Claude converges on Space Grotesk — [Claude article](https://claude.com/resources/articles/improving-frontend-design-through-skills)
- [PAPER] Zhang et al., "Verbalized Sampling" (ICML 2026; arXiv 2510.01171). Mode collapse is driven mainly by data, through "typicality bias": annotators systematically prefer familiar text. This was shown on UltraFeedback, HelpSteer-v2 and Skywork, with larger models affected more. The fix is a training-free prompt asking for several responses with their probabilities — [arXiv 2510.01171](https://arxiv.org/abs/2510.01171v3); [PMLR](https://proceedings.mlr.press/v306/zhang26hy.html)
- [PAPER] Hintze, Proschinger Åström and Schossau, *Patterns* (Dec 2025). SDXL and LLaVA were run in a caption-to-image loop: 700 trajectories, 7 temperatures, 100 iterations each. All runs converged to near-identical generic imagery, which the authors call "visual elevator music", in 12 dominant motifs such as stormy lighthouses, palatial interiors, Gothic cathedrals, urban night scenes and pastoral villages. The convergence held across model pairs, which the authors attribute to high-probability attractors in training data. The language model explained about 13.6% of variance in drift and the image model 0.2% — [PMC12827715](https://pmc.ncbi.nlm.nih.gov/articles/PMC12827715/); [DIYPhotography](https://www.diyphotography.net/study-ai-image-generators-shrink-creativity-to-just-12-default-styles/). A critique cautions that this shows closed AI loops, not cultural stagnation as a whole — [MacMyths](https://macmyths.com/ai-can-cause-cultural-homogenization-but-this-study-does-not-prove-culture-is-stagnant/)
- [PAPER] Doshi and Hauser, *Science Advances* (July 2024; about 293 writers and 600 evaluators per the Dryad notes). AI-assisted stories were rated more creative individually, especially for less creative writers, but were more similar to each other. The authors frame this as a social dilemma: individually better, collectively narrower — [PMC11244532](https://pmc.ncbi.nlm.nih.gov/articles/PMC11244532); [Dryad dataset](https://datadryad.org/dataset/doi:10.5061/dryad.qfttdz0pm)
- [PAPER] Zhou and Lee, *PNAS Nexus* (2024), covering more than 4 million artworks from more than 50,000 users. Text-to-image AI raised productivity 25% and favorites per view 50%, but average novelty declined while peak novelty rose — [PMC10914360](https://pmc.ncbi.nlm.nih.gov/articles/PMC10914360)
- [OPINION] The Tailwind indigo hypothesis: Tailwind UI demos used `bg-indigo-500` as a neutral placeholder. Those examples spread through tutorials and GitHub, and models learned that "modern web design = purple buttons". Both sources claim Adam Wathan apologised on X in August 2025 (more than 1M views) — [prg.sh, 2025-10-26](https://prg.sh/ramblings/Why-Your-AI-Keeps-Building-the-Same-Purple-Gradient-Website); [925 Studios](https://www.925studios.co/blog/ai-slop-design-tells); [chaiovercode Substack](https://chaiovercode.substack.com/p/why-does-ai-make-everything-blue). **Unverified:** I could not find Wathan's post or any primary source for the apology; treat it as folklore until confirmed.
- [OPINION] Every generator is trained on the same web, so a vague prompt makes them all reach for the same few headline formulas — [Superdesign](https://superdesign.dev/blog/fix-generic-ai-landing-page)
- [OPINION] The UX Collective essay "AI design isn't ugly, it's fluent" argues revision prompts like "improve this" ratchet output toward the center of the distribution rather than away from it. Seen via search snippet only; the page returned 403 — [UX Collective](https://uxdesign.cc/ai-design-isnt-ugly-it-s-fluent-and-thats-the-problem-131b2f4eb78c)
- [OPINION, vendor] Claude/LLM-written Remotion videos look flat because the model only writes React code. The ceiling is what a web page can render: no lighting, materials or real 3D unless supplied as assets. With no assets, type becomes the only content. Models default to a dark background, glowing headline, gradient blob and pill buttons, with every element fading and sliding in on the same spring. The author is a video editor at AutoAE, which sells templates — [AutoAE, 2026-10-07](https://autoae.online/blog/claude-remotion-videos-look-flat)
- [OPINION, vendor] AI video models learn motion patterns from their training data and reproduce the easing found there. Missing easing (abrupt constant-speed starts and stops) is a reviewer tell — [Morphic glossary](https://morphic.com/ai-glossary/easing-easing-functions)
- [OPINION] Popular Remotion prompt recipes prescribe a fixed story arc (avatar, to-do list, crossed-out fix, logo reveal, CTA), and tutorials default to "dark background + restrained springs". Shared recipes create shared looks — [Tella](https://www.tella.com/blog/how-to-use-remotion-agent-skills-with-claude-code); [Blotato](https://www.blotato.com/blog/make-ai-videos-with-claude-code)

### Inferences
- For aurmotion (Claude writing motion code), the main risks are distributional convergence, shared templates and recipes, and a medium ceiling with no assets, not image-model artifacts.
- Anti-default lists create second-order defaults: Space Grotesk replaced Inter. Any banned-token list should be complemented by brand-derived positive constraints and by rotation or diversity checks across a project's outputs.
- Verbalized Sampling suggests a practical generation tactic: ask Claude for N distinct concepts or styles with self-estimated probabilities, then pick from the low-probability tail before writing code.
- Iteration without new information (more reference, new constraints, real assets) is likely to converge further, per the "improve this" ratchet. Critique loops should inject specific deltas.

### Gaps
- No primary source for the Tailwind/Wathan apology (unverified).
- No empirical study of convergence in LLM-generated UI or motion code specifically, e.g. measuring palette or font frequency across thousands of generated sites. Only anecdotal or vendor evidence exists.
- No shadcn-specific primary source was found.

---

## 5. Concrete tells: static visuals, motion, typography/copy, audio

### Takeaway
Tells are now well catalogued for static UI and copy. Several are machine-detectable: Impeccable has 62 deterministic rules, and Superdesign's rule is "four or more tells = average page". Motion tells are less formally documented, but practitioners converge on the same few:
- the same fade/slide on the same spring everywhere;
- bounce or elastic easing;
- missing or uniform easing;
- motion for its own sake;
- AI-video physics and continuity drift.

On-screen text timing can be measured against subtitle standards (Netflix: at most 20 characters per second for adults, at least 5/6 s per event).

### Cited Findings

**(a) Static visual and UI tells**
- [GUIDE] Anthropic names Inter, Roboto, Open Sans, Lato, Arial and system fonts; purple gradients on white; flat solid backgrounds; timid, evenly distributed palettes; predictable layouts — [Claude article](https://claude.com/resources/articles/improving-frontend-design-through-skills)
- [OPINION/tool] Impeccable (Paul Bakaus, Apache-2.0) has a deterministic CLI detector, `npx impeccable detect`, with 62 rules and no LLM. It runs on files or live URLs (rendered DOM and computed styles), via a browser extension, or as an edit hook. Named rules include:
  - overused fonts (Inter, Arial, system);
  - purple-to-blue gradients;
  - gray text on colored backgrounds;
  - pure black or pure gray (tint neutrals instead);
  - bounce/elastic easing (described as dated);
  - dark glows;
  - cards nested in cards;
  - side-tab (side-stripe) borders;
  - cramped padding and skipped heading levels;
  - line length and small touch targets;
  - a rounded-square icon tile above every heading.

  The project calls these the fingerprints of 2024–2025 AI work. It also has an "AI Slop Test": would someone immediately believe AI made this? — [GitHub pbakaus/impeccable](https://github.com/pbakaus/impeccable); [Impeccable docs](https://www.mintlify.com/pbakaus/impeccable/introduction); [Emelia guide](https://emelia.io/hub/impeccable-ai-design-skill)
- [OPINION] Superdesign's audit list:
  - mad-lib headline ("The AI-powered [X] for modern [Y]");
  - centered hero over a purple/indigo glow;
  - three identical feature cards with emoji or line icons;
  - indigo/violet on white with a single accent and subtle gradients;
  - stock section order;
  - interchangeable benefit copy.

  Four or more of these means "an average page, not a distinctive one" — [Superdesign](https://superdesign.dev/blog/fix-generic-ai-landing-page)
- [OPINION] Additional tells: white or light-gray background, rounded corners, subtle shadows, and three icon boxes in a grid. These pages also lack visual hierarchy, type pairing, error states and accessibility — [prg.sh](https://prg.sh/ramblings/Why-Your-AI-Keeps-Building-the-Same-Purple-Gradient-Website)
- [STUDY-ish/OPINION] Creative Boom's State of Creativity 2026 survey (open, self-selected, sample size not stated) lists 10 trends creatives are "so over":
  - AI slop: polished, generic AI imagery;
  - AI caricatures;
  - glassmorphism / "liquid glass", amplified by Apple's 2025 Liquid Glass;
  - gradients, now the default output of AI tools and templates;
  - lazy minimalism;
  - lazy maximalism;
  - Canva/template culture;
  - Y2K nostalgia;
  - bento grids;
  - motion for motion's sake.

  [Creative Boom, 2026-04-21](https://creativeboom.com/insight/10-trends-creatives-are-so-over-in-2026/)
- [OPINION] Generic AI visual output: glossy, saturated, symmetrical, smooth — [Kompozy](https://kompozy.io/guides/the-ai-design-aesthetic). The fingerprint is Inter, an indigo-to-purple gradient, and three rounded cards. Counter-trend: imperfection, grain and visible handmade touches, with Canva's 2026 trend framing "Imperfect by Design" (secondary) — [925 Studios](https://www.925studios.co/blog/ai-slop-design-tells)
- [OPINION, vendor] Code-generated video tells: dark background, glowing headline, gradient blob, pill buttons; frames that are type-only for lack of assets; no lighting, material or depth; system-font fallback when a font fails to load; headlines breaking awkwardly across lines; dead stretches — [AutoAE](https://autoae.online/blog/claude-remotion-videos-look-flat)

**(b) Motion tells**
- [OPINION, vendor] Elements fade and slide in with the same spring, so each scene feels like the last. The fix is to specify order, stagger timing, spring damping, hold durations and exit direction, with a distinct easing curve per element type — [AutoAE](https://autoae.online/blog/claude-remotion-videos-look-flat)
- [OPINION/tool] Bounce/elastic easing is flagged as dated. Dark glows are a detector target — [Impeccable](https://github.com/pbakaus/impeccable)
- [STUDY-ish] "Motion for motion's sake" in brand guidelines, typography and demo reels is seen as dishonest by surveyed creatives — [Creative Boom](https://creativeboom.com/insight/10-trends-creatives-are-so-over-in-2026/)
- [OPINION] AI landing pages use "the same animations everywhere" — [claudedirectory.org](https://claudedirectory.org/plugins/landing-page-design). Anthropic lists "minimal animations" as a tell, and recommends one orchestrated page-load sequence with staggered reveals over scattered micro-interactions — [Claude article](https://claude.com/resources/articles/improving-frontend-design-through-skills)
- [GUIDE] IBM Carbon motion rules:
  - Choose productive motion (subtle, efficient) or expressive motion (reserved for occasional, important moments).
  - Duration tokens: 70, 110, 150, 240, 400 and 700 ms. Duration should scale with distance or size change, and micro-interactions use ease-out at 90–120 ms.
  - Easing differs by role. Productive: standard `cubic-bezier(0.2,0,0.38,0.9)`, entrance `(0,0,0.38,0.9)`, exit `(0.2,0,1,0.9)`. Expressive: standard `(0.4,0.14,0.3,1)`, entrance `(0,0,0.3,1)`, exit `(0.4,0.14,1,1)`.
  - Avoid easing that is unnatural, distracting or purely decorative. If average users notice motion often, minimise it.
  - Each motion should be individually considered, related movements unified, and large transitions should keep continuous elements that guide the eye.

  [Carbon Design System: Motion](https://carbondesignsystem.com/elements/motion/overview/)
- [GUIDE] Vercel Web Interface Guidelines:
  - Animate only to clarify cause and effect or for deliberate delight.
  - Choose easing by what changes (size, distance, trigger).
  - Animate `transform`/`opacity` and never `transition: all`.
  - Anchor transform-origin to where motion physically starts; animations must be interruptible.
  - Avoid autoplay except muted, non-essential loops, and honour `prefers-reduced-motion`.
  - Loaders: a 150–300 ms show-delay and a 300–500 ms minimum visible time.

  [Vercel Design Guidelines](https://vercel.com/design/guidelines)
- [OPINION, secondary] Rules attributed to Emil Kowalski, via third-party skill files: UI animations under 300 ms, ease-out as default, custom cubic-bezier curves instead of built-in CSS keywords, never ease-in for UI. Not verified against his own writing — [skills.sh summary](https://skills.sh/mrmps/smry/emilkowal-animations)
- [OPINION/PAPER] AI-video motion tells:
  - Objects that don't make contact.
  - Floaty jumps and weightless arcs; fabric that doesn't sag.
  - Unnaturally regular, repetitive motion.
  - Objects changing mid-shot (a building gains a storey, a car changes colour); figures merging.
  - Facial features drifting frame to frame; odd blink timing.

  The MotionPhys paper finds generated clips look plausible over short spans but break physical consistency over longer trajectories. Untrained viewers detect AI media at about chance — [Magic Hour](https://magichour.ai/blog/spot-ai-generated-videos); [AOL/Yahoo "9 ways"](https://www.aol.com/9-ways-spot-ai-generated-091000786.html); [MotionPhys, arXiv 2608.20770](https://arxiv.org/pdf/2608.20770)
- [PRESS] Continuity failures in real ads: Toys"R"Us protagonist identity drift, Coca-Cola 2025 truck wheel counts, Kantar's "static expressions" in Coca-Cola 2024 — see Section 3 sources.

**(c) Typography and copy tells**
- [GUIDE/wiki] Wikipedia's "Signs of AI writing" (WikiProject AI Cleanup) catalogues:
  - AI vocabulary: delve, tapestry, pivotal, underscore, showcase;
  - promotional puffery: nestled, vibrant, renowned, boasts;
  - inflated significance ("a testament", "indelible mark");
  - trailing "-ing" superficial analysis;
  - vague attributions ("experts argue");
  - copula avoidance ("serves as");
  - negative parallelisms ("not just X, but Y");
  - rule of three; title-case headings; excessive bold; emoji as formatting; em-dash overuse; "elegant variation".

  It stresses these are signals, not proof, and many also mark professional writing — [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing); [Pangram](https://www.pangram.com/signs-of-ai-writing); [FlowingData](https://flowingdata.com/2025/10/20/signs-of-ai-writing-on-wikipedia/)
- [OPINION] Landing-page copy tells: the category headline formula ("The AI-powered [X] for modern [Y]") and interchangeable benefit triplets ("Save time. Work smarter. Scale faster.") — [Superdesign](https://superdesign.dev/blog/fix-generic-ai-landing-page)
- [GUIDE] Typographic craft markers whose absence reads as default output: curly quotes, the true ellipsis character, tabular numbers for comparisons, tidy rag with no widows or orphans, non-breaking spaces between units, preloaded and subset fonts to avoid fallback flashes — [Vercel guidelines](https://vercel.com/design/guidelines)
- [GUIDE] Anthropic typography guidance: extreme weight contrast (100/200 vs 800/900), size jumps of at least 3x, and high-contrast pairings (display + mono, serif + geometric sans) — [Claude article](https://claude.com/resources/articles/improving-frontend-design-through-skills)

**(d) Audio tells**
- [STUDY] Kantar noted that Coca-Cola's music was a top performer as it is every year. Familiar, brand-owned music carried the AI ad — [Research Live](https://www.research-live.com/article/news/effective-creative-principles-remain-the-same-whether-or-not-ads-use-ai-finds-kantar/id/5145503)
- [OPINION] In the Toys"R"Us case, one commentator argued the voiceover was the real weakness, more than the visuals — [The Grain AI](https://thegrainai.substack.com/p/toysrus)
- [STUDY] Synthetic voices are often indistinguishable (29% correct identification in the UK, chance level in the US). The trust penalty comes from labels and knowledge, not the voice itself, and accented or characterful synthetic voices outperformed neutral narration — [Studio Resonate via ContentGrip](https://www.contentgrip.com/studio-resonate-ai-voice-study/); [Azerion via PPC Land](https://ppc.land/azerion-study-finds-ai-ad-voices-fool-37-of-listeners-into-thinking-human/)

**On-screen text duration (measurable reference)**
- [GUIDE] Netflix English (USA) Timed Text Style Guide: up to 20 characters per second for adult programs and 17 for children's; at most 42 characters per line and 2 lines — [Netflix Partner Help](https://partnerhelp.netflixstudios.com/hc/en-us/articles/217350977-English-USA-Timed-Text-Style-Guide). General requirements: minimum 5/6 s per event (20 frames at 24 fps), maximum 7 s, at least a 2-frame gap — [Netflix General Requirements](https://backlothelp.netflix.com/hc/en-us/articles/215758617). Other languages are slower (e.g., Korean 12 cps, Simplified Chinese 9 cps) — [Netflix Korean guide](https://backlothelp.netflix.com/hc/en-us/articles/216001127)

### Inferences: candidate lint rules mapped to aurmotion's constitution
Thresholds below are proposals derived from the cited guidance. They are not validated perception thresholds.

**Validated by sources (keep):**
- Purple/indigo-blue gradient (Anthropic, Superdesign, prg.sh, Impeccable, Creative Boom). Lint: detect a gradient whose stops fall in hue roughly 230–290° (indigo to violet) when the brand palette lacks those hues.
- Glass, neon and glow (Creative Boom glassmorphism; Impeccable "dark glows"; AutoAE "glowing headline"). Lint: `backdrop-filter: blur`, large-radius colored `box-shadow`/`text-shadow` or `filter: drop-shadow` glows, unless the brand spec allows them.
- Bouncy overshoot (Impeccable bounce/elastic). Lint: spring configs with damping ratio well under 1 (visible overshoot), or `back`/`elastic`/`bounce` easings. Allow only on an explicit whitelist (e.g., playful brand, one hero moment).
- Same entrance everywhere (AutoAE; "same animations everywhere"). Lint: in a scene, more than N elements share the identical (property set, easing, duration) tuple; or one entrance type exceeds about 60% of all entrances in the video.
- Everything centered, no hierarchy (Superdesign, prg.sh). Lint: more than 80% of text blocks horizontally centered; or headline-to-body size ratio under about 2–3x (Anthropic recommends jumps of at least 3x).
- Empty copy (Superdesign, Wikipedia signs). Lint: banned-phrase dictionary (unlock, revolutionize, seamless, supercharge, game-changer, "the AI-powered X for modern Y", "Save time. Work smarter."), negative parallelism regex, and an em-dash density cap.
- Emoji or stock-icon soup (Superdesign, claudedirectory Lucide, Impeccable icon-tile rule). Lint: one icon per card or heading across a uniform card row; emoji in on-screen text unless the brand allows it.
- Text on screen too briefly (Netflix). Lint: required hold ≥ max(0.83 s, characters ÷ 20 cps) plus entrance and exit time. Consider 15–17 cps for marketing video, since viewers must also parse motion (inference, not sourced).
- Fallback fonts (AutoAE; Vercel preload; Anthropic system fonts). Lint: fail the render if computed font-family resolves to a system or default font, or a font isn't loaded before the first frame.
- Off-palette colors (Anthropic: cohesive aesthetic via CSS variables; Vercel: tint toward the hue). Lint: every rendered color must be within ΔE of a brand token or derived tint.
- No continuity between scenes (Carbon: continuous elements in large transitions; real-ad continuity failures). Lint: each scene transition shares at least one persistent element (color field, shape, type, object) or uses a match-cut, and object identity attributes (e.g., logo color, product shape) stay constant.

**Extensions suggested by sources (add):**
- Three identical cards in a row; bento grid as the default layout (Superdesign, Creative Boom).
- Cards nested in cards; side-stripe accent borders; gray text on colored backgrounds; pure #000 or neutral gray instead of tinted neutrals (Impeccable).
- Dark background + glowing headline + gradient blob + pill buttons as the default video frame (AutoAE).
- Type-only frames with no product or asset for more than X seconds (AutoAE "type is the only content"; Kantar on weak brand presence). Pair with a minimum product/brand on-screen share.
- `transition: all`, layout-property animation, wrong transform-origin (Vercel).
- Easing–role mismatch: ease-in on entrances; the same curve for enter, exit and standard moves (Carbon, Kowalski summary).
- Duration not scaled to distance; for UI-like micro-motion, durations far above Carbon's 70–240 ms range.
- Motion with no purpose: the animation clarifies no cause/effect or hierarchy (Vercel, Carbon, Creative Boom).
- Static holds with no secondary motion or arc (Kantar on static expressions).
- Widows and orphans, broken headline lines, straight quotes, "..." instead of "…" (Vercel; AutoAE).
- Second-order defaults: Space Grotesk and other "anti-Inter" fonts (Anthropic). Use per-project rotation or brand-derived font choice.
- Stock section or story order (Superdesign; the fixed Remotion recipe arc: avatar, to-do, crossed-out, logo reveal, CTA).

**Not directly supported by sources found (keep as house taste, but flag as unvalidated):**
- "Mechanical equal stagger". Sources only say to specify stagger and vary curves per element type (AutoAE), and that each motion should be individually considered (Carbon). Anthropic actually recommends staggered reveals, so the tell is uniform stagger everywhere, not stagger itself.
- "Spinning 3D objects": no source found.
- "Silent videos / unrelated stock music": no direct perception data. The nearest evidence is Kantar's finding that brand music carries performance.

### Gaps
- Motion-design press (Motionographer, School of Motion, Eye on Design) was not reached before the search budget ran out. No authoritative essay on "AI motion slop" specifically was found.
- Material Design 3 easing and duration tokens could not be extracted (the page didn't render via fetch).
- No data on TTS prosody or monotony effects, or on music-to-cut sync (SFX on beat) and perception.
- Emil Kowalski's rules are only seen via third-party summaries.

---

## 6. Avoidance: how brands, studios and designers avoid slop

### Takeaway
Avoidance strategies converge on:
- Strong references and explicit aesthetic direction (name a world, era or IDE theme; extract references first).
- Negative constraints on known defaults, plus positive constraints from the brand (specific hex values, 2 typefaces, one accent).
- Real assets (screenshots, footage, product) so the frame isn't type-only.
- Generate-many-and-curate rather than re-rolling or "improve this".
- Human authorship of concept and script.
- Deterministic lint (Impeccable-style) plus still-frame review.
- Restraint: motion only with purpose, expressive motion reserved for key moments.

At brand level, some companies now publicly commit to "no AI people" (Aerie, Dove).

### Cited Findings
**Official and semi-official guidance**
- [GUIDE] Anthropic's frontend-design skill (about 400 tokens of guidance):
  - Pick one distinctive font and use it decisively; pair high-contrast fonts; use extreme weights and size jumps.
  - Commit to one cohesive aesthetic via CSS variables; dominant colors with sharp accents beat timid, evenly distributed palettes; draw on IDE themes and cultural aesthetics; vary light and dark.
  - Prefer one orchestrated page-load moment with staggered reveals over scattered effects.
  - Give backgrounds atmosphere and depth (layered gradients, geometric patterns, contextual effects) instead of flat solids.

  [Claude article](https://claude.com/resources/articles/improving-frontend-design-through-skills)
- [GUIDE] Vercel Web Interface Guidelines cover purposeful motion, layered shadows (ambient + direct light), concentric radii, hue-tinted borders, shadows and text on colored backgrounds, optical alignment (±1 px), and typographic details — [Vercel](https://vercel.com/design/guidelines)
- [GUIDE] IBM Carbon: productive by default, expressive reserved for important moments, durations tokenised, easing by role, motion should be unobtrusive — [Carbon](https://carbondesignsystem.com/elements/motion/overview/)

**Community anti-slop skills and checklists**
- [OPINION/tool] Impeccable: an expanded design skill with domain reference files, 62 deterministic detector rules, an LLM critique layer, and an auto-run hook on UI file edits. It notes a clean run is not proof of quality — [GitHub](https://github.com/pbakaus/impeccable); [Bill Mill notes](https://notes.billmill.org/AI/claude/skills/impeccable__design_skill_.html)
- [OPINION] Superdesign's process:
  1. Audit for the six tells.
  2. Rewrite the headline for a specific buyer and outcome.
  3. Use a left-aligned hero with a real product screenshot, no gradient, and one accent taken from the product.
  4. Use 2–4 differently sized feature sections led by numbers or before/after.
  5. Specify 2–3 exact hex values or a named mood, and 2 typefaces.
  6. Reorder sections to fit the argument.
  7. Generate 3 hero variants side by side and pick the best rather than re-rolling.

  [Superdesign](https://superdesign.dev/blog/fix-generic-ai-landing-page)
- [OPINION] prg.sh:
  - Constrain typography, color, motion and background.
  - Reference specific aesthetics (e.g., 1970s ski lodge palette, art deco type).
  - Name the defaults to avoid; request multiple options; use XML theme tags for consistency.
  - Extract references from Dribbble, Mobbin or Awwwards first, describe them, then prompt.

  [prg.sh](https://prg.sh/ramblings/Why-Your-AI-Keeps-Building-the-Same-Purple-Gradient-Website)
- [OPINION, vendor] For code-generated video:
  - Write a motion spec (order, stagger, damping, holds, exits, per-element easing).
  - Load real fonts, e.g. `@remotion/google-fonts`.
  - Supply real assets (screens, recordings, product shots, pre-rendered 3D).
  - Build parallax depth layers with blur on the back layer.
  - Check stills (`npx remotion still`) for overlaps, broken lines and dead stretches before rendering.
  - Use finished craft assets for the hook, logo reveal and product shot.

  [AutoAE](https://autoae.online/blog/claude-remotion-videos-look-flat)
- [OPINION] Counter-aesthetics gaining favour: grain, imperfection, visible handmade touches ("Imperfect by Design") — [925 Studios](https://www.925studios.co/blog/ai-slop-design-tells)

**Brand-level strategies**
- [PRESS] Aerie (Oct 2025) pledged no AI-generated bodies or people in marketing, extending its 2014 no-retouching stance, and requires partners and creators to do the same. Dove had earlier pledged never to use AI to represent real women. The pledge post drew 40k+ likes and 500+ comments. DesignRush's claim of a +23% Q4 sales lift is unverified — [AEO Inc / Adweek](https://www.aeo-inc.com/2025/10/10/adweek-aerie-rejects-ai-in-ads-vowing-to-stay-100-real/); [DesignRush](https://news.designrush.com/no-ai-disclaimers-brands-consumer-trust-2026); [Rolling Stone CA](https://ca.rollingstone.com/culture/brands-are-beginning-to-turn-against-ai)
- [STUDY] Kantar's lesson from 356 AI ads: creative fundamentals still matter. Keep humans at the centre of the creative process, keep the product the hero, and make AI unobtrusive and well integrated — [Research Live](https://www.research-live.com/article/news/effective-creative-principles-remain-the-same-whether-or-not-ads-use-ai-finds-kantar/id/5145503); [Kantar](https://www.kantar.com/inspiration/analytics/the-future-of-generative-ai-in-advertising-efficiency-without-effectiveness)
- [PRESS] Coca-Cola's 2025 adjustment (AI animals instead of AI humans) improved Kantar facial-coding results, showing that choosing subjects which avoid the uncanny valley is a lever — [Research Live](https://www.research-live.com/article/news/effective-creative-principles-remain-the-same-whether-or-not-ads-use-ai-finds-kantar/id/5145503)

**Generation-side technique**
- [PAPER] Verbalized Sampling: ask for multiple candidates with probabilities to escape mode collapse; training-free — [arXiv 2510.01171](https://arxiv.org/abs/2510.01171v3)
- [PAPER] Hintze et al.: anti-convergence mechanisms (temperature modulation, novelty rewards, adversarial perturbation) and continuous human curation; horizontal human–AI interaction sustains diversity — [PMC12827715](https://pmc.ncbi.nlm.nih.gov/articles/PMC12827715/)

### Inferences
- aurmotion's pipeline could formalise a five-layer defence:
  1. A reference and brand intake (assets, palette, fonts, music) before any generation.
  2. Divergent concept generation (verbalized sampling across N directions), then human or critic curation.
  3. An explicit motion spec per scene: roles, easing per role, stagger rules, holds, transitions/continuity element.
  4. Deterministic lint (Section 5 rules) on code and on rendered stills and frames.
  5. An LLM or human critique against a rubric that includes concept/tone fit and brand presence (Kantar, NIQ).
- Restraint is itself a differentiator. Both Carbon ("reserve expressive motion") and creatives' fatigue with "motion for motion's sake" support an "expressive budget" per video, e.g. a maximum of 1–2 hero moments.

### Gaps
- No published "anti-slop" guide from v0 or Vercel specifically for generated design. Only the general Web Interface Guidelines were found.
- No studio-side case studies (named motion studios describing their AI QA process) were found within budget.

---

## 7. Detecting slop automatically and measuring "genericness"

### Takeaway
Automatic detection exists in three forms:
- Deterministic rule engines for UI (Impeccable, 62 rules on DOM and CSS).
- Embedding-distance and clustering methods to measure convergence (Hintze: MiniLM text embeddings, cosine distance, k-means, k=12).
- Text-slop taxonomies with span-level annotation (Shaib et al.).

AI-video forensics (MotionPhys: optical-flow physical consistency) targets provenance, not quality. No validated "genericness score" for motion design was found.

### Cited Findings
- [tool] Impeccable detector: deterministic, CLI, no LLM. Works on files, directories or live URLs via rendered DOM, computed layout and stylesheets. 62 rules; the full list via `npx impeccable detect --list-rules`. A clean run is not proof of quality — [GitHub](https://github.com/pbakaus/impeccable)
- [PAPER] Hintze et al. measured convergence by embedding image descriptions with all-MiniLM-L6-v2 (384-dim). They used cosine distance from the start prompt and between replicates, plus k-means on final embeddings (elbow method, 12 clusters pooled). Step-to-step distance stabilised after about 20 iterations. Novelty search with k-NN dispersion was used to seed diverse starting prompts — [PMC12827715](https://pmc.ncbi.nlm.nih.gov/articles/PMC12827715/)
- [PAPER] Doshi and Hauser measured collective homogenisation as pairwise similarity between AI-assisted outputs versus human-only outputs — [PMC11244532](https://pmc.ncbi.nlm.nih.gov/articles/PMC11244532)
- [PAPER] Zhou and Lee measured average versus peak novelty across more than 4M artworks; average novelty fell while peak rose — [PMC10914360](https://pmc.ncbi.nlm.nih.gov/articles/PMC10914360)
- [PAPER] Shaib et al.: slop measured via interpretable dimensions with span-level annotation. Binary judgments are subjective but correlate with coherence and relevance; fully automated measurement remains open — [arXiv 2509.19163](https://arxiv.org/abs/2509.19163v1)
- [PAPER] MotionPhys (arXiv 2608.20770) detects AI video via physical consistency of optical-flow trajectories over full actions. Short spans look plausible; longer ones break down — [arXiv](https://arxiv.org/pdf/2608.20770)
- [OPINION] Superdesign uses a simple count-based heuristic: four or more of six tells means "average" — [Superdesign](https://superdesign.dev/blog/fix-generic-ai-landing-page)

### Inferences
aurmotion could build a "genericness" metric in four layers:
1. Rule hits, Impeccable-style, on generated TSX/CSS and on rendered frames.
2. Embedding distance of each new video's key frames, using an image embedding such as CLIP or DINO (an inference; the Hintze paper used text embeddings), against (i) a corpus of known-slop references and (ii) the studio's own previous outputs, to catch house-style convergence.
3. Motion-signature statistics per video:
   - entropy of the (easing, duration, property) tuples;
   - variance of inter-element stagger;
   - share of simultaneous entrances per frame;
   - share of type-only frames;
   - brand-asset screen-time share.
4. A text-slop score on on-screen copy and VO scripts using the Wikipedia/Shaib dimensions.

Thresholds would need calibration against human ratings, since no published motion thresholds exist.

### Gaps
- No study found validating CLIP or LAION aesthetic scores as slop detectors, and none on aesthetic-predictor bias toward the glossy look. Not searched: budget exhausted.
- No published metric for motion genericness (easing or timing diversity) was found.
- The Vendi Score and other diversity metrics for generative images were not researched (budget exhausted).
