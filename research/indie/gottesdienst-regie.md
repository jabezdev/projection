# GottesdienstRegie

GottesdienstRegie ("service direction") is a German desktop app for planning and running church services, built for one congregation, Philippusgemeinde (Ev. Freikirche) in Bielefeld, and published at `cmoere/GottesdienstRegie`. 422 of 425 commits are by `cmoere`. It is an Electron/React app; Windows is the primary target, and releases also ship macOS (x64/arm64 DMG and ZIP) and Linux (AppImage, deb) builds, plus a browser-only editor preview. The source is public but not open source: no licence file, and the README says "Alle Rechte vorbehalten". The terms describe it as a non-profit tool with no support entitlement; no price is charged, but login uses the congregation's accounts (Firebase). Current version: **0.99.25**, released 2026-11-30.

## Development history

About three months from first commit to 0.99.25, with about 160 tagged releases.

| When | Version | What landed |
|---|---|---|
| 2026-08-30 | 0.2.0 | First commit: updater and release notes |
| 2026-08-31 | 0.4.0 | Stable item/slide IDs, undo/redo, separate editor/preview/live state, ON AIR displays |
| 2026-09-02 | 0.10.0 | Production workspace, song editor, timeline |
| 2026-09-06 | 0.13–0.17 | Cloud media library, LiveQuiz with QR join |
| 2026-09-08/10 | 0.30–0.36 | Audio routing, LAN web control and personal monitors, shared church PCs, XP/badges |
| 2026-09-13/20 | 0.36.12–0.40 | Lyric scrolling, on-device song translation |
| 2026-09-24 | 0.46.0 | Browser editor preview (local storage only) |
| 2026-09-28 | 0.60–0.63 | Local AI assistant added, then removed as unreliable |
| 2026-09-30/10-04 | 0.69–0.75 | Firebase events and announcements, "now playing" designer, post-program room notice, test-mode watermark |
| 2026-10-15/24 | 0.83–0.89 | Spoken hall announcements, regional UI dialects, news/football/weather loop slides, DWD warnings |
| 2026-10-27 | 0.94.0 | PowerPoint original playback (Windows) |
| 2026-10-30/11-06 | 0.95–0.99 | 31 German regional variants, screen sharing, local AI slide drafts, spare-monitor failover |
| 2026-11-24/30 | 0.99.14–25 | Lighting-operator view, 300-shape library, public-transport departures, delay notice bar |

## Features (current version)

**Service flow and editing**
- Sections (pre-program, warm-up, service, post-program); pre and post are always loops
- Multi-slide items, drag and drop, undo/redo, change history with restore, crash-recovery checkpoints
- Canvas editor: layers, locking, 300 2D/3D shapes, gradients, QR codes
- Song editor with arrangement, key, chords, CCLI fields, bilingual slides
- Bible text from a public worker with fallback; on-screen Bible quick overlay (F9)

**Live output**
- Roles including MAIN, STAGE, LIVESTREAM, NOTES, LOBBY; display assignment, quick screens, transitions
- Separate editor, preview and `ON AIR` state; test mode; preflight checks
- Live drawing annotations, screen sharing from a paired device, spare-monitor switch for MAIN
- PowerPoint original playback (needs Windows and installed PowerPoint)

**Loop content**
- Events, announcements, room notices, news, football, weather, DWD warnings, transit departures, now playing, countdowns (60 presets), Screenquiz, advertising (files or VAST)

**Media and audio**
- Checksum-deduplicated media library, Unsplash, local image generation
- Background audio, internet radio, per-purpose output routing, ducking, Spotify track links

**Network**
- LAN web remote (next/back), read-only personal monitors, lighting-operator view, LiveQuiz

**Import and platform**
- PowerPoint, OneNote (.one/.onepkg), Keynote, song import
- 17 UI languages plus German regional variants, accessibility settings, in-app help, GitHub auto-update with rollback to the previous version

## Innovative ideas

**Lighting-operator view.** A fixed LAN address (`https://regie.local:43171/lichtoperator`) shows the live output large with the next four slides, and suggests stage-light colours taken from the dominant colours of the current and next frame, with hex values. Analysis runs on the viewing device (`shared/dominantFrameColors.ts`). Black, white and grey are excluded, and if nothing qualifies it says so rather than inventing a colour (0.99.14–0.99.17).

**Delay notice as an independent layer.** If the service starts late, MAIN shows a persistent bar with the confirmed new time or a polite generic apology, plus an optional reason from a bilingual catalogue. It updates without restarting video, music or tickers, holds the countdown until the new time, and disappears once service content goes out. Planned times are kept alongside effective ones (0.99.24–25).

**Protected post-program room notice.** Going to the post-program, even by clicking another item there, first shows a generated "please leave the room" slide listing room bookings in the next 61 minutes. It stays for at least 60 seconds, then the queued item takes over; emergency actions still work. With missing data it falls back to a plain notice instead of skipping.

**Calendar-driven visitor screens.** Events, rooms and announcements come from the congregation's own Firebase database, matched by stable keys. Changes are applied only at a safe slide change, the last valid snapshot is used offline, and technical problems appear only to the operator (0.69, 0.74).

**Scheduled spoken hall announcements.** During pre and post loops, approved public texts are read aloud at a set interval by bundled offline German voices, preceded by a gong, with music ducked and a small speaker icon on screen. It is off until explicitly enabled (0.83–0.92).

**Safety state around going live.** Test mode drives real outputs but watermarks every one, even while ON AIR. The start guard compares a canonical signature of output-relevant state, so reloaded but identical data does not block the start while real edits do (`src/liveStartGuard.ts`).

**Preflight that measures lyrics.** Before ON AIR, song text is measured with the actual font on a canvas and overflow or unloaded fonts are reported, never silently shrunk (`src/lyricPreflight.ts`). Preflight also checks audio routes and community data.

**Planned audio visible in the run order.** A blue speaker marker follows background audio across every item and slide it will span, and a red crossed speaker marks the stop cue, both computed from the section order (0.59, 0.61).

**Lyric scrolling.** MAIN can show the current lyric block with up to two dimmed upcoming blocks and animated movement, with a global default and a per-song override (`src/lyricScrolling.ts`).

**Frame-streaming web monitors.** Phones and tablets receive the actually rendered output as MJPEG over local HTTPS. Each viewer gets only the newest frame, so slow links never build a queue, and viewers share one capture per output (`electron/LiveImageStream.ts`). Annotation rights are a separate, revocable device permission.

**Spare-monitor failover.** While ON AIR the operator can move MAIN to a free monitor, and the last output slide or quick screen carries over (0.99.0).

**Cue-preserving PowerPoint.** In original mode, NEXT advances PowerPoint's own animation steps; at the end the flow continues to the next item. MAIN and the live preview receive the same frames from a native C# host (`build/powerpoint/`).

**Public-service loop slides.** Departures for the church's local stop in seven designs (including an LED dot matrix) distinguish scheduled, predicted and cancelled. News, football, weather and official DWD warnings share one prepared data snapshot, and warnings stay out of service content.

**On-device AI with explicit acceptance.** Song translation (Opus-MT), slide drafts from topic and bullet points, and image motifs run locally after a model download. Model packs are pinned by revision, size and SHA-256, and drafts are inserted only on confirmation, as one undo step. A chat assistant with validated, atomic actions shipped in 0.60 and was removed in 0.63 for unreliability.

**German dialect interface.** The operator UI, help and release notes can be shown in 31 regional German variants. Audience slides and stored content are left unchanged.

**Smaller items.** Optional XP and badges for operators; media cloud stored in a GitHub repository with a raw-file read-only fallback (`electron/storage/GitHubStorageProvider.ts`); release notes that state what was not verified (e.g. no second device tested on the hall network).

## Tech stack

**Confirmed**
- TypeScript, Electron 45, React 19, Vite 7, Zustand, dnd-kit, electron-builder, electron-updater
- Firebase (auth, Realtime Database); GitHub Releases for updates, GitHub repository for cloud media
- `@huggingface/transformers` (Opus-MT translation; Qwen3-4B and Qwen2.5-1.5B ONNX for slide text); stable-diffusion.cpp with SDXL-Lightning GGUF (Vulkan or CPU)
- Speech: MaryTTS with a private Temurin 17 runtime, Piper on a bundled Python, optional eSpeak NG
- C# PowerPoint host; C++ capture and GPU-transfer probes under `scripts/`
- Rust helper for OneNote/Keynote import (`build/document-import`, `onenote_parser`)
- `@homebridge/ciao` (mDNS), `selfsigned` (local TLS), `sharp`, `jszip`, `qrcode`
- Vitest, Playwright, many per-version `check-version*.cjs` release gates; GitHub Actions builds

**Inferred**
- Heavily AI-agent-assisted: release pace, and plan/spec/evidence files under `docs/superpowers/`
- Effectively single-congregation: hard-wired Firebase project, Bielefeld transit stop, congregation colours and login. Another church would need to fork and reconfigure, which the licence does not grant
- macOS and Linux builds likely get far less real use than Windows

## Sources

- https://github.com/cmoere/GottesdienstRegie (README, `package.json`, `RELEASE_NOTES.md`, `CHANGELOG.md`, source tree)
- https://github.com/cmoere/GottesdienstRegie/releases
- https://cmoere.github.io/GottesdienstRegie/editor/
- `public/terms/index.html` and `build/speech/NOTICE.md` in the repository

Researched 2026-12-03 from the repository and release notes. The app was not run, so features are as the project describes them, with only a few checked in source.
