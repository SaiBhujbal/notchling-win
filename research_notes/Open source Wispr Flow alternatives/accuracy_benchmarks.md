# Accuracy benchmarks: Wispr Flow vs free local speech models and open-source dictation apps (English)

> **Method note for the report writer (read first).** In this session every direct page fetch failed because the network allowlist blocks the hosts: huggingface.co, arxiv.org, wisprflow.ai, superwhisper.com, thedeepview.com, ithinkdiff.com and benchmarkalmanac.com all returned "host not allowed". So none of the numbers below were read straight off the primary page. Every number comes from WebSearch result extracts, which quote or summarise the linked page. Treat each figure as "reported by that page, per search extract, not verified by direct fetch". Numbers that differ across snapshots are listed side by side, not reconciled. Some extracts carried odd dates (for example a Gladia page titled "…in 2027" and a Wispr page "compared for 2027"), so dates are uncertain.
>
> **Conflict-of-interest key:** **[VENDOR-SELF]** = the company is talking about its own product. **[COMPETITOR]** = the publisher sells a competing dictation app or ASR API. **[INDEP?]** = no commercial stake found, but not confirmed. **[PAID?]** = a sponsorship was reported.

## 1. What has Wispr Flow published about its accuracy, ASR models and LLM cleanup? Is there any independent measurement of Wispr's WER?

### Takeaway
Wispr now uses its own ASR model family, Canto (Canto-1 in September 2026, then Canto-2), followed by a fine-tuned Llama cleanup step served on Baseten. It claims 2.73% WER on its own 10-hour English dictation set and 2.1% on FLEURS, but these are vendor claims [VENDOR-SELF]. Third-party measurements of Wispr's raw ASR output are much higher, at about 6–9% WER. Those come from a competitor (Superwhisper, 8.7%) and from a review site (tl;dv, 6–9%). A third blog reports 3.9% in May 2026 and a regression after June 2026.

### Cited Findings
**Wispr's own claims [VENDOR-SELF]**
- Canto-2: 2.73% WER on about 10 hours of English dictation from Wispr Flow users, against 3.16% for the previous model. Wispr also reports 2.1% on FLEURS, 1.0% on LibriSpeech and 6.8% on Common Voice. The average over 14 languages fell from 9.9% (Canto-1) to 6.3% (Canto-2). — [Wispr: Speech recognition accuracy](https://wisprflow.ai/dictation-blogs/speech-recognition-accuracy); [Wispr Canto-2 page](https://wisprflow.ai/canto-2); [iThinkDiff summary](https://www.ithinkdiff.com/wispr-flow-canto-2-speech-to-text-model/)
- Wispr's Canto-2 comparison table, on its own dictation set: Canto-2 2.73%, Google Gemini 3.1 Pro 3.39%, OpenAI GPT Transcribe 3.73%, Deepgram Nova-3 6.94%. On FLEURS: Canto-2 2.1%, OpenAI GPT Transcribe 2.6%, Deepgram Nova-3 8.1%. Canto-2 is also said to recover 69% of difficult terms, against 41% for Canto-1. — [Wispr Canto-2](https://wisprflow.ai/canto-2)
- An earlier write-up on Canto-1 said Wispr's public benchmarks only tied for lowest on LibriSpeech and did not lead FLEURS or Common Voice. This predates the Canto-2 FLEURS claim. — [mindpattern.ai](https://mindpattern.ai/s/2026-09-19-wispr-s-canto-is-an-asr-model-trained-on-messy-real-dictation-rather-than-clean-corpo); [Wispr Canto post (17.09.2026)](https://wisprflow.ai/canto); [Canto-1 results (09.11.2026)](https://wisprflow.ai/canto-1-results)
- Canto training, per Wispr: it starts from a model pretrained on millions of hours of speech and text, then gets supervised fine-tuning and reinforcement learning. Wispr says the system supports contextual ASR, personalization, diarization and difficult audio. — [Wispr Canto](https://wisprflow.ai/canto)
- Wispr's CTO post "Technical Challenges Behind Flow" (September 2025) sets latency targets of under 200 ms for ASR and under 200 ms for LLM inference, plus a 200 ms network budget. It says most personalization data must stay on the device, and it describes ASR conditioned on speaker qualities, surrounding context and individual history. — [Wispr: technical challenges](https://wisprflow.ai/post/technical-challenges)
- Baseten case study [VENDOR-SELF, from Baseten and Wispr]: Flow uses fine-tuned Llama models for cleanup, built with Baseten's TensorRT-LLM engine builder and Chains on dedicated AWS deployments. The full pipeline, from ASR to Llama cleanup, is said to finish in under 700 ms at p99 end-to-end, and the Llama model must generate 100+ tokens in under 250 ms. — [Baseten customer story](https://www.baseten.co/resources/customers/wispr-flow/)
- A secondary source calls the earlier ASR "Whisper-derived" with a fine-tuned Llama 3.1 polish step. This could not be confirmed against Baseten's own page. — [usedby.ai](https://www.usedby.ai/case-studies/wispr-flow-baseten)
- Wispr's Android accuracy claims of 96–97% in quiet rooms and 88% in noise are vendor self-reports. — [computingforgeeks](https://computingforgeeks.com/wispr-flow-linux/) (via search extract)

**Third-party measurements**
- Superwhisper benchmark [COMPETITOR]: raw Wispr Flow output, with cleanup off so it can be scored word for word, averages 8.7% WER over 8 datasets. Per-dataset results run from about 3.5% (LibriSpeech other) to 11.0% (Common Voice spontaneous). Wispr has no API, so Superwhisper drove the app itself. Superwhisper's own S1 Voice scored 6.6%. — [Superwhisper: Wispr Flow (raw)](https://superwhisper.com/benchmarks/wispr-flow-raw); [Superwhisper benchmarks](https://superwhisper.com/benchmarks)
- tl;dv review: Wispr's WER stayed between 6% and 9% in its December runs, including runs with background music. tl;dv sells a meeting-notes product, not a dictation app, so it is not a direct competitor, but it is still a commercial review. — [tl;dv](https://tldv.io/blog/wisprflow/)
- voice-list.com [INDEP?, owner unknown]: Wispr Flow scored 3.9% WER in May 2026 tests. The same site says Wispr's accuracy dropped after a June 2026 change. — [voice-list: Superwhisper vs Wispr](https://voice-list.com/blog/superwhisper-vs-wispr-flow-which-is-more-accurate/); [voice-list: June 2026 regression](https://voice-list.com/blog/wispr-flow-accuracy-regression-june-2026/)
- A revnu.partners blog cites about 97% accuracy (about 3% WER) on clean English, with no clear method and no confirmed model. This is the weakest source. — [revnu.partners](https://revnu.partners/blog/wispr-flow)

### Inferences
- The gap between Wispr's claim (about 2.7%) and third-party results (about 6–9%) most likely comes from test content. Wispr's set is its own users' dictation, while Superwhisper's mix includes spontaneous Common Voice and similar data. It may also partly reflect app-level effects (audio capture, segmentation) when the app is driven end to end. These figures are not like-for-like.
- Wispr's LibriSpeech figure of 1.0% is close to what top open models get on LibriSpeech test-clean (Parakeet v2 is 1.69%, see section 2). On clean read speech, the ASR gap between Wispr and local models is small in absolute terms.

### Gaps
- No neutral, academic or reproducible third-party WER for Wispr Flow was found. Wispr publishes no API and no eval set.
- Whether Canto-2 runs partly on-device, and which Llama size and version is used today, could not be confirmed.
- The Superwhisper per-dataset table could not be fetched.

## 2. Current English WER on the Open ASR Leaderboard for local models, and what suits CPU-only vs GPU Windows PCs

### Takeaway
On the Hugging Face Open ASR Leaderboard (English, average of about 8 datasets), the top open models in late 2026 sit around 5–6% average WER. Cohere Transcribe (5.42% at its March 2026 launch; v2 reported at 4.97%), Qwen3-ASR-1.7B (about 5.4–6.2% depending on snapshot), Canary-Qwen-2.5B (about 5.63%) and Granite Speech (about 5.3–6.1%) lead. Parakeet TDT 0.6B v2 (6.05%) and v3 (about 6.2–7%) are slightly less accurate but much faster. Whisper large-v3 is about 7.44%. For CPU-only Windows PCs, Parakeet 0.6B (int8 ONNX, as used by Handy-style apps) is the practical pick. A GPU machine can run the larger LLM-based ASR models, which are more accurate.

### Cited Findings
- Parakeet TDT 0.6B v2, model card (greedy decoding, no LM): average 6.05%. The row reads 6.05 | 11.16 | 11.15 | 9.74 | 1.69 | 3.19 | 2.17 | 3.38 | 5.95. The column order is my inference from the standard leaderboard layout: avg, AMI, Earnings22, GigaSpeech, LS-clean, LS-other, SPGISpeech, TED-LIUM, VoxPopuli. It ranked #1 at launch in May 2025 with RTFx 3386. — [NVIDIA model card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2); [Rohan Paul on X](https://x.com/rohanpaul_ai/status/1930387294156140843)
- Parakeet v2's rank later fell to 10th in the Open ASR Leaderboard paper, and to 27th of 74 systems on a third-party page dated 31 July 2026. — [Open ASR Leaderboard paper](https://arxiv.org/pdf/2510.06961); [codesota](https://www.codesota.com/model/parakeet-tdt-0.6b-v2)
- Whisper large-v3: 7.44% average, cited by a secondary blog from the leaderboard paper and not verified. The same blog says large-v3-turbo is not in the paper's table. — [Arun Baby](https://www.arunbaby.com/speech-tech/0073-whisper-vs-parakeet-asr-decision/)
- Parakeet TDT 0.6B v3 (multilingual, 25 languages): about 6.2–7% depending on snapshot. One live table shows RTFx of about 6,132, against about 900 for Cohere. — [Amical (COMPETITOR: dictation app)](https://amical.ai/blog/cohere-transcribe-vs-parakeet); [Canary-1B-v2 & Parakeet v3 paper](https://arxiv.org/pdf/2509.14128)
- Cohere Transcribe: 5.42% average at its March 2026 launch, which put it at #1 ([Papers with Code mirror](https://paperswithcode.co/benchmark/open-asr-leaderboard?eval=4657)). Later reports put it at 5.77% and rank 12 in late October ([Amical](https://amical.ai/blog/cohere-transcribe-vs-parakeet)), and at "about 20th" by late September ([Voconly, COMPETITOR](https://www.voconly.com/en/blog/local-ai-asr/local-asr-model-comparison-2026/)). Cohere Transcribe 2 is reported at 4.97% on a lab model card ([Benchmark Almanac](https://www.benchmarkalmanac.com/benchmarks/open-asr-leaderboard/)). These sources conflict.
- Qwen3-ASR-1.7B: 5.40% (October snapshot, [Pinggy](https://pinggy.io/blog/best_open_source_self_hosted_speech_to_text_models/)), 6.15% (December, [Remskill](https://whisper.remskill.com/blog/best-open-source-speech-to-text-models)), and an earlier 5.76% ([Papers with Code mirror](https://paperswithcode.co/benchmark/open-asr-leaderboard?eval=4657)). These conflict.
- Canary-Qwen-2.5B: about 5.63% in most sources, with other snapshots at 5.94% and 6.92%. — [Typilot (COMPETITOR)](https://typilot.com/blog/best-local-speech-to-text-model-2026); [Pinggy](https://pinggy.io/blog/best_open_source_self_hosted_speech_to_text_models/); [Northflank](https://northflank.com/blog/best-open-source-speech-to-text-stt-model-in-2026-benchmarks)
- Granite Speech 3.3 8B: 5.85% with RTFx 31.33 at launch, when it topped the board ([IBM Research](https://research.ibm.com/blog/granite-speech-recognition-hugging-face-chart)). The leaderboard paper lists 6.07% with RTFx 145 ([Interspeech 2026 paper](https://www.isca-archive.org/interspeech_2026/srivastav26_interspeech.pdf)). Other mirrors show 5.74% and 6.12% (RTFx 262.79). One mirror lists Granite-speech-4.1-2b as leader at 5.33%. — [Papers with Code mirror](https://paperswithcode.co/benchmark/open-asr-leaderboard?eval=4657); [Scholar Compass](https://scholarcompass.net/en/tasks/automatic-speech-recognition/benchmarks/open-asr-leaderboard)
- The leaderboard measures WER for accuracy and inverse real-time factor (RTFx) for speed. — [Open ASR Leaderboard paper](https://www.isca-archive.org/interspeech_2026/srivastav26_interspeech.pdf)
- Artificial Analysis AA-WER, a separate benchmark on its own dataset (snapshot about late December 2026; 71 models): Seed ASR 2.5 leads at 1.59%. The best open-weights models are Salesforce SOV-Transcribe-1 (2.17%), Cohere Transcribe 2 (2.29%) and Mistral Voxtral Small (2.69%). The search extracts showed no Parakeet, Whisper or Canary entries. AA-WER numbers use a different scale and dataset from Open ASR, so do not mix them. — [Artificial Analysis](https://artificialanalysis.ai/speech-to-text/non-streaming); [AA-WER v2.0](https://artificialanalysis.ai/articles/aa-wer-v2)

**CPU vs GPU evidence**
- Parakeet v3 int8 ONNX on a laptop CPU with 4 threads: RTF 0.25 (4x faster than real time), with 1.70% WER on the first 100 clips (test set unclear). — [moonbox-dev ONNX card](https://huggingface.co/moonbox-dev/parakeet-tdt-0.6b-v3-ONNX)
- On a desktop i7-12700KF with int8: about 0.033 RTF, or about 30x real time. On an AMD EPYC: 0.018–0.038 RTF depending on quantization. — [groxaxo FastAPI wrapper](https://github.com/groxaxo/parakeet-tdt-0.6b-v3-fastapi-openai); [parakeet-int8-bench](https://github.com/mironable/parakeet-int8-bench)
- Quantization affects accuracy. One sherpa-onnx test on a single clip found int8 at 3.5–4.5% words wrong, against 1.5–3% for 4-bit and 2.5–3.5% for 8-bit or fp32. — [fyychs nbits sherpa-onnx](https://huggingface.co/fyychs/parakeet-tdt-0.6b-v3-nbits-sherpa-onnx)
- On 1,231 production CPU jobs, Parakeet had a median RTF of 0.099 against 0.160 for faster-whisper *small* (not turbo). Single author, single container. — [vidclean](https://vidclean.net/blog/parakeet-vs-whisper-cpu-transcription)

### Inferences
- For a CPU-only Windows PC, Parakeet TDT 0.6B (v2 for English-only, v3 for multilingual) gives near-top accuracy (about 6% average Open ASR WER, about 1.7% LS-clean) at many times real-time speed. Whisper large-v3 or turbo is less accurate on this leaderboard and much slower on CPU.
- With an NVIDIA GPU, Canary-Qwen-2.5B, Qwen3-ASR-1.7B, Granite Speech or Cohere Transcribe gain roughly 0.5–1 percentage point of average WER over Parakeet. That gain is likely barely noticeable in short-form dictation, and these models cost much more latency and memory (RTFx in the tens to hundreds, against thousands for Parakeet).
- The best local models' LibriSpeech-clean WER (about 1.7%) is in the same range as Wispr's claimed 1.0% LibriSpeech. The remaining gap is plausibly in spontaneous, noisy and jargon speech, and in context or personalization. No like-for-like data confirms this.

### Gaps
- The live Hugging Face leaderboard could not be fetched (host blocked), so I have no authoritative late-December 2026 snapshot. All figures come from mirrors and blogs with conflicting dates.
- No verified Open ASR number for Whisper large-v3-turbo. Community figures exist but were not found in this search.
- No Windows-specific CPU benchmark of Handy, OpenWhispr or other apps was found.

## 3. Independent head-to-head tests of Wispr Flow vs Handy, OpenWhispr, VoiceInk or Superwhisper on the same audio

### Takeaway
No neutral test was found that runs Wispr Flow and open-source local apps on identical audio and reports WER for both. The closest are:
- Superwhisper's benchmark [COMPETITOR]: Wispr raw 8.7% vs Parakeet v3 local 10.7%, on the same 8 datasets.
- The computingforgeeks Linux test: OpenWhispr and Handy measured on the same clips, but no Wispr WER.
- Voice Arena's Dictation Bench: Wispr #1 on a "zero-edit" LLM-judged metric. It did not include Handy or VoiceInk, and a paid-partnership label with Wispr was reported.

### Cited Findings
- Superwhisper benchmark [COMPETITOR]: Wispr Flow raw 8.7%, Superwhisper S1 Voice 6.6%, and Parakeet V3 local on an Apple M4 10.7% WER (the Parakeet figure is cited via a third party). The datasets are the same across entries, so this is the most like-for-like ASR comparison found. It was run by a company that sells a competing app, and cleanup was disabled for Wispr. — [Superwhisper benchmarks](https://superwhisper.com/benchmarks); [saymurmur (COMPETITOR)](https://saymurmur.app/blog/superwhisper-vs-wispr-flow)
- voice-list.com [INDEP?]: Superwhisper's hidden "Whisper Standard" local model scored 1.8% WER, Superwhisper's default Parakeet 6.1%, Wispr Flow 3.9% (May 2026), and Superwhisper cloud S1-Voice 22.8%. This contradicts Superwhisper's own S1 result. The site also argues that accuracy depends on the model, not the app. — [voice-list](https://voice-list.com/blog/superwhisper-vs-wispr-flow-which-is-more-accurate/); [voice-list: model not app](https://voice-list.com/blog/dictation-app-accuracy-depends-on-model-not-app/)
- Voice Arena Dictation Bench: real Mac apps (not APIs), 761 recordings from 87 speakers played into each of 10 apps. Five LLM judges asked whether each draft could be sent as-is; the metric is "Zero Edit Rate", plus AMEND (share of characters a person would need to change). Launch round: Wispr Flow 79.4%, Gemini Dictation 75.8%, Willow Voice 75.7%, Apple Dictation 34.6%. Wispr's character-edit rate was 0.40%. A later December 2026 run is cited by Wispr at 83.49–83.5% (757 US-English clips, 22 tools), with Superwhisper 18th at 59.97%. That later run is unverified against Voice Arena's own page. A social post noted that the announcement video carried a paid-partnership label with Wispr Flow. No Handy or VoiceInk results were found. — [Shobhit Banga (Voice Arena CEO) on X](https://x.com/shobhitbanga/status/2120527865947234622); [AGTP on X](https://x.com/AGTPinsights/status/2120565553119039701); [Voice Arena methodology PDF](https://voicearena.com/__l5e/assets-v1/e3b73104-9f2c-436d-bd32-6bc81deff56e/VoiceArena_Dictation_Benchmark_Methodology.pdf); [Wispr: Voice Arena](https://wisprflow.ai/research/voice-arena) [VENDOR-SELF]; [Wispr vs Superwhisper page, dated 3 December 2026](https://wisprflow.ai/comparison/superwhisper-alternative) [VENDOR-SELF]
- computingforgeeks (December 2026, Ubuntu 26.04 Wayland, CPU only) [INDEP?]: OpenWhispr, Handy, voxtype and Speech Note were each fed 10 LibriSpeech clips plus one jargon sentence through a PipeWire virtual microphone. OpenWhispr won on accuracy, speed and jargon, with a reported 1.42% WER and about 2.58 s latency. Handy was the slowest local app at about 5.5 s. Wispr Flow's Linux app is cloud-based and its WER was left blank. Spokenly never transcribed. — [computingforgeeks](https://computingforgeeks.com/wispr-flow-linux/)
- Informal reviews: one writer says Handy's raw transcription can match Wispr when both use a Whisper-Large-class model, but Wispr's rewrite pass makes the final text look more accurate. Another says Handy is less accurate than Wispr but good enough for daily use. DataCamp called OpenWhispr the slowest app but among the most accurate. — [Medium: Handy vs Wispr](https://medium.com/ai-tools-tips-and-news/handy-vs-wispr-flow-i-tried-to-replace-a-144-a-year-dictation-app-with-a-free-one-a0d6187ceb16); [DataCamp](https://www.datacamp.com/blog/wispr-flow-alternatives); [getvoibe (COMPETITOR)](https://www.getvoibe.com/resources/handy-vs-wispr-flow/); [LumeVoice (COMPETITOR; did not test either app)](https://lumevoice.com/blog/handy-vs-wispr-flow/)
- Willow Voice (a competing dictation app) publishes its own "zero-edit rate" benchmark [COMPETITOR]. — [Willow blog](https://willowvoice.com/blog/dictation-accuracy-zero-edit-rate-benchmark)

### Inferences
- Raw ASR: Wispr's raw accuracy is in the same band as good local models. In Superwhisper's test, Wispr raw scored 8.7% against Parakeet v3 at 10.7% on the same data, a gap of about 2 points.
- Final text: on "send as-is" metrics that include formatting and cleanup, Wispr leads the tested apps. That lead depends heavily on its LLM cleanup.
- No app-level benchmark includes Handy, OpenWhispr or VoiceInk alongside Wispr.

### Gaps
- No neutral same-audio WER for Wispr against Handy, OpenWhispr or VoiceInk.
- No YouTube test with transcribed scoring was found within this search budget.
- The full computingforgeeks per-tool table could not be fetched.

## 4. How much of Wispr's perceived quality comes from LLM cleanup, and how do local LLMs compare for cleanup quality and latency?

### Takeaway
Wispr spends a dedicated latency budget on the LLM step (100+ tokens in under 250 ms), and its headline independent win is on an LLM-judged "send as-is" metric rather than raw WER. Both point to cleanup driving much of the perceived quality. No controlled study isolates the share.

Community benchmarks from open-source dictation projects show that small local models do usable cleanup at 0.1–1 s per dictation on consumer hardware. These are self-reported and use different test sets. The models are Qwen3/Qwen3.5 at 1.7B–4B, run with llama.cpp or Ollama with thinking turned off. Gemma models tend to over-condense.

### Cited Findings
- Wispr's cleanup is a fine-tuned Llama step that must generate 100+ tokens in under 250 ms, within an end-to-end budget of under 700 ms at p99 [VENDOR-SELF]. — [Baseten](https://www.baseten.co/resources/customers/wispr-flow/)
- A reviewer says Handy's raw output can match Wispr, and that Wispr's rewrite pass is what makes its text "look more accurate". — [Medium](https://medium.com/ai-tools-tips-and-news/handy-vs-wispr-flow-i-tried-to-replace-a-144-a-year-dictation-app-with-a-free-one-a0d6187ceb16)
- Superwhisper had to disable Wispr's cleanup to score it word for word, and got 8.7% raw WER. — [Superwhisper](https://superwhisper.com/benchmarks/wispr-flow-raw)
- A Windows/Vulkan app reports Qwen3.5 4B passing 39/39 cleanup fixtures at 145 ms p50 on an RTX 5080, against 22/39 for Whisper output alone. On CPU, Qwen3.5 2B passed 33/39 at about 0.5 s. — [VoxType PR #63](https://github.com/phob/VoxType/pull/63)
- Benchmark repo for a llama.cpp cleanup wrapper (168 cases): Qwen3.5-4B averaged about 232 ms, Qwen2.5-0.5B about 78 ms, and smaller tiers trade quality for speed. — [local-dictation-cleanup](https://github.com/xuancongwen/local-dictation-cleanup)
- On an M4 Pro, Qwen3.5 2B scored 89% exact match at about 297 ms median, against Gemma 3 1B at 60% and about 228 ms. — [scribe local-model-benchmark](https://github.com/ChrisMcKee1/scribe/blob/main/docs/local-model-benchmark.md)
- On a Mac with Ollama or llama.cpp, Qwen3 1.7B took about 0.77 s per dictation with a 0.87 match score, and Qwen3 4B took 3.5 s with 0.91. Thinking mode must be off or latency balloons. — [speechify PR #73](https://github.com/Sumedhbhat/speechify/pull/73)
- Gemma 4 E2B added 638 ms p50 and 913 ms p95, against 1,064 ms and 1,520 ms for Qwen3-4B, over 118 dictations. Gemma condensed more, with content-word recall of 0.53 against 0.69. Qwen3-4B-Instruct-2507 was recommended for quality. — [codlume/voice #311](https://github.com/codlume/voice/issues/311); [#312](https://github.com/codlume/voice/issues/312)
- Llama 3.2 1B and Gemma 3 270M/1B failed many cases. llama-server prompt checkpointing (reusing a cached shared prompt) is credited with keeping latency low. — [search extract from the local cleanup repos above](https://github.com/xuancongwen/local-dictation-cleanup)
- One app proposes on-device Qwen 1.7B plus Gemma 4 E2B cleanup as an opt-in feature. — [dictation-app PR #337](https://github.com/gargankit90/dictation-app/pull/337)

### Inferences
- A local pipeline of Parakeet followed by Qwen3.5 2–4B (llama.cpp, thinking off, cached system prompt) can plausibly reach a total latency comparable to Wispr's under-700 ms target on a mid-range GPU. On CPU-only machines, cleanup is likely to add about 0.5 s or more.
- Cleanup quality from small local models is "good" on fixture tests, but no study compares it directly with Wispr's fine-tuned Llama or with cloud models such as GPT or Claude on the same dictations.

### Gaps
- No controlled ablation (Wispr with and without cleanup on a final-text metric) was found.
- No head-to-head of local and cloud LLM cleanup on the same dictation set with a shared metric was found. All local numbers are self-reported by app developers.

## 5. Accented English (for example Indian English)

### Takeaway
The data is thin. On Svarah, the Indian-accented English benchmark (9.6 h, 117 speakers), Whisper large-v3 does best among tested open models at about 7.1% WER. Whisper large-v3-turbo is about 7.2% (reported by a fine-tuning project). Parakeet's Svarah number was not retrievable. On another Indian-English corpus, Parakeet-TDT v2 was runner-up. No accent data exists for Wispr Flow.

### Cited Findings
- Svarah (Interspeech 2023): 9.6 h from 117 speakers. Whisper models performed best, with the smallest gap between Svarah and L1 data, and medium and large variants reached single-digit WER. — [Svarah paper](https://www.isca-archive.org/interspeech_2023/javed23_interspeech.pdf)
- indian-asr-bench (9 systems × 3 corpora, with bootstrap confidence intervals): on Svarah, Whisper Large-v3 scored 7.11% (best) and Whisper Medium 7.89%. On the TIE_shorts corpus, Parakeet-TDT-0.6B-v2 scored 15.60%, runner-up to Whisper Medium. Qwen3-ASR and Parakeet CTC were also tested, but their numbers were not legible in the extract. — [indian-asr-bench](https://github.com/theshivam7/indian-asr-bench)
- Stock whisper-large-v3-turbo scored about 7.2% on the Svarah test set, per a LoRA fine-tuning project. — [svara-tune](https://github.com/kumarswamyg2005/svara-tune)

### Inferences
- For heavily accented (Indian) English, Whisper large-v3 or turbo may beat Parakeet even though Parakeet scores better on the US/UK-centric Open ASR Leaderboard. This argues for apps that let users switch models, such as Handy, OpenWhispr and Whisper-based tools. Accent results should be checked on the user's own voice.

### Gaps
- No Svarah results for Parakeet v3, Canary-Qwen, Cohere Transcribe or Granite were found in retrievable form.
- No accent-specific data was found for Wispr Flow / Canto.
