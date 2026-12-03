# Piano Louvor JA (LouvorJA - PIANO)

LouvorJA - PIANO is a worship-service ("culto") management and projection app for Brazilian Seventh-day Adventist churches. It covers hymns, Bible, liturgy planning, announcements, media, timers and multi-screen output. It began as a feature fork of the Louvor JA app (louvorja/app) and is built by the Piano-Louvor-JA GitHub organisation, mainly the maintainer `ezequiasfonseca` with AI-agent-assisted workflow. The product exists as an Electron desktop app (Windows, macOS, Linux; Microsoft Store, Snap, Flatpak), a separate web app (app.pianolouvorja.com.br, currently a staging build marked noindex), an Android/APK companion, and "Palco" TV receivers (webOS, Tizen, Android TV, plus a Roku prototype). Licence: MIT (copyright LouvorJA and Piano Louvor JA); the app is free. Current release: v1.38.1 (2026-11-28); a v1.38.0-pr624 test build appeared 2026-12-01. The desktop repo has about 2,660 commits per the candidates list and a UI in 15 languages. The Hono/SQLite backend named in the hint is not in the desktop repo. It is inferred to be the separate API behind the web, community and sync features.

## Development history

Release dates come from GitHub releases. The 2026 cadence is very fast, so only key releases are listed.

| When | Version | What landed |
|---|---|---|
| 2026-08-07/08 | v1.16.0, v1.17.0 | Branding synced with web; multi-monitor selector in header (project/stop); UI zoom, player minimises instead of closing |
| 2026-08-28 | v1.22.1 | Multi-screen with mirrored and independent content (cable + Palco); playlists and collection playback |
| 2026-09-03 | v1.24.0 | Liturgy features; import of legacy LouvorJA data |
| 2026-09 | v1.25.0 to v1.27.0 | Custom collections ("coletâneas"), lyric editor, remote control, backup/restore, external players, PowerPoint, YouTube Premium |
| 2026-09-23 | v1.29.0 | Community: shared collections, ranking, offline operation |
| 2026-10-28 | v1.34.0 | Bible search accepts full references ("Gênesis 1:1-4, 6") |
| 2026-11-07 | v1.36.0 | Announcements module; auto-advancing image gallery; independent projection across many monitors/connections |
| 2026-11-13 | v1.37.0 | Phone remote for liturgy, hymns, Bible, announcements, playlists, Sabbath School, raffle; Palco page; smart Bible search |
| 2026-11-20 | v1.37.2 | YouTube search/download in the media centre; optional screen transitions; account deletion; blocking of community authors |
| 2026-11-26 | v1.38.0 | Libras (sign-language) avatar interpreter; LibreOffice slideshow mirroring; 15 UI languages; first-run district/church wizard |
| 2026-11-28 | v1.38.1 | Libras interpreter hidden when off; Sabbath School narration fixes |

## Features (current version)

- **Hymns and lyrics:** official LouvorJA hymnal and audio, with timed lyrics. Users build custom collections and a lyric editor with per-phrase timing (MM:SS.mmm). Local-first collections can be published to a Community tab.
- **Bible:** offline Bible store with updater, smart search (reference parsing, diacritic folding, AND-terms), configurable projected reference text, and Bible content included in backups.
- **Liturgy:** an order-of-service planner with duration estimates (end time optional), notes, auto-projection when items play, and sync between desktop and phone.
- **Announcements:** text with title and formatting, batch images, video, PowerPoint/PDF and web links. Lists can be reordered, duplicated and shown as an auto carousel.
- **Media centre:** YouTube search, paste and download (with ad blocking and caption handling), playlists, image, PDF, presentation and website players. PowerPoint and LibreOffice slideshows are mirrored to the audience screens.
- **Sabbath School:** official narration audio and video in 8 languages.
- **Utilities:** countdown, clock, timer (absolute-deadline based), prize draw/raffle with audio, drawing.
- **Output:** multi-monitor with mirrored or independent screens, optional transitions, TV "Palco" receivers, OBS and YouTube output panes, a return screen and a Libras avatar overlay.
- **Remote and sync:** phone remote control, shared monitors with the mobile app, Firebase login (Google), cloud sync, backup/restore, Sentry telemetry and diagnostics.
- **Platform polish:** EULA dialog, auto-update, 15 languages, dark ("Ethereal Lumens") and light ("Luminous Clarity") themes.

## Innovative ideas

1. **Palco: a self-hosted TV-receiver protocol over WebSocket.** The desktop app runs an HTTP+WS server per "slot" (ports 47080/47081, 47082/47083 and so on). Smart-TV receivers (webOS, Tizen, Android TV, Roku prototype) connect to `ws://ip:port/palco` and render projection, background, idle, timer, audio and video messages. A TV is therefore a wireless projector with no HDMI cable or Chromecast. AGENTS.md states explicitly that Chromecast does not exist in the project and that TV projection uses this own WS relay. Multiple slots allow several TVs with independent content. Evidence: `electron/palco-server.mjs`, `electron/palco/`, `roku-palco/`.
2. **Replay-state cache for late-joining screens.** The server keeps the last message of each type (`projection`, `timer`, `clock`, `idle`, `obs-secondary`) and replays it when a receiver reconnects. Idle and active primary content are mutually exclusive in the cache. A TV that sleeps or loses Wi-Fi therefore returns to the correct slide. A heartbeat and a "lost TV search" support this. Evidence: `electron/palco/replay-state.mjs` and `heartbeat.mjs`.
3. **LAN discovery and wake of TVs.** The app probes the private subnet only (10/8, 172.16/12, 192.168/16). LG TVs answer DIAL on port 1926. Android TV with the Palco app listens for a "wake" on port 7082, so the desktop can launch the receiver remotely. Public addresses are never scanned. Evidence: `electron/palco/palco-discovery.mjs`.
4. **Sign-language avatar interpreter (Libras).** Version 1.38.0 adds a 3D avatar (three.js) that signs each projected slide live, offline. The `.spack` v2 format stores signs as pose keyframes with a glossary and fingerspelling and no video. It works for any sign language locale (lsb, lse, asl and others). The user picks avatar, speed and subtitles, and the interpreter is hidden when disabled. This is rare in worship software, and the pack format is designed to be portable and open. Evidence: v1.38.0 notes, `src/modules/libras/sign-pack-v2.ts`.
5. **Local-first community with an outbox sync model.** Content is local-first. Writes go to an outbox (coalesced per `namespace::key`, flushed in batches without blocking local flow) and pull uses last-write-wins on `(client_uuid, updated_at_ms)`. Custom content ids are offset by +1,000,000 so one resolver serves official and custom media. Imports are idempotent by SHA-256 content hash. Users can publish collections, suggest lyric and timing corrections to official songs, rank, block authors and delete their account. Evidence: AGENTS.md rules 7-8, release notes 1.29-1.37.
6. **Multi-window host election.** Each Electron popup is a separate renderer, so shared state uses localStorage host election or main-process events. Projection can be mirrored or independent per monitor and per connection, including cable-connected screens and Palco TVs together, with monitor hot-plug handling. Evidence: AGENTS.md rule 3, v1.17.1 and v1.36.0 notes.
7. **Phone as full remote and shared monitor.** The mobile app controls liturgy, hymns, Bible, announcements, playlists, Sabbath School and the raffle. It can also use shared monitors, and the liturgy syncs back to the desktop. Evidence: v1.37.0 notes, `electron/remote-server.mjs`, `remote-tokens.mjs`.
8. **Liturgy as the spine.** Hymns, Bible, announcements, notes, images and video are all liturgy items. The planner estimates durations when no end time is set and auto-projects as items play. Items are sequenced by the church service, not only by song sets. Evidence: v1.24.1 and v1.37.0 notes.
9. **Denominational content integration.** Official Sabbath School narrations in 8 languages, a district/church onboarding wizard and a dedicated CPB channel. Hymnals and liturgy are modelled for one tradition. Evidence: v1.38.0 notes.
10. **Absolute-deadline timers and offline-first rules as engineering contracts.** Timers use `Date.now()` deadlines because rAF freezes in background windows. User data must survive reload and update, with save-reload tests. Evidence: AGENTS.md rules 1 and 4. The repo also has a clean-room network-blocking core (`PROVENANCE.md`) and a heavy review gauntlet with AI agents.

## Tech stack

**Confirmed (desktop repo):** Electron, Vue 3 (Composition API) with TypeScript, Vite, Pinia, Vue Router 5, Vue I18n, Vuetify 4 for components and Tailwind for layout, a custom design system, three.js (Libras avatar), `ws` (Palco and remote servers), Firebase, Sentry, electron-updater, `@cliqz/adblocker-electron` (YouTube), fflate/yazl/yauzl (archives), qrcode/jsqr (pairing), Vitest, Playwright, Stryker mutation testing, orval with an `openapi.json` (generated API client). Packaging: Microsoft Store, Snap, Flatpak, AppImage. Roku receiver in BrightScript (`roku-palco/`). Receivers are HTML/JS for webOS and Tizen and a native Android TV app. Fonts: Plus Jakarta Sans.

**Inferred:** the TypeScript + Hono + SQLite backend is a separate service providing the API (community, sync, accounts) and the web app. The web app is a separate repository with behavioural parity, not shared code. Most code is AI-agent-assisted given the AGENTS.md, CLAUDE.md and gauntlet files.

## Sources

- https://github.com/Piano-Louvor-JA/app (README, AGENTS.md, PROVENANCE.md, GAUNTLET-STATE-ROKU-PALCO.md, `electron/palco*`, `src/modules/libras`, package.json v1.38.1)
- https://github.com/Piano-Louvor-JA/app/releases (v1.16.0 to v1.38.1 notes)
- https://app.pianolouvorja.com.br (web build, staging, noindex)
- https://github.com/louvorja/app and https://app.louvorja.com.br (upstream app)
- https://snapcraft.io/louvorja-piano and https://apps.microsoft.com/detail/9N1WPDQKFLR9
- research/indie/_candidates.md and research/indie-presenters.md (starting leads)
