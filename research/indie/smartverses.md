# SmartVerses

SmartVerses is a closed-source, commercial desktop app for church media teams. It listens to the sermon, detects spoken Bible references and paraphrases, and builds and presents service slides. It is developed by Emmanuel Crown / RiseByte (the team behind FaithMedia.ai and LiveVerses.com, per the faith.tools listing; the site itself only credits "SmartVerses") and runs on macOS (Apple Silicon and Intel) and Windows 64-bit. There is no Linux build. It works either as a standalone presentation suite or as an add-on beside ProPresenter (native API connection) or EasyWorship (runs alongside). Pricing is freemium with yearly billing: Free ($0, 1 device), Standard ($12.60/mo billed yearly at $151.20, 2 devices), Pro ($27/mo billed yearly at $324, 3 devices) and Ultra ($89.10/mo, unlimited devices, marked "coming soon"). Plans are metered by "AI credits" and cloud transcription hours. The latest stable release is **v2.0.24 (15 Nov 2026)**. A beta, v2.0.30-38, dated 22 Nov 2026, is also listed. Site: <https://smartverses.app>. Researched 2026-12-03 from the public site only; the source is not public.

## Development history

Dates come from the site's "Previous versions" page. Release notes are not public, so the "what landed" column is partly inferred from news and docs.

| When | Version | What landed |
|---|---|---|
| 30 Aug 2026 | 2.0.15 | Oldest build still listed (141 MB macOS / 134 MB Windows). The "2.0" line implies a rewrite or earlier 1.x, which is not documented. |
| 31 Aug – 4 Sep 2026 | 2.0.16–2.0.17 | Installer grows to ~198 MB. Likely bundles local models or assets (inferred). |
| 4–5 Oct 2026 | 2.0.18–2.0.21 | Four builds in two days, around the MCP launch. Installer ~216 MB. |
| 3 Oct 2026 | (news) | "Introducing SmartVerses MCP" announced: external agents can control the app. |
| 17 Oct – 1 Nov 2026 | 2.0.22–2.0.23 | Installer ~218–262 MB. |
| 15 Nov 2026 | 2.0.24 | Current stable (264 MB macOS / 276 MB Windows). |
| 22 Nov 2026 | 2.0.30-38 (beta) | Early-access channel ahead of stable. |

The cadence is about one release every one to two weeks. The updater follows the stable channel, and beta users can opt in to early access.

## Features (current version)

**Listen (live intelligence)**
- Live transcription with four modes: cloud, local (offline models), browser and remote. Offline transcription is included on every plan, including Free.
- Detects Bible references, direct quotes and paraphrased passages with no reference spoken. Paraphrase detection is limited on Free and full on Standard and up.
- A confidence percentage is shown per candidate (e.g. "88%") and a human review queue sits before output. A dedicated "confidence screen" is marked coming soon.
- Optional auto-trigger sends a detected verse to ProPresenter as "Go Live" without an operator click.
- Key-point and quote extraction from the sermon, plus sermon summary, export, and automated visual recap slides and shareable graphics (Pro).

**Bible**
- Smart Bible Search. A typed reference such as "Romans 8:1-4" is parsed directly. A phrase such as "For God so loved" goes to AI search (OpenAI, Gemini or Groq) or text-based search.
- Multiple translations, plus a third-party translations page on the site.

**Create (slides and content)**
- A visual grid slide workspace. Slides use layouts of one to six lines and reusable templates. Lyrics, Bible verses, announcements, media, countdowns and event slides are all supported.
- Text import by paste or .txt, processed by regex, JavaScript snippets or an AI prompt per template.
- AI Slide Builder and AI slide designs/flyers, using Stable-Diffusion-style (SD) or HD images depending on plan.
- Global AI Assistant (chat drawer) can create slides and playlists, set timers, update the schedule, edit or proofread slides, and sees the current page, template, slides and schedule.
- Song/lyrics library, a media library (video, audio, pictures, backgrounds), and playlists/programs.
- Smart schedule importer. The timer can also read a schedule from an image using AI.

**Present and output**
- Standalone audience display, plus NDI output and a Web Output (browser source).
- Native ProPresenter integration over its API. Multiple ProPresenter instances are supported, with per-slide, per-item or per-template presentation activation and take-off click counts, stage-layout changes and timer sync with ProPresenter countdowns. A file-based fallback also exists: Go Live writes `prefix1.txt`, `prefix2.txt`… for ProPresenter Linked Text.
- Stage Assist timers: schedule table, countdown or countdown-to-time, auto-play, overrun, dynamic time adjustment, per-session automation (activate slide, change stage layout) and a remote-access URL.

**Collaborate, follow, record**
- LiveVerses: a phone companion web view where the congregation follows scripture, slides and sermon summaries.
- Live Forms: collect audience prayer requests or testimonies, moderate them and send selected entries live.
- Live Slides: a browser notepad served over WebSocket for remote or collaborative slide typing.
- Network Sync between instances in Off / Master / Slave / Peer modes (port 9877) for playlists and schedules.
- Smart Recorder: audio/video recording named from the service flow.

**Account and platform**
- Per-device licence limits, AI credits per week or month, and a "Partner Program".

## Innovative ideas

1. **Speech-to-scripture as the core workflow, with paraphrase matching.** Most worship software is operator-driven: someone types a reference and clicks. SmartVerses makes a live transcript the input. It finds explicit references ("turn to John 3:16") and also paraphrases where no reference is spoken, using AI search against the Bible text. Each candidate carries a confidence score (the site mock shows "88%") and goes through a review queue. A team can also auto-trigger Go Live. Evidence: homepage hero mock-up, features page, docs "SmartVerses – Bible Search & Transcription". The idea worth noting is a transcript → candidate → confidence → human gate → output pipeline instead of a manual lookup.

2. **Sidecar mode: augment the incumbent instead of replacing it.** The same app can be the whole presentation system or a layer on ProPresenter or EasyWorship. The ProPresenter bridge works in two ways: the API (activate presentations, take-off, stage layouts, timer sync, multiple instances) and a dumb-but-universal Linked Text file bridge that writes one `.txt` per line to a folder. The file bridge works with any software that can watch a text file. This removes the "rip and replace" adoption barrier, and the file output is a cheap integration contract. Evidence: about page, docs "Connect to ProPresenter" and "Advanced ProPresenter Integration".

3. **An MCP server so external agents operate the app.** SmartVerses MCP (announced 3 Oct 2026) exposes the app's tools to Codex, Claude Code, Grok Bot and other MCP-compatible agents. The marquee scenario is a scheduled agent that reads the week's service emails, then builds announcement slides with generated visuals, arranges lyrics for each song, imports sermon notes with referenced scripture, sets the schedule and assembles one playlist. The team then only validates it. The point is that the presenter app is treated as a tool surface for other agents, not only as an AI app itself. Evidence: the news post "Introducing SmartVerses MCP".

4. **In-app context-aware assistant with real actions.** The Global AI Assistant is a chat drawer that sees the current page, selected template, slides and schedule, and can mutate them: create playlists, set timers, edit or proofread slides, update the schedule. This is a second agent surface beside the external MCP one. A "proofread" pass marks corrections in green for 30 seconds. Evidence: docs "Global AI Assistant" and "AI Automation".

5. **Programmable import templates (regex, JS or AI per template).** Raw text becomes slides through a template that chooses a layout (1–6 lines) and a processor: a regex split, a user JavaScript snippet, or an AI prompt with a chosen provider and model. This makes ingest rules user-scriptable, and an AI step can sit in the same slot as a regex. Evidence: docs "Templates 101".

6. **Schedule-aware timers with automation hooks.** The service schedule is a first-class object that can be imported from JSON, from a photo of a printed schedule (AI), or from a network master. Each session can carry automations (activate a ProPresenter slide, switch the stage layout), and later sessions auto-adjust when one ends early or overruns. An AI step can also auto-attach slides to timer sessions. This connects time, content and output in one model. Evidence: docs "Stage Assist".

7. **Browser-edited live slides over WebSocket.** A remote person opens a URL on the LAN and types into a notepad. Blank lines split slides, and indentation makes title/sub-item slides. Every edit syncs live to the app and out to ProPresenter through the Linked Text files. This lets someone other than the operator feed lower-thirds or sermon points without any install. Evidence: docs "Live Slides".

8. **Master / Slave / Peer network sync for playlists and schedules.** Multiple instances on a LAN share state in a chosen topology (default port 9877), with schedule pulled "from master" for a second room or overflow. Evidence: docs "Network Sync".

9. **Crash-safe streaming recording.** Video is written to disk in 1-second chunks, WAV is flushed each second (about 1 second maximum loss), and MP3 is produced after the fact from WebM chunks. The docs claim "10+ hour" recordings and give ffmpeg repair commands. Audio capture is native Rust. Smart Recorder names clips from the service flow. Evidence: docs "Video & Audio Recording".

10. **Congregation companion plus audience-input loop.** LiveVerses puts scripture, slides and sermon summaries on phones, and Live Forms returns moderated audience input to the screen. This closes a loop that is normally one-way (projector to room). Evidence: homepage "Follow" section, pricing and feature lists.

11. **Credit-metered AI business model.** Cloud AI usage is sold as credits per week or month plus transcription hours, while offline transcription and basic detection stay free. This is a product-design decision, not a rendering feature, but it shapes the architecture: local models as the zero-marginal-cost default, cloud as the paid upgrade. Evidence: pricing page.

## Tech stack

**Confirmed** (from docs and site)
- Desktop app for macOS (arm64 and x64) and Windows 64-bit, with an auto-updater and stable/beta channels. Installers are 134–278 MB.
- Native Rust code for WAV audio recording ("Native Rust recording").
- Browser-side web tech used in the app: WebM/MediaRecorder-style video, with MP4 or WebM output. A WebSocket server runs inside the app (Live Slides), plus a sync server on port 9877.
- Cloud and local speech-to-text, and a browser transcription mode. AI providers: OpenAI, Gemini, Groq.
- NDI output, web output, ProPresenter network API, and ffmpeg conversions (MP3).
- Website: Next.js (the page source shows `__next_s`).
- MCP (Model Context Protocol) server.

**Inferred**
- Rust plus a web UI, most likely Tauri or similar (Rust recorder, web-style media APIs, sizes 130–280 MB). Electron cannot be excluded.
- Local Whisper-family models for offline transcription (the brief, the faith.tools listing and the Free-plan "offline transcription" claim point that way, but the site does not name the model).
- Accounts, licence and credit metering are server-side (login, dashboard, per-device limits).
- The Bible search index uses embeddings or an LLM for paraphrase matching. The mechanism is not disclosed.

## Sources

- Home: <https://smartverses.app>
- Features: <https://www.smartverses.app/features>
- Pricing: <https://www.smartverses.app/pricing>
- About: <https://www.smartverses.app/about>
- Docs / help guide: <https://www.smartverses.app/docs>
- Previous versions: <https://www.smartverses.app/download/previous-versions>
- News, "Introducing SmartVerses MCP" (3 Oct 2026): <https://www.smartverses.app/news/connect-your-chat-to-smart-agents>
- Sitemap and robots: <https://www.smartverses.app/sitemap.xml>
- Third-party listing (RiseByte attribution, via web search): faith.tools
- Starting context: [_candidates.md](/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md)
