# Worship Q

Worship Q ("Every screen. In harmony.") is free, open-source (MIT) church lyrics and presentation software by GitHub user iphren (single maintainer, repo created 2026-10-10, 0 stars at time of research). It shows songs, Bible passages, slide decks, images, videos, YouTube and websites on a projector, with a subtitle overlay for OBS. Released builds are macOS 11+ (universal, signed and notarized) and Windows 10+ x64 (unsigned; SmartScreen warning). iPhone, iPad and Android apps are built from the same Tauri project but the download page lists only Mac and Windows. No ads, no subscription, no account. Current version 2.17.2 (2026-12-02); 35 releases since 0.2.0 (2026-10-26). The site is in English, Simplified and Traditional Chinese, and the product leans on Chinese-speaking, bilingual churches.

## Development history

Releases come from release-please (conventional commits) and the pace is very fast: 35 releases in about 5 weeks.

| When | Version | What landed |
|---|---|---|
| 2026-10-26 | 0.2.0 | First release: songs, backgrounds, clear screen, slideshow. |
| 2026-10-30/31 | 0.4.0, 0.5.0 | Phone remote: song search and run-sheet editing from a remote; live text. |
| 2026-11-02 | 1.0.0 | Phase 2: church server, sync, protocol version 2 (older desktops stop syncing until updated). |
| 2026-11-03 | 1.2.0 | Phase 3: church administration (admin web app, OIDC sign-in, device approval). |
| 2026-11-04 | 1.4.x | Song background becomes a workspace choice, not song data; Mac signing and notarization. |
| 2026-11-07 | 2.0.0 | Admin OBS monitor and outputs, devices grouped by workspace. |
| 2026-11-10 | 2.2.0 | Separate background for Bible passages. |
| 2026-11-14 | 2.4.0-2.6.0 | Websites and YouTube in the run sheet; service records (live audio recording, presentation log, local API); viewer "simple view". |
| 2026-11-17 | 2.8.0-2.9.0 | Pinned run-sheet items, swappable arrow keys, OBS scene thumbnails. |
| 2026-11-18 | 2.10.0 | Shared translation package and Language setting; gently moving default background. |
| 2026-11-21 | 2.11.0-2.13.0 | Live run sheet day chips; backgrounds from a song or the Bible. |
| 2026-11-22 | 2.14.0 | Control a presented YouTube video from desktop and phones. |
| 2026-11-28 | 2.16.0 | Church servers trust only named proxy hops (`WORSHIP_Q_PROXY_HOPS`). MCP endpoint implemented on a branch, unreleased at its writing. |
| 2026-11-30 | 2.17.0 | Change audio devices from the Present page; larger slide previews. |
| 2026-12-02 | 2.17.2 | Windows keyboard pass-through fix. |

## Features (current version)

- **Content:** songs as plain text, Bible passages with two versions side by side, slide decks (converted by a server), images, videos, YouTube links, websites. Backgrounds are image, video or a gently moving default, chosen separately for songs and Bible.
- **Planning:** dated run sheets on a calendar with configured meeting days; a live run sheet with day switch chips; pinned items; a New song button that writes a song and adds it in one step; typing a URL into search adds it as a website named after its page.
- **Lyrics:** blank-line blocks; N source lines (default 2) per slide piece, with a workspace override; automatic wrapping of long lines on the slideshow. No verse or chorus labels needed. Search handles both Chinese scripts, pinyin and pinyin initials.
- **Output:** slideshow window, plus browser slideshow and subtitle-overlay pages for OBS (localhost on the desktop, church server otherwise). OBS control (scenes, stream, record) from the desktop or a phone, with scene thumbnails and monitor.
- **Remote and multi-computer:** phone remote by QR scan (browser page or native app) that can move slides, edit the run sheet, add Bible passages and search songs; several computers show one presentation and another takes over if the presenting one fails.
- **Audio:** live audio relay and recording; choose input and output devices from the Present page; "service records" with a presentation log and a local API.
- **Church server (optional, Docker):** shared songs and media across workspaces, backups, Bible versions needing keys, admin web app, OIDC administrator sign-in, device approval, protocol-version negotiation, MCP endpoint.
- **Data safety:** `.worshipq` backup/restore, backup taken before joining a church, warning when the app is open twice, self-update never while the slideshow is open.
- **UI language:** English, Simplified and Traditional Chinese.

## Innovative ideas

**1. A "public server that keeps nothing" for solo users.** The desktop works with no account or network, but phone remotes, Bible lookups, slide-deck conversion, video checks, live audio and shared OBS controls would otherwise need a server. A project-run public server provides them for local-only computers; results are deleted once the app confirms receipt or after 24 hours, with no accounts, library or sync (docs/public-server-plan.md). A workspace joined to a church never uses it. This keeps the "free, nothing to set up" promise without the project holding data.

**2. Local-only to church-server as an optional upgrade, with one workspace model.** The same app is a solo tool, a one-projector tool or a networked multi-computer client. A workspace is the unit, a church instance holds many, and joining a church takes a pre-join backup. Songs are per workspace but a church version and a workspace version of the same song both survive: the workspace picks which to present per song, and "Delete our version" returns to the church's (decision D31-D32). Song backgrounds are a workspace setting, so choosing one never forks a shared song.

**3. Live state with coordinator and followers.** `packages/live-state` implements commands, start rules, expiry and a coordinator/follower model. Any operator device (desktop, or a phone app that pauses off-screen) can coordinate; the desktop serves LAN clients directly, and a relay carries remote commands. The architecture doc forbids silent fallback to a competing authority, and another computer can "carry on" from the same slide if the presenter fails. Failover is practical rather than leader-election.

**4. Pairing without typing server details.** Church onboarding is by link or QR (via `app.worship-q.com`, a thin link router that shows the destination domain before forwarding). Permanent devices use an OAuth device-authorization-style flow: the device shows a code and QR, an administrator signs in through the church's own OIDC provider and approves it into a workspace. Temporary phone remotes scan a rotating QR and an operator approves; an approval is remembered until revoked. Admins are an e-mail allowlist bound to the OIDC subject on first sign-in.

**5. Encrypted LAN without a CA.** Each workspace generates its own self-signed certificate (`rcgen`, `rustls`) for venue-network connections, found by mDNS. The requirements require LAN clients to be authenticated and encrypted so other devices on a shared venue network cannot send commands or pose as the coordinator.

**6. Run sheets edited by ChatGPT or Claude (MCP).** The church server gains an OAuth 2.1 / Streamable HTTP MCP endpoint behind the church's OIDC sign-in. The motivating case: paste a screenshot of the WhatsApp message with the week's songs. Tools include `match_songs` (a batch of titles, each exact, likely or none), `create_song`, `add_to_run_sheet`, and `copy_run_sheet_items` ("announcements like last week"). Access uses a separate MCP-user list with per-workspace reach and is read on every call. Implemented but unreleased as of 2026-11-28.

**7. Bilingual lyrics as a first-class case.** The formatter is language-agnostic: N consecutive source lines form one piece, so alternating English and Chinese lines show together with no language tagging. Pinyin and initials search suit Chinese hymn libraries. The subtitle output keeps source-line boundaries.

**8. Screenshots and docs generated from the code.** `apps/screenshots` runs the real front end in headless Chromium with a stand-in for the Tauri native side and public-domain hymn data, in all three languages, so site screenshots never go stale. The website also publishes every page as Markdown beside the HTML, plus `llms.txt` and `llms-full.txt` for AI discovery.

**9. Thin Rust core.** Rust handles only windows, files and fonts, the database, localhost pages, the keychain, venue connections and OBS. Everything else is TypeScript in packages that are unit-tested without the app, which is also what lets the phone and tablet apps reuse the same code.

**10. Protocol-versioned rollout.** Clients and servers negotiate a protocol version. Breaking changes (1.0.0 is protocol 2) put older desktops into an "update needed" banner and stop sync, with a documented upgrade order for servers.

## Tech stack

Confirmed:
- pnpm monorepo, Node 22, pnpm 9. Apps: `desktop`, `server`, `remote`, `output`, `admin`, `website`, `screenshots`, `router`.
- Desktop: Tauri 2 (Rust), React 19 + TypeScript, Vite, Tailwind 4. Tauri plugins for barcode-scanner, deep-link, dialog, process, updater. Rust crates include `rusqlite`, `axum` (WebSockets), `tokio-tungstenite`, `rustls`, `rcgen`, `mdns-sd`, `if-addrs`, `keyring`, `fontdb`/`ttf-parser`.
- Shared TS packages: protocol, lyrics, search, calendar, live-state, store (SQLite), session, renderer, sync, remote, phone, relay, i18n, audio, ui.
- Church server: Node/TypeScript, SQLite file, Docker, behind a reverse proxy. OIDC, MCP.
- Release-please, Vitest, GitHub Actions. Site on GitHub Pages.
- Mac signed and notarized with Developer ID; updater built in.

Inferred:
- The Axum server runs inside the desktop app to serve the localhost pages and LAN WebSocket; the church server's HTTP framework is probably Fastify, as the doc proposed.
- The renderer draws slides in a webview, with `packages/renderer` doing fitting and wrapping.

## Sources

- https://github.com/iphren/worship-q
- https://github.com/iphren/worship-q/releases
- https://github.com/iphren/worship-q/blob/main/README.md
- https://github.com/iphren/worship-q/blob/main/docs/worship-q-requirements-and-architecture.md
- https://github.com/iphren/worship-q/blob/main/docs/mcp-plan.md
- https://worship-q.com/
- https://worship-q.com/llms.txt
