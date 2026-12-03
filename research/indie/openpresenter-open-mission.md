# OpenPresenter (open-mission)

OpenPresenter ("OpenPresenter Minimal" is the current edition name) is a Portuguese-language (pt-BR) open-source projection program for churches and events, built by the GitHub organisation open-mission ("technology for the Kingdom of God"). It is a Rust server (Axum, WebSockets, SQLite) that serves a Svelte operator panel and browser-based output pages, wrapped as a desktop executable with a system-tray icon or run headless in Docker. Desktop builds exist for Windows x64, macOS (arm64, x64) and Linux x64; Docker images are `linux/amd64` and `linux/arm64`. Licence: GPL-3.0-only, free, with name and branding protected by `TRADEMARK.md`. The repository was created 2026-10-29; the current version is v0.6.4 (2026-11-17), the 16th tagged release in 19 days. At the last push (2026-11-18) the repository had 1 star, so there is no adoption evidence; `PRODUCT.md` itself records "no field metrics, testimonials or benchmarks".

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-10-28 | (pre-release) | Started as a native desktop app (Slint UI, vendored Material components); ADR 0004 replaced it the same day with Axum + Svelte so operation could be networked. |
| 2026-10-29 | 0.1.0 | Tray icon, embedded frontend, release matrix, `/public` and `/stage` outputs, Bible module, church logo, margins, timer. |
| 2026-10-30 | 0.2.0, 0.3.0, 0.3.1 | Mobile remote (`/remote`), Google Cast receiver, `/lower-third` output with transparency, auto-scaling text. |
| 2026-10-31 to 11-01 | 0.4.0 to 0.4.3 | Auto-updater from GitHub Releases, backup export/import, Harpa Cristã import, Schedule item type, audit logs, Stage 3-row layout. |
| 2026-11-05 | 0.4.4 | Teams module with visual rosters, offline API docs, CPU/RAM/GPU footer telemetry, local volunteer login with PIN. |
| 2026-11-06 | 0.5.0 | Audio linked to songs, waveform on stage, backup system, timer output to public. |
| 2026-11-07 | 0.5.1 | Full backup and installation migration (`.opbackup`). |
| 2026-11-08 | 0.6.0 | Headless server and Docker, multi-arch CI, folder creation and file-explorer view, hierarchical media tree; ESC no longer stops the stage timer. |
| 2026-11-14 | 0.6.1, 0.6.2 | Refactor of 14 UI modules into controller/sub-component form, light/dark themes, native `alert/confirm/prompt` removed, remote Bible flow Books > Chapters > Verses, haptics. |
| 2026-11-16 | 0.6.3 | Multi-network detection (LAN, Tailscale, external IP) with network chips and QR code in the share dialog. |
| 2026-11-17 | 0.6.4 | Atomic `/api/custom-items` endpoints fix lost "Outros" items; QR code uses the request Host and hides Docker bridge IPs. |

## Features (current version)

- **Services and setlists**: multiple setlists with drag-and-drop, grouping sections, pin/rename/duplicate; item types for song, Bible, image, image folder, video, audio, free text, announcement, Schedule (agenda) and timer; per-setlist default wallpaper (fill, fit, centre, tile).
- **Songs and lyrics**: SQLite FTS5 accent-insensitive catalogue search, tags, section parser for `## Refrão`/`## Verso 1` headings, Markdown/rich-text editor with alignment, linked audio per song, import from JSON/TXT/MD, offline install of the Harpa Cristã hymnal, online lyrics search (Holyrics, Vagalume) from the command palette.
- **Bible**: local `.sqlite` modules, several versions at once, exact search and a reference parser (typed passages resolve to verses).
- **Media and backgrounds**: app media tree plus mapped external folders (zero-copy), HTTP Range streaming for video and audio, independent player, CSS gradients, mesh gradients and animated CSS backgrounds (Aurora, Nebula, Cosmic Flow), imported images and videos.
- **Outputs**: `/public` (auto-scale text, safe-area margins, church logo in any corner, scripture reference footer, timer overlay, audio waveform), `/stage` (current/next slide, clock, timer, notices, idle mode, full-screen alert), `/lower-third` (four styles, transparent alpha for OBS/vMix), `/remote`, Google Cast.
- **Operator workflow**: decoupled select/present (`Enter` presents, `Esc` stops), `R`/`V`/`P` jump to chorus/verse/bridge, ordinal number keys, `.` blackout, `,` clear text, `/` wallpaper, Cmd/Ctrl+K command palette, context menus, "2 Toques" confirmation on destructive live actions.
- **Timer**: global countdown with last-minute alert, Overtime that counts negative in pulsing red, presets (5m, 10m, 15m, +1m, +5m), stage messages.
- **Teams and remote**: rosters, members, departments, schedule graph (`@xyflow/svelte`) and grid view, WhatsApp export; `/remote` PWA with local volunteer login, PINs and granular permissions.
- **System**: backup/restore `.opbackup`, auto-updater via GitHub Releases, audit logs, live connection list, hardware telemetry, offline Swagger/OpenAPI at `/docs` and `/swagger`, light/dark and shadcn base-colour/accent themes.

## Innovative ideas

- **One binary, every screen is a URL.** The Rust process is the only thing that "projects": the projector, stage monitor, OBS source, phone and TV are all plain browser clients of `/public`, `/stage`, `/lower-third`, `/remote` over one WebSocket `/ws` fed by a `tokio::sync::broadcast` channel. This replaced a native Slint UI on day one (ADR 0004) to make multi-display and distributed operation trivial. Evidence: ADR 0003/0004 and the `/ws` message type `WsMessage` in `op-core`.
- **Cast as a web receiver, not a video stream.** Instead of encoding the output to HLS, the app launches its own `/public` or `/stage` URL inside the Chromecast's embedded Chromium, which then joins `/ws` like any client. The ADR argues for sub-30 ms slide changes, a timer in step with the operator, vector-sharp text and zero encoding load on the operator's laptop; the Chromecast shows up in the operator's connection list as an ordinary client (ADR 0013, App ID `5CB45E5A` with fallback).
- **Zero-copy media.** Existing image and video folders are mapped through a native OS dialog and referenced in place rather than imported, with range-request streaming for playback. A "Pasta do App" tree sits beside the mapped folders, and real directories can be created on disk with path-traversal sanitisation. This is a stated product principle ("offline-first and zero-copy by default").
- **Headless church server.** The tray/windowing crates (`tao`, `muda`, `tray-icon`) sit behind an optional Cargo feature, so the same code runs as a tray app on a laptop or as a non-root Docker container on a mini-PC or VPS with `SIGTERM`-aware shutdown. CI builds amd64 and arm64 natively in parallel and publishes to Docker Hub and GHCR (cut from over 90 minutes under QEMU to about a minute, per the TODO log).
- **Network-aware sharing for church LANs.** Because the remote and outputs are URLs, the share dialog has to give a reachable one. The app classifies every interface as LAN (RFC 1918), Tailscale (100.64.0.0/10) or external, prefers the private LAN (avoiding failures from missing NAT loopback on church routers), lets the operator pick via chips, drops Docker bridge addresses and uses the request's Host header, then regenerates the QR code. Tailscale is positioned as a way to reach `/remote` from mobile data without opening router ports.
- **Volunteer roster as a node graph.** The Teams module models the service roster visually with Svelte Flow and a grid view, then exports to WhatsApp text. Together with local volunteer logins and PINs on the phone remote, it extends the tool from projection into "who serves when and who may operate", with permissions per volunteer.
- **Holyrics-style lyric sectioning and chorus keys.** Songs are plain text with `## Refrão`, `## Verso 1` headings, parsed into sections that the operator jumps to with `R`, `V`, `P` and numbers. The format is borrowed from a popular Brazilian program, which also lowers migration cost; online search of Holyrics and Vagalume feeds the same format.
- **Stage Overtime and message separation.** The stage timer runs from its own controls: `Esc` or "Stop presentation" clears the public screen but leaves the stage countdown alone (0.6.0 fix), and overtime keeps counting negative in pulsing red. Stage messages have their own control section and clear when the timer ends.
- **Quality gates written into the repo.** Each change ships with a dated `docs/specs` and `docs/plans` file, numbered ADRs, immutable additive SQLite migrations (13 by the product file) and an "Impeccable" UI audit score (24/40 raised to 38-40/40 on 14 modules), with `AGENTS.md` and `GEMINI.md` kept in sync. The development pace and file trail strongly suggest AI-assisted development; this is an inference, not stated.

## Tech stack

**Confirmed** (Cargo.toml, README, ADRs, PRODUCT.md):
- Rust 2024 edition, 1.95+; workspace `op-core` (pure domain: media, slides, timer, setlists, Bible, teams, `WsMessage`), `op-db` (rusqlite `bundled-full`, `rusqlite_migration`, WAL, FTS5, numbered migrations), `op-admin` (Axum 0.8 with WebSockets, Tokio, `tower-http`, REST, timer loop, static files).
- Frontend embedded with `rust-embed`: Svelte 5, TypeScript, Vite, Tailwind CSS 4, shadcn-svelte style components, `lucide-svelte`, Svelte Flow (`@xyflow/svelte`), `bun` or Node 20+ to build.
- Desktop shell: `tao`, `muda`, `tray-icon`, `open` behind the `tray` feature; `sysinfo` for network and telemetry; `reqwest` (rustls), `ring`, `zip`/`tar`/`flate2` for backup and updater.
- Docker multi-stage image (node:22-alpine, rust, debian bookworm-slim, non-root user), `docker-compose.yml`, port 18080, `OPENPRESENTER_DATA_DIR`, `OPENPRESENTER_HEADLESS`.
- Data folders: `~/.local/share/OpenPresenter`, `~/Library/Application Support/OpenPresenter`, `%LOCALAPPDATA%\OpenPresenter`.

**Inferred**:
- Output is DOM/CSS in a browser (no native renderer or GPU compositor), so frame accuracy and multi-monitor placement depend on the browser or Chromecast used.
- The tray app opens the operator panel in the default browser rather than a bundled webview (the shell crates are tray/menu only; no webview crate in the workspace).
- No sync service or cloud account exists; data lives in the local SQLite database.
- The README and `PRODUCT.md` disagree in places (README mentions four stage presets; PRODUCT.md says a single "Modern Grid Pro" preset with two layouts), a sign the docs lag the fast release pace.

## Sources

- https://github.com/open-mission/openpresenter
- https://github.com/open-mission/openpresenter/releases
- https://raw.githubusercontent.com/open-mission/openpresenter/main/README.md
- https://raw.githubusercontent.com/open-mission/openpresenter/main/PRODUCT.md
- https://raw.githubusercontent.com/open-mission/openpresenter/main/CHANGELOG.md
- https://raw.githubusercontent.com/open-mission/openpresenter/main/TODO.md
- https://raw.githubusercontent.com/open-mission/openpresenter/main/Cargo.toml
- https://github.com/open-mission/openpresenter/tree/main/docs/decisions (ADRs 0001, 0004, 0013, 0015)
- https://github.com/open-mission
