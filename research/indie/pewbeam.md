# Pewbeam

Pewbeam is a closed-source, subscription desktop "presentation agent for churches". It listens to a live sermon or sung worship through a microphone, transcribes it, and puts the right Bible verse, song lyric, slide or sermon excerpt on screen. It was built by Dára Sobaloju, a Nigerian design engineer and founder, with the first live test at CCI Global in Ibadan in October 2025. It runs on Windows (x64 and ARM) and macOS (Apple Silicon and Intel). A companion mobile app, Pewnote (iOS, v3.0.5 on the download page), and a browser-based Slides product sit alongside it. Pricing is freemium SaaS:

| Plan | Price | Includes |
|---|---|---|
| Explorer | $0 | 60 transcription minutes one-time, watermark, up to 2 outputs, 1 device, 70 one-time AI credits |
| Plus | $12/mo, billed $144/yr | Unlimited transcription, AI slides, offline mode, no watermark, 4 outputs, 200 AI credits/mo |
| Core | $25/mo, billed $300/yr | 3 devices, 6 outputs, all languages, live-band song following, Pewnote access for members |

Older articles quote $14 and $30 per month. Naira pricing exists for Nigerian churches. The latest version is **3.0.5 (3 Dec 2026)**. The site claims "media teams in 30+ countries".

## Development history

| When | Version | What landed |
|---|---|---|
| Aug 2025 | – | Founder (a product designer, not a software engineer by background) announces the idea on Twitter. |
| Oct 2025 | – | First live test at CCI Global, Ibadan, then more Ibadan churches. |
| 20 Mar 2026 | 1.x | Public download on Windows; macOS followed within days. Scripture detection, theme designer, NDI/HDMI output, "offline-first" pitch. Slides promised "next month". |
| 29 Aug 2026 | 2.4.1 | Auto-updates; LIVE master override and CLEAR; L/C/B shortcuts; detection of Windows mic "enhancements" that silence input. |
| 1–12 Sep 2026 | 2.4.2 – 2.4.5 | Faster slides, audio controls, motion backgrounds, slide-following. |
| 4 Oct 2026 | 2.6.14 | Spoken verse ranges, voice navigation ("go to verse nine"). |
| 25 Oct 2026 | 2.6.19 | Excerpts: sermon pull-quotes designed as slides live. |
| 6–18 Nov 2026 | 2.7.0 – 2.8.2 | Songs module, German and Swahili, Google sign-in, fewer wrong verses. |
| 23 Nov 2026 | 2.8.3 | Songs that follow a live band; song identified online while sung. |
| 28 Nov 2026 | 3.0.1 – 3.0.2 | Guided tours; stage timer with run order and transparent NDI mode. |
| 29–30 Nov 2026 | 3.0.3 – 3.0.4 | Portuguese and Russian; "Follow the service" slide advance. |
| 3 Dec 2026 | 3.0.5 | Outputs 2–4 update in lockstep with the main output; lighter rendering. |

## Features (current version)

- **Transcription:** Deepgram Nova-3 in the cloud (default, all plans). Offline uses MLX-Whisper Large V3 Turbo, which needs Apple Silicon and a paid plan. Per the docs, Windows and Intel Macs only get online mode.
- **Verse detection:**
  - Direct references ("Romans chapter 8 verse 28") are matched by pattern, and detections show a confidence score.
  - Paraphrases and unnamed quotes are matched by semantic search over embeddings with FAISS, across 31,000+ verses.
  - Spoken verse ranges are supported, along with mid-sentence voice commands.
  - Languages include English, German, Swahili, Portuguese and Russian, each with its own local numbering (Russian Synodal Psalms, for example).
- **Operator UI:** Six panels (Live Transcript, Preview, Live Output, Queue, Scripture Search, AI Detections). Auto and Manual display modes. Keys: L live, C clear, B blackout.
- **Songs:** Import from SongBeamer, OpenSong, ProPresenter and EasyWorship, plus online lookup. It follows the singers by ear and advances lyrics.
- **Slides:** Browser-based design, PowerPoint/PDF import (with speaker notes), AI-generated decks from an outline, and custom canvas sizes. The live-output deck follows the sermon.
- **Excerpts:** AI-suggested "best lines" of the sermon, sent as branded slides.
- **Stage timer:** Named timers on a run order (importable from a photo, PDF or text), which steps aside when content goes live.
- **Announcements and alerts:** Scrolling or looping alerts, targeted to specific accounts or screens.
- **Themes:** Theme Designer with shapes, motion backgrounds (gradient, flow, wave, aurora, GPU-drawn), justified text, and import/export.
- **Output:** NDI (multiple, independent senders with alpha for keying), HDMI to projectors, up to 6 outputs, and a Live view that mirrors every output.
- **Remote control:** An HTTP API and OSC, with URLs shown in the Broadcast panel. The docs admit some navigation commands are still being wired up.
- **Sermon notes and Pewnote:** Notes generated from one or many transcripts, transcript history and export. Pewnote offers member notes, devotionals (3, 5 or 7 day), quizzes and an AI chat.

## Innovative ideas

1. **The sermon is the controller.** There are no cue lists or "next slide" presses. The app hears a reference or a paraphrase and stages the verse. A confidence badge and an approval path keep the operator in control. This inverts the usual model, where operators look up and fire items by hand. Evidence: docs "How Pewbeam works" and the confidence indicators.
2. **Two-tier detection.** Deterministic pattern parsing handles explicit references almost instantly. An embedding index (FAISS) handles paraphrase and unnamed quotes "within a few moments". Each language also has its own spoken-number grammar. Changelog fixes show the context handling, such as "Chapter 13, verse 4" straight after Psalm 23, and a verse read a minute ago not returning uninvited.
3. **Stage, don't fire.** Detections land in an "AI Detections" panel and go to Preview, then Live. A Go Live toggle and Auto/Manual mode set how much the operator trusts the AI. This is the preview/live pattern from video switchers, applied to scripture.
4. **Follow the service.** Slides carry titles, points and speaker notes. The app moves to the next slide when it hears that slide's point, never more than one ahead and only while slides are live. If the slide is not live it only suggests. Taking over manually disables it for the rest of the service. A heading read aloud word for word also advances. Evidence: 3.0.4.
5. **Songs followed by ear.** It recognises the song as the congregation sings, finds it online if it is not in the library, and advances lyrics line by line. The Core plan adds band-aware handling: it keeps its place when a line repeats across verses, repairs words the band drowns out, and waits until someone actually speaks. Evidence: 2.8.3.
6. **Excerpts.** The app picks the preacher's repeated, contrasted or paused-on lines (up to five), explains why on each card, and lays them out in the church's brand or one generated from a flyer. Scripture always pre-empts an excerpt on screen. Excerpts can go to chosen outputs only (a lobby screen, say). Privacy is explicit: nothing leaves the computer unless the operator clicks. Evidence: 2.6.19.
7. **Output-as-channel model.** Outputs are named logical channels (Center Wall, Livestream alpha, Screen 3 to 5), each with its own settings. NDI senders are independent so a slow receiver cannot stall the projector. Projector hot-unplug hides the output instead of jumping to the laptop screen, then restores it and remembers which display each output belongs to. A transparent mode is built for vMix/OBS keying. Evidence: 3.0.5 and 3.0.2.
8. **Timer that yields to the Word.** The stage timer slides to a corner when scripture, a song or a slide goes live, and a screen can be set to timer-only for a stage monitor. A small idea, but it shows the "Scripture comes first" priority model. Evidence: 3.0.2.
9. **Offline mode as a paid local-AI tier.** Whisper runs locally on Apple Silicon (MLX), and verse search is local. This is a differentiator against cloud-only AI tools. The limit is that the offline path is Mac-only today.
10. **Operator-safety details.** Detecting mics silenced by Windows audio "enhancements" with a one-click fix, a 20-second mic test, a connection-health indicator, a grace period if a renewal fails, and a pre-renewal charge confirmation. These are ops lessons from live services.
11. **Product family and channel.** Pewbeam, Songs, Slides, Timer and Pewnote share one account. Members get sermon notes and quizzes after the service ("one message, from the service to the week ahead"). It also sells through roster, gift and referral ("Earn") programmes.

## Tech stack

**Confirmed (from docs and changelog):**
- Desktop app for Windows and macOS with its own installer and auto-update.
- Deepgram Nova-3 (cloud STT); MLX-Whisper Large V3 Turbo (local STT, macOS Apple Silicon).
- An "embedding server" started on first launch, FAISS vector search, and downloadable resource packs with Bible translations (some free, some paid).
- NDI, HDMI/multi-display, OSC and an HTTP API.
- GPU-drawn motion backgrounds. Slides can be authored in the browser. Account sign-in includes Google.

**Inferred:**
- A cross-platform web-tech shell (likely Electron) with a local Python sidecar for embeddings and STT. This is inferred from the "embedding server", MLX, FAISS and the Windows/Mac installers, and is not stated.
- The NDI SDK is used for output (a native module). Rendering is per-output offscreen, per the "hidden copy of the main screen" removal in 3.0.5.
- The backend is a hosted service for accounts, billing (Naira and USD), AI credits and slide generation, with LLM calls for excerpts and slides.
- Source is closed. No public repository was found.

## Sources

- https://pewbeam.com
- https://pewbeam.com/docs
- https://pewbeam.com/changelog
- https://pewbeam.com/pricing
- https://pewbeam.com/download
- https://pewbeam.com/blog/pewbeam-launch
- https://pewbeam.com/sitemap.xml
- Third-party coverage: africaisbuilding.com and technext24.com (founder, product overview), via web search summary
