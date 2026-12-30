# Open-source, free, fully local Wispr Flow alternatives on Windows 11 (English): tool landscape

Method note: `gh api` and `api.github.com` were blocked in this session (HTTP 403). Facts below come from repo files on raw.githubusercontent.com (README, LICENSE, CHANGELOG, source files) and from github.com pages (repo home, releases, issue searches). Star counts are the rounded figures GitHub shows (for example "44.4k"). Exact counts were not available. GitHub release cards often hide the year. Where a year could not be confirmed, these notes say so. Research date: 2026-12-30.

## Q0. Which candidates exist, and how do they compare at a glance?

### Takeaway
Three tools combine Windows 11 installers, bundled local speech models (Parakeet and/or Whisper), a push-to-talk hotkey that pastes at the cursor, a personal dictionary, and a free path to local-LLM cleanup: **Handy** (MIT, Tauri), **OpenWhispr** (MIT, Electron, with optional paid cloud tiers) and **Whispering** (AGPL-3.0, Tauri). These are the closest matches to Wispr Flow. **VoiceInk is macOS-only.** Vibe and Buzz are file and meeting transcribers, not system-wide dictation tools. whisper-local, Calliop and Yap are smaller Windows-capable dictation projects. Resonant could not be verified from a primary source.

### Cited Findings
Summary fact table. Every cell is sourced in the per-question sections below.

| Tool | License (LICENSE file) | Free? | Windows 11 | Framework | Local STT models | Local LLM cleanup | Latest release seen | Stars (GitHub UI) | Open issues |
|---|---|---|---|---|---|---|---|---|---|
| Handy (cjpais/Handy) | MIT | Fully free | Yes (installer, winget) | Tauri (Rust) | Parakeet V2/V3, Parakeet Unified EN 0.6B, Whisper Small/Medium/Turbo/Large, Moonshine, SenseVoice, Canary, Cohere, GigaAM, Breeze | Yes, through a "Custom" OpenAI-compatible provider (default `http://localhost:11434/v1`, the Ollama port) | v0.10.3, 07 Dec (year shown as 2026 in context) | 44.4k | 75 |
| OpenWhispr | MIT | Free locally. Paid Cloud Pro/Business plans exist | Yes (.exe) | Electron 43 | Ribbon 1, Whisper, Parakeet, Cohere Transcribe, Orukeet, Qwen3-ASR | Yes, bundled llama.cpp (Qwen, Gemma, LFM, OpenWhispr Text Edit) plus self-hosted/custom endpoints | v1.12.8, 2026-12-24 | 14.4k | 185 |
| VoiceInk | GPL-3.0 | Paid prebuilt app (free trial). Free only if you build it yourself | **No: macOS 15+ only** | Native Swift | Whisper, Parakeet, SenseVoice, Qwen3-ASR, Cohere | On-device "Refine Mini" (macOS) | v2.31, 23 Dec (year not shown) | 7.5k | 170 |
| Whispering (EpicenterHQ/epicenter) | AGPL-3.0 (monorepo LICENSE) | Free, no account. Optional Epicenter Cloud | Yes (`_x64-setup.exe`) | Tauri | Parakeet Unified EN, Parakeet TDT v3, Nemotron Unified. Whisper C++ and Moonshine were removed from Windows builds in v7.11.0 | Yes, custom OpenAI-compatible provider (Ollama, LocalAI, vLLM named) | Whispering v7.11.0, 27 Dec (year not shown). Main branch Cargo.toml is at 8.0.0 | 4.9k (monorepo) | 102 (monorepo) |
| Vibe | MIT | Free | Yes ("signed… on Windows") | Tauri | Whisper, Nemotron 3.5, Parakeet TDT v3 | Ollama for summaries/analysis only | v3.4.0, 1 Dec 2026 | 8.6k | 198 |
| Buzz | MIT | Free | Yes (unsigned installer, SourceForge) | Python/Qt | Whisper (whisper.cpp, faster-whisper, HF Transformers) | Plugin for AI summaries | v1.4.5, 23 Aug (year not shown) | 23.7k | 17 |
| whisper-local (drajb) | MIT (per repo page) | Free | Yes (.exe or pip) | Python | faster-whisper / Whisper (default `base`) | Yes, Ollama at localhost:11434, off by default | not verified | 231 | 1 |
| Calliop (Lappom) | AGPL-3.0 | Free | Yes, Windows 10/11 only (NSIS .exe / .msi) | Tauri 2 | Whisper via whisper.cpp | Yes, bundled Qwen3 through a llama.cpp sidecar | v0.1.0 referenced, date not verified | 2 | not shown |
| Yap (nicremo) | MIT | Free (cloud Groq optional) | Yes (unsigned NSIS .exe) | Electron | Local Whisper (ONNX), Parakeet primeLine (German), Cohere Transcribe 2 | Cloud (Groq) cleanup is documented. Local LLM cleanup was not verified | not verified | not verified | not verified |
| OpenTypeless | MIT | Freemium (Pro / Lifetime Starter) | Yes (.exe/.msi, unsigned) | Tauri | No bundled model. Needs a "Whisper-compatible" local endpoint (Speaches preset) | Local/self-hosted LLM endpoints, Ollama icon listed | not verified | not verified | not verified |
| Resonant | **not verified** | not verified | Reported "Windows beta" (competitor page only) | not verified | Reportedly Parakeet, Qwen3-ASR | not verified | not verified | not verified | not verified |

### Inferences
- For Windows 11 + English + fully local + free, the top three are Handy, OpenWhispr and Whispering. Handy has by far the largest community (44.4k stars, about 3x OpenWhispr) and the fewest open issues relative to its size.
- OpenWhispr has the most Wispr-like feature set (per-app tone rules, snippets, dictionary import from Wispr Flow), but it carries Electron weight, paid cloud upsells, and the largest open Windows issue list (83 matches).

### Gaps
- Exact star and issue counts, and commit counts for the last 3 months, could not be pulled because the GitHub API was blocked. Only rounded UI figures and release cadence are available.
- No primary source (repo or official site) was found for Resonant. aquavoice.com (a competitor) was unreachable from this session.

## Q1. License, and is it truly free or freemium (what is paywalled)?

### Takeaway
Handy, Vibe, Buzz and whisper-local are MIT and free with no paid tier. OpenWhispr is MIT and free on-device, but sells paid cloud plans. Whispering is AGPL-3.0 and free. VoiceInk is GPL-3.0, but the convenient prebuilt app is a paid licence. Calliop is AGPL-3.0. OpenTypeless is MIT with paid cloud tiers.

### Cited Findings
- Handy LICENSE: "MIT License, Copyright (c) 2025 CJ Pais". The README adds that the Handy name, logo and brand assets are not open source, so forks must rebrand — [Handy LICENSE](https://github.com/cjpais/Handy/blob/main/LICENSE); [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy describes itself as "A free, open source, and extensible speech-to-text application that works completely offline" and says it is "Free: Accessibility tooling belongs in everyone's hands, not behind a paywall" — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- OpenWhispr LICENSE: "MIT License, Copyright (c) 2024 OpenWhispr Team" — [OpenWhispr LICENSE](https://github.com/OpenWhispr/openwhispr/blob/main/LICENSE)
- OpenWhispr README: "Everything that runs on your device is free, with no account and no word limit." Free on-device: local transcription (Ribbon 1, Whisper, Parakeet, Cohere, Orukeet), local AI models (OpenWhispr Text Edit, Qwen, Gemma, LFM), local diarization, custom dictionary, BYO-key cloud. Free Cloud: 2,000 hosted words/week and 5 h of meetings/month. Paid Cloud plans: unlimited cloud transcription, 20 h/month (Pro) or unlimited (Business) meetings, cross-device sync, public note links, personal API/MCP, mobile app, workspace roles, SSO — [OpenWhispr README](https://github.com/OpenWhispr/openwhispr/blob/main/README.md)
- OpenWhispr's changelog shows ongoing billing work ("One plan per workspace… billed per member", "Plans & Billing redesign") and connectors gated on free plans ("connectors say they need a paid plan") — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- VoiceInk LICENSE is GNU GPL v3. The README says "Get the latest version with a free trial from tryvoiceink.com. Your purchase helps me work on VoiceInk full-time." Building from source is free, but "the compiled version includes additional benefits like automatic updates, priority support." It is "not accepting pull requests" — [VoiceInk README](https://github.com/Beingpax/VoiceInk/blob/main/README.md); [VoiceInk LICENSE](https://github.com/Beingpax/VoiceInk/blob/main/LICENSE)
- Epicenter monorepo LICENSE is GNU AGPL v3, and the README badge says "AGPL-3.0-or-later". There is no separate LICENSE in `apps/whispering/` (404) — [Epicenter LICENSE](https://github.com/EpicenterHQ/epicenter/blob/main/LICENSE); [Epicenter README](https://github.com/EpicenterHQ/epicenter/blob/main/README.md)
- Whispering "needs no account". An Epicenter Cloud connection is optional and adds "Intelligence" cleanup and shared preferences — [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- Vibe LICENSE: MIT (Copyright (c) 2024 thewh1teagle) — [Vibe LICENSE](https://github.com/thewh1teagle/vibe/blob/main/LICENSE)
- Buzz LICENSE: MIT (Copyright (c) 2022 Chidi Williams) — [Buzz LICENSE](https://github.com/chidiwilliams/buzz/blob/main/LICENSE)
- whisper-local: MIT, per the repo page — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: AGPL-3.0 (LICENSE file and README badge) — [Calliop README](https://github.com/Lappom/Calliop/blob/main/README.md)
- OpenTypeless: MIT LICENSE, but the README lists "Account / Upgrade — sign in, check cloud words, manage Pro or Lifetime Starter access" — [OpenTypeless README](https://github.com/tover0314-w/opentypeless/blob/main/README.md)
- Yap: MIT LICENSE — [Yap LICENSE](https://github.com/nicremo/yap/blob/main/LICENSE)
- VoiceTypr's README reportedly says "Pay once, use forever" (search snippet only, not opened) — [VoiceTypr README](https://raw.githubusercontent.com/ideaplexa/voicetypr/main/README.md)

### Inferences
- Under AGPL, Whispering imposes source-sharing duties only if someone modifies it and offers it as a network service. For personal use this has no practical effect.
- OpenWhispr's free tier is not crippled for local use. The upsell pressure is in the UI and cloud features, not in the local dictation path.

### Gaps
- Whether VoiceInk's licence price changed in 2026 was not checked (irrelevant on Windows anyway).
- VoiceTypr's licence and pricing were not verified from its LICENSE file.

## Q2. Windows 11 support (installer, native vs Electron/Tauri) and macOS-only status

### Takeaway
Handy, OpenWhispr, Whispering, Vibe, Buzz, whisper-local, Calliop, Yap and OpenTypeless all publish Windows installers. VoiceInk is confirmed macOS-only (macOS 15+). Handy, Whispering, Vibe, Calliop and OpenTypeless use Tauri (Rust + system WebView2). OpenWhispr and Yap use Electron. Buzz and whisper-local are Python apps.

### Cited Findings
- Handy: "Works on Windows, macOS, and Linux". Download from releases or the website. "Windows: Also available via winget: `winget install cjpais.Handy`" (community-maintained). Built on Tauri. v0.10.0 "Switched the Windows NSIS installer to the Handy icon" — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md); [Handy releases](https://github.com/cjpais/Handy/releases)
- OpenWhispr: the download table lists "Windows: .exe". Tech stack: "Electron 43", React 19, whisper.cpp, sherpa-onnx, onnxruntime-node, llama.cpp — [OpenWhispr README](https://github.com/OpenWhispr/openwhispr/blob/main/README.md)
- OpenWhispr's Windows-specific work: GPU packs are "Authenticode-signed so Smart App Control and App Control for Business let them run, and one that's still blocked falls back to CPU". Native modules are signed so "Windows no longer blocks them at startup (#3422)" — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- VoiceInk: "Voice to text app for macOS". Requirements: "macOS 15.0 or later". No Windows build is mentioned in the README or in the latest 4 releases (v2.26 to v2.31) — [VoiceInk README](https://github.com/Beingpax/VoiceInk/blob/main/README.md); [VoiceInk releases](https://github.com/Beingpax/VoiceInk/releases)
- Whispering v7.11.0 assets include `Whispering_7.11.0_x64-setup.exe` (no .msi seen), plus .dmg/.rpm/.deb/.AppImage. It is a Tauri app ("Tauri loads its windows from Vite") — [Epicenter releases](https://github.com/EpicenterHQ/epicenter/releases); [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- The Whispering CLI "is tested on macOS… Windows has no listener and returns 2 for recording commands". The GUI app is unaffected — [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- Vibe: supported platforms "MacOS, Windows, Linux". Release notes for v3.4.0/v3.3.8 say "Signed and notarized on macOS and Windows" — [Vibe README](https://github.com/thewh1teagle/vibe/blob/main/README.md); [Vibe releases](https://github.com/thewh1teagle/vibe/releases)
- Buzz on Windows: "Get the installation files from the SourceForge… App is not signed, you will get a warning" — [Buzz README](https://github.com/chidiwilliams/buzz/blob/main/README.md)
- whisper-local: "Windows 10+ · macOS". Ships a standalone `whisper-local.exe`, or installs via pipx/pip/uv on Python 3.11–3.13 — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: "platform-Windows 10/11" badge. Installers are `Calliop_*_x64-setup.exe` (NSIS) or `.msi`. Tauri 2 — [Calliop README](https://github.com/Lappom/Calliop/blob/main/README.md); [Calliop repo](https://github.com/Lappom/Calliop)
- Yap: "Windows (x64) Yap-<version>-setup.exe… the installer is currently unsigned, so Windows SmartScreen may ask for confirmation". Electron (`npx electron-builder --win`) — [Yap README](https://github.com/nicremo/yap/blob/main/README.md)
- OpenTypeless: "Windows 10/11 x64 OpenTypeless_<version>_x64-setup.exe; use .msi for managed installation". Unsigned. "cross-platform Tauri app" — [OpenTypeless README](https://github.com/tover0314-w/opentypeless/blob/main/README.md)
- Resonant: one search summary of a competitor (Aqua Voice) comparison page says Resonant runs on Apple Silicon Macs, "with its Windows version still in beta". This is marketing from a rival and was not fetched directly (host unreachable) — [aquavoice.com/vs/resonant](https://aquavoice.com/vs/resonant) (unverified)
- Other Mac-only open-source apps surfaced in search: FreeFlow ("ships as a Mac download"), MacParakeet (Apple Silicon), FluidVoice (macOS-only, "Windows listed as coming later") — [FreeFlow](https://github.com/zachlatta/freeflow); [MacParakeet](https://github.com/moona3k/macparakeet); [FluidVoice README](https://raw.githubusercontent.com/altic-dev/Fluid-oss/main/README.md) (search snippets only)

### Inferences
- Tauri apps (Handy, Whispering) should have a lighter memory footprint on Windows 11 than Electron apps (OpenWhispr, Yap). This was not benchmarked here.
- Unsigned installers (Buzz, Yap, OpenTypeless) will trigger SmartScreen warnings. Signed ones (Vibe, OpenWhispr native modules) are smoother on locked-down machines.

### Gaps
- Code-signing status of Handy's and Whispering's Windows installers was not verified.
- Whether Vibe's v3.4.0 Windows assets are .exe or .msi was not visible (only part of the 19 assets was shown).

## Q3. Local speech models supported and GPU/CPU requirements

### Takeaway
For English, the strongest local options on Windows are NVIDIA Parakeet (TDT 0.6B v2/v3 and the "Parakeet Unified EN 0.6B" GGUF) and Whisper Large-v3 Turbo. Handy and Whispering ship Parakeet and run acceptably on CPU. Whisper Large/Turbo benefits from a GPU through Vulkan (NVIDIA, AMD or Intel) or CUDA.

### Cited Findings
- Handy README: "Whisper models (Small/Medium/Turbo/Large) with GPU acceleration when available" and "Parakeet V3 - CPU-optimized model with excellent performance and automatic language detection". Silero VAD filters silence — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy's recommended manual download is "Parakeet Unified EN 0.6B (single .gguf file, recommended): Q8_0 (731 MB)". Whisper files: Small 487 MB, Medium (q4_1) 492 MB, Turbo (large-v3-turbo) 1600 MB, Large (large-v3 q5_0) 1100 MB — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy's model registry includes parakeet-tdt-0.6b-v2, parakeet-tdt-0.6b-v3, moonshine-base, moonshine tiny/small/medium streaming-en, sense-voice-int8, gigaam-v3, canary-180m-flash, canary-1b-v2, cohere-int8, Whisper Small/Medium/Turbo/Large and Breeze ASR. It also auto-discovers custom GGML/GGUF models — [Handy model.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/managers/model.rs); [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy's GPU path on Windows is Vulkan. Handy "asks the Vulkan loader to skip implicit layers to avoid crashes caused by overlay and capture hooks (#2049). GPU acceleration remains enabled" — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- OpenWhispr local STT: Ribbon 1, Whisper, NVIDIA Parakeet (links parakeet-tdt-0.6b-v3), Cohere Transcribe, Orukeet. Its changelog also mentions Qwen3-ASR and Cohere Transcribe 2 (2B) locally — [OpenWhispr README](https://github.com/OpenWhispr/openwhispr/blob/main/README.md); [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- OpenWhispr on Windows/Linux downloads "pinned CUDA and Vulkan packs". It "detects AMD and Intel Vulkan VRAM during local setup". A blocked GPU pack falls back to CPU — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- Whispering: "Home offers Parakeet Unified for English dictation (731 MB). It shows words while you speak." Parakeet TDT v3 (485 MB) detects the language and transcribes on stop. Nemotron Unified (740 MB) covers 25 languages. "Start with Parakeet Unified for English" — [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- Whispering v7.11.0: "Fixes Vulkan crashes on CPU-only systems (#840, #829). Windows builds now include only Parakeet. Whisper C++ and Moonshine were removed from Windows." v7.10.0 was flagged as superseded because Windows builds "may crash due to Vulkan/whisper-rs issues" — [Epicenter releases](https://github.com/EpicenterHQ/epicenter/releases)
- Vibe: "Supports Whisper, Nemotron 3.5, and Parakeet TDT v3 models". "Optimized for Nvidia / AMD / Intel GPUs! (Vulkan/CoreML)" — [Vibe README](https://github.com/thewh1teagle/vibe/blob/main/README.md)
- Buzz: whisper backends with "CUDA acceleration support for Nvidia GPUs" and "Vulkan acceleration support for Whisper.cpp on most GPUs, including integrated GPUs" — [Buzz README](https://github.com/chidiwilliams/buzz/blob/main/README.md)
- whisper-local: faster-whisper (CTranslate2). The default model is `base` (141 MB). "CPU works out of the box". Optional CUDA / ROCm / OpenVINO. Parakeet is not mentioned — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: Whisper `small` via whisper.cpp with "optional Vulkan GPU acceleration". Initial download about 466 MB — [Calliop README](https://github.com/Lappom/Calliop/blob/main/README.md)
- Yap: offline "local Whisper (ONNX), Parakeet primeLine (German GGUF) or Cohere Transcribe 2 (GGUF)" — [Yap README](https://github.com/nicremo/yap/blob/main/README.md)

### Inferences
- An English Windows user without a discrete GPU should pick Parakeet (V3 or Unified EN) in Handy or Whispering. Whisper Turbo/Large is the GPU option.
- Whispering's removal of Whisper C++ from Windows builds limits it to Parakeet on Windows. That suits English but reduces model choice there.

### Gaps
- No official minimum RAM/VRAM figures were found for any tool. Model file sizes are the only hard numbers.
- No independent English WER benchmarks comparing these apps to Wispr Flow were in scope or found here.

## Q4. Local LLM cleanup (filler removal, grammar) and context awareness

### Takeaway
All three front-runners can clean up text with a fully local LLM. Handy connects to any OpenAI-compatible loopback endpoint (its Custom provider defaults to the Ollama port) and also has built-in non-LLM filler-word removal. OpenWhispr bundles llama.cpp with downloadable local models and supports per-app/per-URL tone rules (context awareness). Whispering supports a custom OpenAI-compatible provider (Ollama, LocalAI, vLLM). Calliop bundles Qwen3 via llama.cpp, and whisper-local uses Ollama.

### Cited Findings
- Handy post-processing providers in source: OpenAI, Z.ai, OpenRouter, Anthropic, Groq, Cerebras, Apple Intelligence (macOS), AWS Bedrock, and "Custom provider always comes last" with `base_url: "http://localhost:11434/v1"` and `allow_base_url_edit: true` — [Handy settings.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs)
- Handy v0.10.3: "Post-processing requests now connect directly to loopback providers". v0.10.0 added Anthropic Messages format to the Custom provider and "preserved dictation when post-processing returns blank text" — [Handy releases](https://github.com/cjpais/Handy/releases)
- Handy has `filler_word_removal_enabled` and `custom_filler_words` settings (rule-based, separate from the LLM) and a `--toggle-post-process` hotkey/CLI flag — [Handy settings.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs); [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy's "transcription hook" (rewrite text before paste via a script, which can be app-aware) is documented for macOS and Linux only — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- OpenWhispr: "Local AI models (OpenWhispr Text Edit, Qwen, Gemma, LFM) and local AI agent" are free. llama.cpp is listed "for AI text processing". "Windows pins a signed Vulkan `llama-server` (b12110) pack" — [OpenWhispr README](https://github.com/OpenWhispr/openwhispr/blob/main/README.md); [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- OpenWhispr: "Local cleanup models stay local. With a local, self-hosted or enterprise cleanup model, dictations… always uses your own model (#2713)". "The local cleanup model warms up as you speak" — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- OpenWhispr context awareness (v1.12.8): "Match dictation tone and language rules by app or browser URL across macOS, Windows, and Linux". Its Voice Assistant can use selected text and, if allowed, a screenshot as context — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- Whispering v7.8.0 "Added a custom OpenAI-compatible provider for transformations. Examples include Ollama, LocalAI, and vLLM". v7.9.0 added OpenAI-compatible transcription endpoints — [Epicenter releases](https://github.com/EpicenterHQ/epicenter/releases)
- Whispering's cleanup design: "Cleanup fixes the text and never reshapes it". "Cleanup is skipped for fewer than four words, after its timeout, and when its answer is empty, padded, chatty". Its prompt is a user-editable `cleanup.md`. Loopback HTTP is accepted for local servers — [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- VoiceInk has context awareness ("Intelligent app detection automatically applies your perfect pre-configured settings based on the app/URL"; "understands your screen content"). v2.30 added "VoiceInk Refine Mini for faster on-device enhancement". All macOS-only — [VoiceInk README](https://github.com/Beingpax/VoiceInk/blob/main/README.md); [VoiceInk releases](https://github.com/Beingpax/VoiceInk/releases)
- whisper-local: optional cleanup through local Ollama, "Off by default and fully local". Default endpoint localhost:11434, model llama3.2, 5 s timeout. There is also an AI rephrase hotkey (Ctrl+Shift+Win) — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: "AI auto-edits — filler removal, punctuation, and light rephrasing via Qwen3 (llama.cpp sidecar)", plus "per-app tone" — [Calliop README](https://github.com/Lappom/Calliop/blob/main/README.md)
- OpenTypeless: "App-aware writing detects the active application locally". It supports "compatible local/self-hosted endpoints" for STT and LLM — [OpenTypeless README](https://github.com/tover0314-w/opentypeless/blob/main/README.md)
- Vibe's Ollama support is for "local AI analysis and batch summaries", not dictation cleanup — [Vibe README](https://github.com/thewh1teagle/vibe/blob/main/README.md)

### Inferences
- With Handy or Whispering, cleanup quality depends on the user's local model (Ollama, LM Studio or llama-server). OpenWhispr is the only front-runner that bundles and auto-configures a local cleanup LLM on Windows, so it gets closest to Wispr's zero-setup polish.
- None of the open tools verifiably matches Wispr Flow's deep context awareness (reading on-screen text in the target field) on Windows. OpenWhispr's per-app/URL rules and OpenTypeless's app categories are the nearest.

### Gaps
- Whether Handy's Custom provider accepts LM Studio's default port without edits was not checked (the base URL is editable, so it should).
- No source compared the output quality of local cleanup models against Wispr Flow.

## Q5. Personal dictionary, push-to-talk hotkey, paste method

### Takeaway
Handy, OpenWhispr, Whispering, whisper-local, Calliop and Yap all offer a global hotkey with push-to-talk or toggle, clipboard-based auto-paste, and a custom-word list. Handy exposes the most paste options on Windows (Ctrl+V, Direct typing, Shift+Insert, Ctrl+Shift+V, external script) and a beta "Reliable Paste".

### Cited Findings
- Handy hotkey modes: `Toggle`, `PushToTalk`, and the default `HoldOrToggle` (hold is push-to-talk, tap locks recording). On Windows/macOS the default keyboard implementation is "HandyKeys" — [Handy settings.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs)
- Handy paste methods: `CtrlV` (default on Windows), `Direct`, `None`, `ShiftInsert`, `CtrlShiftV`, `ExternalScript`. Paste delays are configurable, and `reliable_paste` ("restore the clipboard only after the target app actually reads the transcript… macOS and Windows only") is debug-gated beta — [Handy settings.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs); [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy has a `custom_words` setting. Its Raycast integration mentions "manage dictionary" — [Handy settings.rs](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs); [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- OpenWhispr: "global hotkey to dictate into any app with automatic pasting". Custom dictionary is free. You can import a Dragon vocabulary, and v1.12.8's Import Hub imports dictionary terms and snippets "from Wispr Flow, Superwhisper… VoiceInk". There is a push-to-talk mode on Windows (open issue #3987 references "Windows push-to-talk") — [OpenWhispr README](https://github.com/OpenWhispr/openwhispr/blob/main/README.md); [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md); [OpenWhispr issues](https://github.com/OpenWhispr/openwhispr/issues?q=is%3Aissue+is%3Aopen+windows)
- Whispering: "Press a shortcut in any app, speak, then press it again. Whispering copies the text to your clipboard or pastes it". `dictionary.txt` holds bare words (sent to the recognizer as hints) and `heard -> written` replacement rules. "um ->" deletes the word. "Parakeet TDT, both Unified models and Whisper accept dictionary terms" — [Whispering README](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/README.md)
- whisper-local: "Hold Ctrl+Win (Windows)… Release to paste". `recording_mode`: `push_to_talk` or `toggle`. Delivery is `paste` (Ctrl+V) or `type`, using `SendInput` on Windows. `whisper.hotwords` and vocabulary corrections are available — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: "Alt + Space shortcut (toggle or push-to-talk) in any app", "Personal dictionary, snippets" — [Calliop README](https://github.com/Lappom/Calliop/blob/main/README.md)
- Yap: "Hold your shortcut to talk and release to paste. Double tap for hands-free". Personal dictionary. "Automatic paste restores the previous clipboard by default" — [Yap README](https://github.com/nicremo/yap/blob/main/README.md)
- OpenTypeless on Windows: `Right Alt` hotkey, hold or toggle. Output via "Keyboard simulation, clipboard paste/copy-only, Windows SendInput, clipboard restore" — [OpenTypeless README](https://github.com/tover0314-w/opentypeless/blob/main/README.md)
- VoiceInk (macOS) has push-to-talk and a Personal Dictionary — [VoiceInk README](https://github.com/Beingpax/VoiceInk/blob/main/README.md)
- Vibe and Buzz document no global dictate-and-paste hotkey. Their features are file/URL/mic/system-audio transcription in their own window — [Vibe README](https://github.com/thewh1teagle/vibe/blob/main/README.md); [Buzz README](https://github.com/chidiwilliams/buzz/blob/main/README.md); [Buzz releases](https://github.com/chidiwilliams/buzz/releases)

### Inferences
- Vibe and Buzz should be ruled out as Wispr replacements. They suit meeting or file transcription, not type-anywhere dictation.

### Gaps
- Whether Whispering's shortcut supports true hold-to-talk (not just press/press-again) on Windows was not confirmed. The README describes the toggle flow.

## Q6. Maintenance health (latest release, stars, issues, recent activity)

### Takeaway
Handy, OpenWhispr, Vibe and Whispering all shipped several releases in Nov–Dec 2026 (Whispering's year is inferred, not shown). Handy is the most popular (44.4k stars) with a lean issue backlog. OpenWhispr ships very frequently. Buzz's last visible release is v1.4.5 (23 Aug, year not shown). Calliop and whisper-local are small single-maintainer projects.

### Cited Findings
- Handy: 44.4k stars, 4.3k forks, 991 commits, 75 open issues, 149 open PRs — [Handy repo](https://github.com/cjpais/Handy). Releases: v0.10.3 (07 Dec), v0.10.2 (24 Nov), v0.10.1 (14 Nov), v0.10.0 (02 Nov), v0.9.8 (03 Oct). The page omits years — [Handy releases](https://github.com/cjpais/Handy/releases). Main-branch `tauri.conf.json` version is "0.10.3" — [Handy tauri.conf.json](https://github.com/cjpais/Handy/blob/main/src-tauri/tauri.conf.json)
- OpenWhispr: 14.4k stars, 1.9k forks, 3,358 commits, 185 open issues — [OpenWhispr repo](https://github.com/OpenWhispr/openwhispr). Changelog: 1.12.8 (2026-12-24), 1.12.7 (2026-12-13), 1.12.6 (2026-12-10), 1.12.5 (2026-12-07), 1.12.2 (2026-11-25), 1.12.1 (2026-11-24), 1.12.0 (2026-11-17). package.json is "1.12.8" — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md); [OpenWhispr package.json](https://github.com/OpenWhispr/openwhispr/blob/main/package.json)
- VoiceInk: 7.5k stars, 2,062 commits, 170 open issues. Releases v2.31 (23 Dec), v2.30 (08 Dec), v2.27 (11 Nov), v2.26 (07 Nov), years not shown — [VoiceInk repo](https://github.com/Beingpax/VoiceInk); [VoiceInk releases](https://github.com/Beingpax/VoiceInk/releases)
- Epicenter monorepo (contains Whispering): 4.9k stars, 397 forks, 27,972 commits, 102 open issues, 64 open PRs. Whispering releases v7.11.0 (27 Dec, Latest), v7.10.0 (11 Dec), v7.9.0 (09 Dec), v7.8.0 (03 Dec), years not shown. The main branch `apps/whispering/src-tauri/Cargo.toml` is `version = "8.0.0"` — [Epicenter repo](https://github.com/EpicenterHQ/epicenter); [Epicenter releases](https://github.com/EpicenterHQ/epicenter/releases); [Whispering Cargo.toml](https://github.com/EpicenterHQ/epicenter/blob/main/apps/whispering/src-tauri/Cargo.toml)
- Vibe: 8.6k stars, 632 forks, 1,972 commits, 198 open issues. Releases v3.4.0 (1 Dec 2026), v3.3.8 (21 Nov 2026) — [Vibe repo](https://github.com/thewh1teagle/vibe); [Vibe releases](https://github.com/thewh1teagle/vibe/releases)
- Buzz: 23.7k stars, 1.8k forks, 895 commits, 17 open issues. Releases v1.4.5 (23 Aug), v1.4.4 (14 Mar), v1.4.3 (25 Jan), years not shown — [Buzz repo](https://github.com/chidiwilliams/buzz); [Buzz releases](https://github.com/chidiwilliams/buzz/releases)
- whisper-local: 231 stars, 47 forks, 631 commits, 1 open issue, 3 open PRs. No release version visible — [drajb/whisper-local](https://github.com/drajb/whisper-local)
- Calliop: 2 stars, 195 commits, 14 open PRs. v0.1.0 is referenced, date not shown — [Calliop repo](https://github.com/Lappom/Calliop)

### Inferences
- Handy's and OpenWhispr's release cadence (4+ releases in roughly 2 months) indicates active maintenance through December 2026. So does Vibe's.
- The VoiceInk and Whispering release dates are probably 2026, given their content (they reference 2026-era models such as Cohere Transcribe 2 and Qwen3-ASR, which also appear in OpenWhispr's dated 2026 changelog). The year itself was not displayed.

### Gaps
- Commit counts for the last 3 months could not be computed (the GitHub API was blocked and the commit-history pages were not fetched). Activity is inferred from release cadence only.
- Exact (non-rounded) star counts were not verified.

## Q7. Known Windows problems from GitHub issues and docs

### Takeaway
Problems recur across tools: pasting into apps running as Administrator fails (Handy documents this as a Windows limitation), the clipboard gets restored before the target app reads it (old clipboard pasted), Vulkan/GPU crashes (Handy and Whispering both shipped workarounds), Bluetooth/Realtek mic capture issues, and SmartScreen/Smart App Control/antivirus blocks.

### Cited Findings
- Handy, admin apps: "Windows doesn't let Handy paste into apps that are running as administrator, so Handy shows an error and the transcript is saved in History. With the Handy Keys keyboard implementation, the shortcut also won't work while an administrator app is focused." v0.10.1 "Added a warning when Handy runs in an elevated Windows window" — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md); [Handy releases](https://github.com/cjpais/Handy/releases)
- Handy, wrong paste: "If the transcription is correct in History but Handy inserts text you copied earlier, see issue #502". The fix is "Reliable Paste (Beta)" or a larger "Paste Delay (After)" — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md)
- Handy, GPU: the Vulkan implicit-layer skip avoids "crashes caused by overlay and capture hooks (#2049)". Open issues include #2129 "Crash when laptop dGPU disabled when Transcribe acceleration = Auto", #2768 (Qwen3-ASR on Vulkan drops audio, RTX 3060 Ti) and #2648 (Cohere Nano empty transcripts) — [Handy README](https://github.com/cjpais/Handy/blob/main/README.md); [Handy Windows issues](https://github.com/cjpais/Handy/issues?q=is%3Aissue+is%3Aopen+windows)
- Handy, hotkeys and mic: #2408 "tray icon update fails (E_FAIL)… leaving the hotkey dead", #2726 (media key shortcut not saved), #2678 (AirPods mic loses 57–70% of audio), #2141 (Realtek mic captures digital silence due to forced F32). v0.10.3 added a WASAPI buffer fallback. In total, 39 open issues match "windows" — [Handy Windows issues](https://github.com/cjpais/Handy/issues?q=is%3Aissue+is%3Aopen+windows); [Handy releases](https://github.com/cjpais/Handy/releases)
- OpenWhispr: 83 open issues match "windows". Examples: #3987 "Windows push-to-talk starts after key release when enterprise config times out (local Whisper)", #3651 (request for a Ctrl+Shift+V paste hotkey), #3907 (transcripts kept in the clipboard re-enabled on every update), #3985 ".NET helper DLLs in %TEMP% are quarantined by antivirus" — [OpenWhispr Windows issues](https://github.com/OpenWhispr/openwhispr/issues?q=is%3Aissue+is%3Aopen+windows)
- OpenWhispr fixed issues: Smart App Control blocking native modules (#3422), a microphone held for over 1 s when the PowerShell default-mic lookup failed (#3098), AZERTY/AltGr shortcut capture, and Windows clock-drift activation retries (#3021) — [OpenWhispr CHANGELOG](https://github.com/OpenWhispr/openwhispr/blob/main/CHANGELOG.md)
- Whispering: v7.10.0 was superseded because Windows builds "may crash due to Vulkan/whisper-rs issues". v7.11.0 fixed Vulkan crashes on CPU-only systems (#840, #829) by shipping only Parakeet on Windows. v7.8.0 "Improved installer configuration to reduce false positives" (antivirus) — [Epicenter releases](https://github.com/EpicenterHQ/epicenter/releases)
- Buzz, Yap and OpenTypeless installers are unsigned and trigger SmartScreen ("More info → Run anyway") — [Buzz README](https://github.com/chidiwilliams/buzz/blob/main/README.md); [Yap README](https://github.com/nicremo/yap/blob/main/README.md); [OpenTypeless README](https://github.com/tover0314-w/opentypeless/blob/main/README.md)
- Vibe server v0.6.18 "fixes crashes on older Windows runtimes" and reports typed GPU errors — [Vibe releases](https://github.com/thewh1teagle/vibe/releases)
- A Hacker News commenter (via search summary) said many whisper "clones" run poorly, if at all, on Windows. This is anecdotal — [hn.nuxt.dev item 44942731](https://hn.nuxt.dev/item/44942731)

### Inferences
- The admin-app paste limit is a Windows UIPI restriction (a lower-integrity process cannot send input to an elevated one), so it likely affects every tool here, not just Handy. Only Handy documents it explicitly.
- For a stable Windows 11 setup, Parakeet on CPU avoids the Vulkan crash class that Handy and Whispering both hit.

### Gaps
- Only page 1 of each issue search was visible (25 of 39 for Handy, page 1 of 83 for OpenWhispr). Whispering-specific Windows issues in the Epicenter tracker were not searched.
- Marketing caveat: roundup sources found in search (AssemblyAI "best Wispr Flow alternatives", Aqua Voice "vs Resonant", openwhispr.com/dictation-software) are written by vendors with competing products and were not used as evidence — [AssemblyAI blog](https://www.assemblyai.com/blog/best-wispr-flow-alternatives); [OpenWhispr dictation-software page](https://openwhispr.com/dictation-software)
