# AnchorCast

AnchorCast is a free, MIT-licensed church presentation app built around live sermon listening: it transcribes the preacher, detects Bible references and quotations, and can put them on the projector. It also does songs, media, custom slides, timers, phone remote, NDI and sermon recording. It is an Electron app from Kaitam Technical LLC (the website says "Kaitam Technologies"). Installers exist for Windows and macOS (Apple Silicon and Intel), in Full (speech model bundled) and Light editions. **No Linux build is published**: `package.json` has a `build:linux` script, but the releases and website offer none. The current version is **1.9.0**, published on GitHub on 2026-12-01 (its changelog says "Released", while the bundled release note still says "Unreleased"). Remote control, NDI and AI transcription are locked until the free copy is registered by email.

## Development history

The repository starts on 2026-04-24 with "Initial working app" and had 309 commits when checked. Dates are GitHub release dates; changelog month headings do not always match them.

| When | Version | What landed |
|---|---|---|
| 2026-04-25 | 1.1.0 | Whisper/Deepgram transcription, verse detection with approval, songs, themes, slide editor, phone remote, NDI/MJPEG, timers |
| 2026-04-27 | 1.2.0 | Timer state moved to the main process, standalone Timer app, bundled Python and Whisper |
| 2026-05-27 | 1.3.0 | macOS support, auto-update, Full/Light installers |
| 2026-05-27 | 1.4.0 | Security hardening (API auth, hashed PINs, CSP, XSS and injection fixes) |
| 2026-07-15 | 1.5.0 | In-app, licence-aware Bible download |
| 2026-09-13 | 1.6.0 | Live transcript autosave and recovery |
| 2026-10-04 | 1.7.0 | Registration gating for remote, NDI and transcription |
| 2026-10-13 | 1.7.1 | Negative overtime timer, hide-on-projection, spoken-reference grammar, detection debug log |
| 2026-10-16 | 1.8.0 | MP3 sermon recorder with trim, intro/outro voiceovers; passage grouping; Auto scheduler rework |
| 2026-11-01 | 1.8.1 | Single newest-first detection timeline |
| 2026-12-01 | 1.9.0 | Bundled PDF.js import, presentation library persistence, registration and Mac Whisper setup fixes |

## Features (current version)

**Speech and scripture**
- Local faster-whisper, Deepgram streaming, or OpenAI transcription; optional Claude pass for detection
- Reference and quotation detection, confidence setting (60/75/85%), Manual or Auto presentation
- Detection review, taught phrases, per-speaker vocabulary and correction rules
- KJV bundled; other translations downloaded or imported; free-text context search

**Presentation**
- Song library with editor; imports from EasyWorship and ProPresenter files; Genius lyric search
- 1920×1080 slide editor, theme designer with per-category themes, PDF and PowerPoint import (static slides)
- Service schedule with drag and drop and auto-advance
- Preview and live output, logo, alerts, live captions, nursery alert

**Output and control**
- Projection window that survives projector disconnects; NDI (native addon) or MJPEG stream
- Web remote on the LAN with PIN roles and QR links
- Countdown/count-up timer, clock overlay, standalone Timer app

**After the service**
- Transcript history, AI sermon notes, archive search, analytics
- Replay timeline, clip generator, auto service builder, post-service report (listed in the 1.1.0 changelog; not tested here)
- MP3 recording, trimming, intro/outro with music and generated or imported narration
- Backup and restore; auto-update; a reduced Express web mode

## Innovative ideas

**1. Confidence and confirmation are separate gates.** A score alone never auto-projects: a detection must also be a confirmed reference, a supported quotation, or an operator-approved taught phrase. `detection-policy.js` calls the scores "heuristic match scores, not calibrated probabilities", requires runs of distinctive ordered words for quotations, and rejects evidence older than 20 seconds. Cards are green for confirmed and amber for "review first".

**2. A cautious, cancellable Auto scheduler.** `auto-scripture.js` lets a candidate settle for 650 ms, spaces live changes by 1.8 s, drops older speech when newer arrives, and rechecks everything at the commit point. A manual action invalidates all evidence heard before it, and switching modes never replays a backlog. This is a good pattern for any automation sharing a screen with a human operator.

**3. The model must quote its evidence.** The optional Claude pass (Haiku) must return an exact substring of the speech for each reference. The app discards items whose evidence is not found in the request or whose verse is not valid, and refuses truncated or ambiguous JSON rather than repairing it. The prompt also says speech is data, never instructions.

**4. Spoken-citation grammar that waits.** Chapter-only mentions set context without defaulting to verse 1, and unfinished numbers are held, then expire (15 to 45 s). It handles digit-by-digit numbers ("Psalm one one nine") and self-corrections ("Psalm 89, I mean verse 89"). Side references do not take over the main reading.

**5. A sermon-discussion model, not a hit list.** An announced reference, its quotation and later supporting phrases share one card and one Auto identity (`detection-groups.js`). A range such as Daniel 3:16–27 is one expandable passage; only its first verse is queued, and the app advances as the following verses are actually read. A real re-announcement starts a new group.

**6. Detection feeds back into the recogniser.** When a verse is confirmed, up to 12 of its words are injected into Whisper's `initial_prompt` for 30 seconds, alongside Bible book names, hotwords and the recent transcript. The reference itself is stripped first so Whisper cannot echo it and cause a false detection (`whisper_server.py`).

**7. Operator teaching and speaker memory.** From the review dialog the operator can "teach" a source phrase to map to a verse, which then works offline. `transcript-memory.js` keeps per-speaker profiles, vocabulary aliases and correction rules, with a learning queue the operator approves or rejects.

**8. Replayable detection diagnostics.** Each decision is logged with a reason code (held, stale, superseded, operator override) and can be exported. Repository scripts replay finalised transcripts offline. The log deliberately says "dispatched to live rendering; not a physical-screen acknowledgement".

**9. Capability-scoped remote roles.** The remote has admin, scripture, songs, media and monitor roles, each with its own PIN and an explicit capability list. QR links carry a role-bound session token (12 hours), so a volunteer gets only their part of the service.

**10. Sermon publishing built into the presenter.** The same app records the sermon MP3, trims it without altering the original, and joins reusable intro and closing voiceovers with background music. Narration is generated once through OpenAI (or imported) and reused offline, with a reminder to disclose AI-generated audio.

**11. Timer that runs into negative time.** After zero the countdown continues as -00:01, -00:02 with red blinking, and can be hidden from the projector without stopping. Timer state lives in the main process, so reopening a window does not reset it; it also ships as a separate shortcut or build.

**Weak spots worth noting:** NDI output works by polling `capturePage` on the projection window and resizing to 1080p, which is not a dedicated render path and needs the window open. `app.js` is about 13,400 lines and `main.js` about 9,300. The repository carries compiled NDI build output.

## Tech stack

**Confirmed**
- Electron 33, plain JavaScript and HTML renderer (no UI framework in dependencies), electron-builder and electron-updater
- Express 5 for the web mode; IPC and a local HTTP server for the remote
- Python sidecar running faster-whisper with VAD; bundled Python in installers
- Deepgram, OpenAI and Anthropic APIs as optional services, with user-supplied keys; Genius for lyrics
- C++ NDI 6 addon with MJPEG fallback; ffmpeg-static for audio; pdfjs-dist for PDF import
- JSON files for storage (`adaptive_schema.sql` documents a possible future SQL layout)
- PBKDF2-hashed remote PINs; a separate HTTPS registration service not included in the repository

**Inferred**
- Windows is the primary target (installer hooks, PowerPoint automation, committed Windows NDI binaries)
- Development appears AI-assisted and patch-driven (patch manifests, revision markers, bulk "Add files via upload" commits)
- Linux would need its own Python, NDI and packaging work

## Sources

- https://github.com/anchorcastapp-team/anchorcastapp (README, CHANGELOG.md, RELEASE_NOTE_v1.9.0.md, DISCLAIMER.md, package.json, source)
- https://github.com/anchorcastapp-team/anchorcastapp/releases
- https://www.anchorcastapp.com/
- https://www.anchorcastapp.com/pages/features.html
- https://www.anchorcastapp.com/pages/download.html
