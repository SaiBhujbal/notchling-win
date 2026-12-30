# X (Twitter) and Hacker News: open-source dictation apps compared with Wispr Flow on transcription quality

**Method and limits.** I could not open any page directly. `news.ycombinator.com` and `hn.algolia.com` were blocked by this session's network settings: WebFetch could not resolve them, and the proxy refused curl with a 403. I did not try x.com pages, and I used no mirrors or alternate front-ends. **Everything below comes from WebSearch result titles and snippets. Label: "from search snippet, not verified on page."** For X posts, the result title usually holds the post text, so those quotes are fairly reliable. The HN material is weaker. Where a quote came only from the search tool's summary, it usually had no username, and I say so. X post dates come from decoding the X status ID (a snowflake timestamp). HN dates could not be checked, so I give only the item ID.

To allow HN and X to be read on the page, someone needs to add `news.ycombinator.com`, `hn.algolia.com` and `x.com` to the session's network settings.

## Which open-source tools do X and HN users compare to Wispr Flow?

### Takeaway
Handy (cjpais) is the open-source name that comes up most often, and it is the main one that runs on Windows. Others come up too: OpenWhispr, Whispering (Epicenter), Voquill, Hex, FluidVoice, BetterWispr, FreeFlow, Ghost Pepper and VoiceInk. Many of them are macOS-only. In an informal tally of X replies, MacWhisper (closed source) was mentioned more often than Handy.

### Cited Findings
- On X, Grok summarized 66 replies to a "Wispr Flow alternatives" question (2026-02-13): "1. MacWhisper (10 mentions) - Local Whisper-based app. 2. Handy (8 mentions) - Free, open-source with Parakeet. 3. Superwhisper (7 mention…" (title truncated). This is a machine tally of replies, not a review. — [Grok on X](https://x.com/grok/status/2022170404324847832) (from search snippet, not verified on page)
- HN threads that position open-source tools against Wispr Flow (titles from search results; item IDs shown, dates not verified):
  - "Handy: The free and open source app for speech to text" — [HN 46593132](https://news.ycombinator.com/item?id=46593132)
  - "Show HN: Handy" — [HN 44302416](https://news.ycombinator.com/item?id=44302416)
  - "Handy" — [HN 46628397](https://news.ycombinator.com/item?id=46628397)
  - "Show HN: Whispering" — [HN 44942731](https://news.ycombinator.com/item?id=44942731)
  - "Show HN: An open source WisprFlow alternative for Linux, Windows and Mac" — [HN 45997303](https://news.ycombinator.com/item?id=45997303)
  - "Show HN: Voquill, an open source and cross-platform alternative to wisprflow" — [HN 47236677](https://news.ycombinator.com/item?id=47236677)
  - "Show HN: Free alternative to Wispr Flow, Superwhisper, and Monologue" — [HN 47040375](https://news.ycombinator.com/item?id=47040375)
  - "Show HN: FreeFlow" — [HN 47411467](https://news.ycombinator.com/item?id=47411467)
  - "Show HN: BetterWispr" — [HN 50042333](https://news.ycombinator.com/item?id=50042333)
  - "Show HN: OpenWhisper" — [HN 47006248](https://news.ycombinator.com/item?id=47006248)
  - "Show HN: Ghost Pepper" — [HN 47666024](https://news.ycombinator.com/item?id=47666024)
  - "Anyone using a Wispr Flow alternative that is non-cloud?" — [HN 49809670](https://news.ycombinator.com/item?id=49809670)
  - "Hex (open-source Wispr Flow alternative) measured on Linux: 2.76% WER, offline" — [HN 50536698](https://news.ycombinator.com/item?id=50536698)
- Search-summary description of Handy from the HN threads: it runs on Windows, macOS and Linux, uses whisper.cpp and Parakeet, and works offline. One commenter says it is "very focused on dictation, but it doesn't go too far outside of that." No username was given. — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page)
- Search-summary description of Voquill: AGPLv3, Tauri and Rust, runs on Windows, macOS and Linux, and can run Whisper locally or use your own provider. — [HN 47236677](https://news.ycombinator.com/item?id=47236677) (from search snippet, not verified on page)
- **Interested party** (Whispering's own developers): the Whispering Show HN describes it as "open-source, local-first, and most importantly, transparent with your data." — [HN 44942731](https://news.ycombinator.com/item?id=44942731) (from search snippet, not verified on page)
- **Interested party** (OpenWhispr's creator): a creator post says it supports "Whisper.cpp (CPU + GPU) for super fast local transcription," with optional local or cloud LLMs for cleanup. — [HN 45997303](https://news.ycombinator.com/item?id=45997303) (from search snippet, not verified on page; the snippet does not confirm that this thread is OpenWhispr's)
- @AlternativeTo (2026-03-31), a listing site, not a user review: "Open-source voice to text app alternative to Wispr Flow and Superwhisper, with local Whisper and Parakeet models, offline dictation, meeting transcription, BYOK, and no telemetry." — [AlternativeTo on X](https://x.com/AlternativeTo/status/2039040105583906971) (from search snippet, not verified on page)
- @ossalternative / OpenAlternative (2026-02-04), a listing account: "1,000 GitHub stars and counting! OpenWispr keeps growing!" — [OpenAlternative on X](https://x.com/ossalternative/status/2019139189388800457) (from search snippet, not verified on page)
- @JoshiPax (2025-03-01): "VoiceInk is now Open Source." — [X](https://x.com/JoshiPax/status/1895711836374515792) (from search snippet, not verified on page). Per HN search summaries, VoiceInk is Mac-only and paid ("starting at $25 for one device"). — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page)
- @swiat_ai (2026-11-05, Polish): "Handy… darmowa alternatywa np. dla Wispr Flow… ma już ponad 37k gwiazdek" ("a free alternative to e.g. Wispr Flow… already over 37k stars"). — [Świat AI on X](https://x.com/swiat_ai/status/2118257509894942994) (from search snippet, not verified on page)

### Inferences
- For a Windows 11 user, the open-source options that come up and run on Windows are Handy, OpenWhispr, Whispering, Voquill and, by one claim, Hex. FluidVoice, BetterWispr, FreeFlow, VoiceInk and Ghost Pepper are reported as macOS-only.
- Many "alternative" posts come from listing accounts or app builders, not from people who have used both apps.

### Gaps
- I could not read comment counts, points or full threads for any HN post.
- Hex's platform support conflicts between sources. One search summary called it Mac/Windows/Linux, while an HN snippet said its "cross-platform support is still in progress." The "measured on Linux" HN title suggests a port or fork. Not resolved.

## Do users who used both say the open-source tool matches or falls short of Wispr on accuracy, cleanup and latency?

### Takeaway
Users who report trying both mostly say three things. Raw word accuracy from local Parakeet or Whisper models is often "good enough," especially for prompting AI coding tools. Wispr Flow is better at cleanup and formatting: removing filler words, punctuation, lists, and fixing grammar. Several heavy users still say Wispr is clearly better. The main pull toward open source is cost and privacy, plus complaints that Wispr's quality or reliability has slipped. Accuracy parity is not the main reason people switch. The only structured benchmark I found (Voice Arena) puts Wispr Flow first among the apps it tested. That benchmark carries a "paid partnership" flag and did not visibly include Handy.

### Cited Findings
**Hands-on users who say open source is as good or good enough**
- @sdhilip, Dhilip Subramanian (2026-06-22), hands-on: "I've dictated almost everything for 6 months with Wispr Flow. 44,414 words, 161 wpm, top 0.1% of users. Last week I tried FluidVoice. Open source, runs local on my Mac, corrects as I speak with no API key, and handles slang better than I expected. Cancelled my paid plan." Note: FluidVoice is macOS-only. — [X](https://x.com/sdhilip/status/2069140867466797200) (from search snippet, not verified on page)
- @ziwenxu_, Ziwen (2026-11-10), switch decision driven by price, no quality claim: "i'm canceling wispr flow and switching to hex. it's open source. it's free. why am i paying monthly to talk to my computer" — [X](https://x.com/ziwenxu_/status/2120208121675325720) (from search snippet, not verified on page)
- HN search summaries on Parakeet in Handy (no usernames given): several users say Parakeet V3 is "accurate enough" for AI prompts, and one says the accuracy drop versus Whisper is "immaterial when talking to CLI coding agents." — [HN 46628397](https://news.ycombinator.com/item?id=46628397) and related threads (from search snippet, not verified on page; I could not pin each quote to a specific thread)
- HN search summary: "ParakeetV3 has accuracy in the same ballpark as Whisper‑large‑v3 and is much faster." — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page)
- An unnamed post surfaced by the search tool: "the open source models are as good if not better than wispr." I could not identify the author or URL, so treat it as unverified.

**Hands-on users who say open source falls short**
- HN, a user who switched from Wispr Flow to Handy, per search summary: its main gap is that it "can't clean up your grammar mistakes, it just records your words exactly as is." — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page; no username)
- HN, a former Wispr user, per search summary: "the performance difference is insane," and they doubted they could go back to a local solution. — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page; the direction of the comparison is unclear from the snippet)
- HN (Handy and Parakeet threads), per search summary: one user went back to Whisper from Parakeet because "with dictation if you can't trust the tool, you won't bother to dictate." Another said Parakeet "makes a lot more mistakes with pauses and stutters." Another said Parakeet "did not perform well for me (English with heavy accent)." A Wispr Flow user said an older free Parakeet-based Mac app was "not accurate for my accent," while Wispr Flow was. — [HN 46628397](https://news.ycombinator.com/item?id=46628397) / [HN 47040375](https://news.ycombinator.com/item?id=47040375) (from search snippet, not verified on page; exact thread per quote not confirmed)
- HN, practical tip for English, per search summary: "if you are using Parakeet for English only then you should be using V2. V3 is for several languages and is worse at English only." Another commenter: Parakeet v2 and Parakeet unified "perform significantly better than v3 for English." — HN Parakeet threads, e.g. [HN 50009751](https://news.ycombinator.com/item?id=50009751) (from search snippet, not verified on page)
- HN, on accuracy for local tools versus Wispr on long, structured dictation, per search summary: "the accuracy is much lower though." The opposite view also appears: local Whisper is "better than any other model that I've seen, even things like Parakeet." — HN Whispering and Wispr threads, e.g. [HN 44942731](https://news.ycombinator.com/item?id=44942731) (from search snippet, not verified on page)
- HN, on Wispr's cleanup advantage, per search summary: "Flow gets all of the bulleted lists formatted correctly." Also: "Wispr Flow does post-processing, so its output might be more useful, as it removes fluff from your speech." — [HN 44942731](https://news.ycombinator.com/item?id=44942731) / [HN 41696153](https://news.ycombinator.com/item?id=41696153) (from search snippet, not verified on page)
- HN, Whispering, per search summary: it was praised for transcription quality with whisper.cpp models. It is "Windows compatible" and "has gotten a lot better on Windows" after being "extremely rough around the edges" at first. Users also said its UX is weaker than VoiceInk's and that it does not filter filler words or handle mid-sentence corrections well. — [HN 44942731](https://news.ycombinator.com/item?id=44942731) (from search snippet, not verified on page)
- HN, on OpenWhispr, from the BetterWispr thread. **Interested party, a competing developer:** "openwhispr dx is really bad, i made this product because i was tired that no one is working on accuracy and dx in general." They also reportedly said OpenWhispr did not handle their accent well and missed words. — [HN 50042333](https://news.ycombinator.com/item?id=50042333) (from search snippet, not verified on page)
- HN, a local tool versus vanilla Parakeet, per search summary: it "works a bit better on tech jargon than vanilla parakeet" but "has a few other quirks." — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page; tool not identified)
- HN, per search summary: one user found Handy "too buggy." **Creator** (cjpais) acknowledged the code has bugs and rough edges. — [HN 46593132](https://news.ycombinator.com/item?id=46593132) / [HN 44302416](https://news.ycombinator.com/item?id=44302416) (from search snippet, not verified on page)

**Latency**
- @VicVijayakumar, Vic (2026-01-12), hands-on, but the comparison is OpenWhispr versus macOS native dictation, not Wispr: "earlier today I downloaded openwhispr… then I hit F5 to enable the native dictation app on my mac and realized it performs incredibly well with almost 0 latency holy crap when did this happen" — [X](https://x.com/VicVijayakumar/status/2010756966675632371) (from search snippet, not verified on page)
- HN, a Wispr complaint, per search result title: "My main gripe with Wispr Flow is that it's slow and does the ent..." (truncated) — [HN 46824506](https://news.ycombinator.com/item?id=46824506) (from search snippet, not verified on page)
- @lionel_mora, Lionel Mora (2026-12-03), a self-built tool, so a **builder**: "I built my own Wispr Flow. It's local, it's faster, and it's free… the text is pasted in about half a second." — [X](https://x.com/lionel_mora/status/2128449765742416042) (from search snippet, not verified on page)

**Wispr quality slipping, which pushes people to switch**
- @code_kartik, Kartik (2026-10-07): "wisprflow has become un usable. seems like they have fucked up there tts model. i am cancelling the subscription. any good free alternative?" The next day (2026-10-08) he launched his own app, BetterWispr, so treat him as an **interested party** after that date. — [X](https://x.com/code_kartik/status/2107883563039494191), [X](https://x.com/code_kartik/status/2108219601469550720) (from search snippet, not verified on page)
- @arindam___paul, Arindam Paul (2026-04-22): "I tried the free version, liked it and then bought the pro version Ever since then, not been able to use it. Support is all AI…" — [X](https://x.com/arindam___paul/status/2046914344429199571) (from search snippet, not verified on page)
- HN, per search summary: after switching to a competitor and back, a user found Flow's features "severely degraded," which they attributed to cost cutting on inference. — HN Wispr threads (from search snippet, not verified on page; thread not pinned)

**Structured benchmark (not open source, but it sets the bar)**
- @humanoidsdaily (2026-11-11): "Voice Arena tested 10 dictation apps by playing them 761 recordings from 87 speakers on a Mac. Five AI judges then checked each transcript and asked whether it could be sent as is, with no edits. Wispr Flow came out on top, with 79% of its transcripts needing no edits. Apple…" The search tool reported a **"paid partnership" label** on a Wispr-related benchmark post. — [X](https://x.com/humanoidsdaily/status/2120538659984183355); also [AGTP on X](https://x.com/AGTPinsights/status/2120565553119039701) (from search snippet, not verified on page)
- Search summary of benchmark coverage: Wispr 79.4% zero-edit, Gemini 75.8%, Willow Voice 75.7%, Apple Dictation last at 34.6%. A December 2026 re-run reportedly gave Wispr 83.49%, Superwhisper 81.24% and Aqua Voice 80.71%. A Wispr page reportedly lists Superwhisper at 59.97% (18th of 22), which conflicts. Neither Handy nor any other open-source app appeared in the snippets. — [artrealmai.com](https://artrealmai.com/article/voice-arena-dictation-bench-wispr-flow-tops-10-apps), [wisprflow.ai](https://wisprflow.ai/comparison/superwhisper-alternative) (from search snippet, not verified on page)
- @jakemor, Jake Mor (2026-11-18), **builder of a competing app**: "need help verifying, but I think i beat wisprflow by at least 25%… These are with recordings that seem harder than your bench." Unverified. — [X](https://x.com/jakemor/status/2123099107334258945) (from search snippet, not verified on page)

### Inferences
- The consistent pattern: raw transcription is close, cleanup is not. Handy, run plain, outputs verbatim text, while Wispr's main edge is LLM post-processing (filler removal, grammar, lists). Open-source tools that add an LLM cleanup step (OpenWhispr, Voquill, FluidVoice "corrects as I speak", BetterWispr "removes filler words + stutters") are trying to close that gap. I found no independent test showing they have closed it.
- For English, the HN tips suggest Parakeet V2 (English-only) or Whisper large-v3-turbo beats Parakeet V3 on accuracy. Accented speakers report more trouble with local models.
- Many switching posts are driven by price or by frustration with Wispr's reliability, not by a claim that open-source accuracy is equal.

### Gaps
- I found no independent head-to-head benchmark of Handy, OpenWhispr, Whispering or VoiceInk against Wispr Flow. Voice Arena results in the snippets did not include open-source apps.
- I found no Windows-specific hands-on comparison posts on X.
- Most HN quotes came through the search tool's summaries without usernames or dates, so they cannot be attributed precisely.

## Posts from app creators or Wispr staff (interested parties)

### Takeaway
A large share of the X conversation comes from interested parties: Wispr's own accounts and founders, paid partners, open-source app builders promoting their tools, and aggregator or "AI news" accounts. Very little comes from neutral reviewers.

### Cited Findings
- **Wispr (company)**, @WisprFlow (2025-03 launch thread): "the best voice dictation experience for professionals. Flow makes you 3x faster… Now on Mac and Windows." — [X](https://x.com/WisprFlow/status/1899831678257820036) (from search snippet, not verified on page)
- **Wispr (company)**, @WisprAI (2024-11-20), quoting MacLife: "Delivers exceptional accuracy very quickly." — [X](https://x.com/WisprAI/status/1859315996269609037) (from search snippet, not verified on page)
- **Wispr (company)**, a funding post: "raised another $25M round after 10x'ing our revenue in just 5 months." — [X](https://x.com/WisprFlow/status/1991541527152345115) (from search snippet, not verified on page)
- **Wispr founders**: Tanay Kothari [X](https://x.com/tankots/status/2085453214195831163) and Sahaj Garg [X](https://x.com/SahajGarg6/status/1840759592353226960). Promotional posts only, with no comparison to open source (from search snippet, not verified on page).
- **Wispr investor**, Eurie Kim's X article "Investing in Wispr: Nothing Speaks Louder Than A Product's Cult Love," cites an 85%+ zero-edit rate. — [X article](https://x.com/eurie_kim/article/2089392778715468027) (from search snippet, not verified on page)
- **Unsourced pro-Wispr stat**, @rohanpaul_ai (2026-02-24): "Wispr… beats them with 97.2% transcription accuracy, according to one independent benchmark." The benchmark is not named. — [X](https://x.com/rohanpaul_ai/status/2026414859173437875) (from search snippet, not verified on page)
- **Pro-Wispr user**, @deedydas, Deedy (2026-02-23): "products like Wispr boast a ~85% 'zero edit rate' and is my daily driver." This repeats a vendor stat. — [X](https://x.com/deedydas/status/2025988203065614743) (from search snippet, not verified on page)
- **Open-source builders promoting their own apps**: @code_kartik (BetterWispr, 2026-10-08), "100% free + open source • works offline on Mac • no subscription or word limits • removes filler words + stutters" — [X](https://x.com/code_kartik/status/2108219601469550720). The BetterWispr dev on HN criticized OpenWhispr — [HN 50042333](https://news.ycombinator.com/item?id=50042333). Whispering and OpenWhispr creators wrote their own Show HN posts (see above). (From search snippet, not verified on page.)
- **CJ Pais (Handy creator)**: I found no X post by cjpais comparing Handy to Wispr Flow. HN search summaries say the creator acknowledged bugs and rough edges. — [HN 44302416](https://news.ycombinator.com/item?id=44302416) / [HN 46593132](https://news.ycombinator.com/item?id=46593132) (from search snippet, not verified on page)
- **Aggregator or "AI influencer" accounts** (promotional, not hands-on): @ihteshamali on FluidVoice (2026-07-01), "Multiple users say the transcription quality matches the paid apps" (a secondhand claim) — [X](https://x.com/ihteshamali/status/2072274899234902367). @ihteshamali on Handy (2026-08-25), "A guy named CJ built a free tool that turns your voice into a keyboard" — [X](https://x.com/ihteshamali/status/2092258281461027149). @the_osps (2026-11-15) — [X](https://x.com/the_osps/status/2121952374063591749). @ronixtec on OpenWhispr (2026-09-26, Spanish) — [X](https://x.com/ronixtec/status/2103834500585107844). (From search snippet, not verified on page.)
- **Commentary**, @AmeliaBarty (2026-06-26): "tough trying to build a VC-funded monopoly when your core product is an open-source commodity." This is opinion, not hands-on. — [X](https://x.com/AmeliaBarty/status/2070601198592561474) (from search snippet, not verified on page)
- **Competitor blogs found in search** (not X/HN, flagged for the report writer): getvoibe.com's "Handy vs Wispr Flow" is written by Voibe, a paid competitor. — [getvoibe.com](https://www.getvoibe.com/resources/handy-vs-wispr-flow.md) (from search snippet, not verified on page)

### Inferences
- Pro-Wispr accuracy numbers (97.2%, 85% zero-edit, 79–83% Voice Arena) all trace back to Wispr, its investors or a flagged paid partnership. Pro-open-source "matches paid apps" claims mostly come from builders or aggregator accounts. Neither side has strong neutral evidence on X.

### Gaps
- I could not confirm whether any of these accounts disclosed sponsorship. Only the Voice Arena-related post was flagged as a paid partnership in the snippet.

## What do HN threads say about accuracy versus Wispr?

### Takeaway
HN commenters generally agree on four points:
1. Local Parakeet and Whisper models (as used in Handy, Whispering and OpenWhispr) are fast and accurate enough for many English speakers, especially for dictating to AI tools.
2. Wispr Flow is better at post-processing and formatting.
3. Accents, stutters and pauses expose local models.
4. Some long-time Wispr users have seen Wispr's quality drop.

I could not read the full threads, so I could not count sentiment.

### Cited Findings
- "Handy: The free and open source app for speech to text" and "Show HN: Handy": described as offline, whisper.cpp and Parakeet based, pasting into the focused field. Criticisms: verbatim output with no grammar cleanup, and "too buggy" per one user. The creator acknowledges rough edges. — [HN 46593132](https://news.ycombinator.com/item?id=46593132), [HN 44302416](https://news.ycombinator.com/item?id=44302416) (from search snippet, not verified on page)
- "Anyone using a Wispr Flow alternative that is non-cloud?": Handy was most recommended. VoiceInk, FluidVoice, Glimpse and MacWhisper were also named. Comments ranged from "can't clean up your grammar mistakes" to "the performance difference is insane." On mobile, "I don't think there's any free apps for mobile that are fully local." — [HN 49809670](https://news.ycombinator.com/item?id=49809670) (from search snippet, not verified on page)
- "Show HN: Whispering": good whisper.cpp quality, and it improved on Windows. Weaker UX than VoiceInk, and no filler-word filtering. Wispr does post-processing that "removes fluff." — [HN 44942731](https://news.ycombinator.com/item?id=44942731) (from search snippet, not verified on page)
- "Show HN: Wispr Flow" (Wispr's own launch, **interested party**): it claims "50-70% of the messages being zero-edit," a vendor figure. — [HN 41696153](https://news.ycombinator.com/item?id=41696153) (from search snippet, not verified on page)
- "How does it compare to https://wisprflow.ai ?" A commenter on another Show HN post asked for a Wispr comparison. The answer is not visible. — [HN 43637698](https://news.ycombinator.com/item?id=43637698) (from search snippet, not verified on page)
- "Hex (open-source Wispr Flow alternative) measured on Linux: 2.76% WER, offline": a self-reported WER figure in the title. The methodology could not be checked, and the poster may be the developer. — [HN 50536698](https://news.ycombinator.com/item?id=50536698) (from search snippet, not verified on page)
- "Show HN: Voquill… open source and cross-platform alternative to wisprflow" and "Show HN: An open source WisprFlow alternative for Linux, Windows and Mac": creator launches, **interested parties**. — [HN 47236677](https://news.ycombinator.com/item?id=47236677), [HN 45997303](https://news.ycombinator.com/item?id=45997303) (from search snippet, not verified on page)

### Inferences
- **Overall sentiment, X plus HN:** most users and commenters do **not** say an open-source tool fully matches Wispr Flow out of the box. The common view is that open-source tools match it on raw English transcription for clear speakers, are often faster (local, about 0.5 s) and are free, but fall short on automatic cleanup and formatting unless the user adds an LLM post-processing step. A minority of hands-on switchers (e.g. @sdhilip with FluidVoice on Mac) say the open-source tool was good enough to cancel Wispr. A few heavy users say Wispr is clearly superior. Wispr's own reliability complaints in 2026 drive part of the switching.
- **For a Windows 11 English user:** Handy, with Parakeet V2 or Whisper large-v3-turbo, is the most-discussed free option. Expect verbatim output without Wispr-style cleanup. Whispering, OpenWhispr and Voquill offer optional LLM cleanup on Windows, but HN feedback on their accuracy and UX is mixed.

### Gaps
- I could not see full HN comment trees, scores or usernames because news.ycombinator.com and hn.algolia.com were blocked. Every HN quote needs on-page checking before it is quoted in a final report.
- I found no HN thread with a structured Wispr-vs-open-source accuracy test.
