# GospelPresenter

Gospel Presenter is a free, open-source (AGPL-3.0), deliberately simple church presentation app by Lars Arvidsson (`larsabrasha`), with a Swedish and English UI. It shows songs, Bible text, pictures, video, audio and slideshows, and also plans the church calendar. It runs in a browser, as an Electron desktop app (macOS, Windows, Linux), as a Docker or Cloudflare server, and as a Capacitor phone app (iOS only so far). The current version is **2.0.0-beta.5** (tag dated 2026-11-29). The hosted instance at app.gospelpresenter.com is for invited churches. The GitHub releases API returned no published releases when checked, and the repository had 1 star.

## Development history

Dates are from git tags and commits. The repository has about 990 commits.

| When | Version | What landed |
|---|---|---|
| 2025-09-20 | first commit | Spike of the original C# app (Blazor, later with PostgreSQL) |
| 2026-03 to 05 | 1.x work | Bible text, overlays, MCP server, PowerPoint import via Gotenberg |
| 2026-08-29 | v0.0.2 | Early tagged 1.x releases, including the desktop build |
| 2026-09-05 / 13 | v0.1.0 / v0.2.0 | 1.x iterations (Blazor Server, Electron.NET, offline sync) |
| 2026-10-26 | v1-final | C# app frozen; local-first TypeScript rewrite starts (ADR 0007) |
| 2026-10-28 to 31 | 2.0 build-up | PDF slide decks, templates, CCLI report, ProPresenter import, multi-organisation |
| 2026-11-13 to 22 | native experiment | Rust core with SwiftUI, WinUI and TUI shells, then abandoned (ADR 0008) |
| 2026-11-20 | | PowerPoint drawn click by click with DeckCraft |
| 2026-11-25 / 26 | | MCP experiment; Blue theme; OAuth for MCP |
| 2026-11-26 | v2.0.0-beta.1 to beta.4 | Desktop packages and Docker image release pipelines |
| 2026-11-28 to 29 | v2.0.0-beta.5 | Church calendar and event planning; beta.5 tag |
| 2026-11-30 | | Week room view and room rentals (experiment) |

## Features (current version)

**Content**
- Song library with parts, labels, arrangements, version history, ranked search, trash, and ProPresenter 7 `.pro` import (text and metadata only).
- Song materials: sheet music PDFs, recordings and links (Spotify, YouTube and others).
- Bibles uploaded by the church (USX/DBL zip or USFM), with reference search.
- Pictures, video, audio, and slideshows (PDF; `.pptx` on the desktop host), plus a free-form slide and overlay editor for text, pictures and shapes.
- Themes: built-ins Dark, Light and Blue, plus custom ones with automatic text shrinking.

**Service building**
- Running order with programme points that show nothing, comments, templates, drag and drop, printing, command palette.
- Calendar: events, free-form "who does what" fields, event templates, spreadsheet import, week view by room, room rentals (experiment).

**Live**
- Multiple outputs (one switch per display), paired TV/browser screens, public follow-along pages, remote control.
- Black screen, overlays, next-slide preselection from the keyboard, clicker keys, media controls on the live picture.
- Automatic CCLI usage log and report.

**Platform**
- Local-first with sync; Google or passkey sign-in (no passwords); roles; multiple organisations.
- In-app bug reports with a reply thread; nightly backups on server installs.
- Not present: stage display (removed 2026-11-01), video theme backgrounds, NDI or livestream output (none found in docs).

## Innovative ideas

**1. The presentation is what shows at an event.** Planning (the church's shared rota spreadsheet) and presenting live in one app: a dated presentation always has an event, which owns date, time and place. The event page edits the same running order as the presentation. Role cells are free text or a link to a member, because the real spreadsheet held couples, initials, "Per A??" and "-----" (`docs/planning.md`).

**2. Room calendar and rentals inside a presenter.** A week view colours events by room, rings double bookings in red, and books a tapped free hour. Rentals record a renter and contact, and only admins can edit them (`docs/planning.md`).

**3. Local-first with named mutations.** Every client reads its own SQLite; writes are named mutations run optimistically and then replayed on the server with permission checks. Pulls are cursored by sequence numbers, not timestamps. The author built their own Replicache-style engine, and the same core runs in browser, Electron, Node and Cloudflare (ADR 0007).

**4. One Durable Object per church.** In the cloud, each organisation's data and live state live in one Durable Object with its own SQLite, with accounts in D1 and media in R2, designed to fit the free tier (README, `docs/cloudflare.md`). The same code self-hosts as one container with a SQLite file per organisation.

**5. Large immutable data stays out of the sync log.** A Bible is one row plus a content-hashed text blob (about 5 MB) fetched like a file; syncing 31,000 verses as changes was rejected. Media is likewise SHA-256 named, can be imported offline, and uploads before the dependent mutation is pushed (`docs/bibles-and-themes.md`, `docs/media-and-files.md`).

**6. Only the live pointer travels.** Output is a pure function of local content plus the pointer (BroadcastChannel, WebSocket, SSE), so edits made while live show without extra work. Every presenting window owns its session; controllers send absolute commands that are forwarded and never queued, and a dropped presenter freezes outputs on the last slide (`docs/live.md`).

**7. Zero-install screens with tiered trust.** A TV opens `/display` and pairs by four-digit code or QR, with no account; saved screens auto-reconnect with a 15 s grace for Wi-Fi blinks. Public `/watch` receives slides as data (never HTML), and the server serves a picture only while it is on that output (`docs/live.md`).

**8. Browser-native multi-display and audio handover.** Chrome's Window Management API lists screens by name; `setSinkId` routes sound to AirPlay or HDMI. The first output window owns audio and video playback and hands it over, with position, when it closes. Follower screens correct drift by playing up to 5% faster or slower, and seek only beyond 0.3 s (`docs/live.md`).

**9. Outputs come on by themselves.** On the desktop app, outputs switch on when a presentation starts or a display is plugged in, each as it was last left by hand, remembered by display name (`apps/web/src/live/autoOutputs.ts`).

**10. Overlay rules as one pure function.** An item can carry an overlay that goes on and off with it; a manual toggle lasts until the item changes; black clears it. The overlay travels in the same message as the slide (`applyLiveChange`, `docs/live.md`).

**11. Calm operator interaction.** Before going live, clicking a slide only outlines it, so someone can browse and point. While live, arrows or a number preselect a slide (blue) and Enter shows it. A clicker or mouse click shows immediately. Each window keeps its own selection, only one presentation can be live per device, and the on-screen item cannot be deleted (`docs/layout-2-0.md`).

**12. Command palette that can go straight to screen.** ⌘K/Ctrl+K searches songs (by title, line or author), presentations, commands and settings, with a preview pane. Inside a presentation ⌘↵ adds a song after the current item and, while live, shows it at once, for a song requested on the spot (`docs/look.md`).

**13. Phone as a full operator surface.** There is no separate editor or stage mode: one presentation view serves before and during the service. On a phone, items are collapsible rows that follow the shown part unless the user is browsing elsewhere, with a "go to what is shown" button (`docs/layout-2-0.md`).

**14. PowerPoint builds as pictures, no Office needed.** A Rust helper using DeckCraft renders every slide at every build click to JPEG, so all clients show animations' click steps without PowerPoint or LibreOffice; the PDF route remains. A planned second step is per-shape layers moved by CSS or Core Animation (`docs/powerpoint-deckcraft.md`; only fixtures and a few decks tested).

**15. LAN options for offline churches.** The desktop host serves only localhost until a switch allows devices; it can generate its own TLS certificate so tablets get OPFS and a service worker that starts the app with the host gone. Over plain HTTP it degrades to an in-memory database with a pure-JS SHA-256 (`docs/lan-https-and-addresses.md`).

**16. MCP with real authorisation (experiment).** AI assistants can read an organisation and build running orders through `/api/mcp`, gated per person by a superadmin, acting with the user's current role, with API keys or OAuth 2.1 for claude.ai connectors (`docs/mcp.md`).

**17. Privacy-aware bug reports.** A report carries state, an optional screenshot and the last 60 UI steps (never typed text or content), all previewable before sending, followed by a chat thread with the developer (`docs/bug-reports.md`).

**18. Engineering guardrails for agent-written code.** Tests enforce file length limits, no duplicated 8-line blocks, import boundaries, and that every documented e2e scenario ("a Sunday") exists. Performance specs measure real flows with 3,000 songs and a full Bible (`packages/architecture`, `docs/scenarios.md`, `docs/performance.md`).

**19. Documented dead end: native shells.** Nine days of a shared Rust core with SwiftUI, WinUI and TUI shells showed the core worked but GUI cost repeats per platform, so the author returned to one React GUI (`adr/0008-one-gui-core-back-in-typescript.md`).

## Tech stack

**Confirmed** (manifests, ADRs, docs)
- TypeScript monorepo (pnpm, turbo); React 19, Vite 8, Tailwind 4.
- Hono on Node (better-sqlite3, `ws`) and Cloudflare Workers (Durable Objects, D1, R2); Drizzle, Zod.
- Browser storage: wa-sqlite on OPFS in a worker.
- Electron 45 with electron-builder; Capacitor 8 (iOS shell).
- pdf.js, mediabunny, jsquash (wasm image codecs), react-moveable, uqr.
- Rust `crates/gp-pptx` using DeckCraft from a pinned git commit.
- Vitest, Playwright, oxlint, knip.

**Inferred**
- Slides are drawn with DOM/CSS (`SlideView`, `FittedText`), not a canvas or GPU renderer of its own.
- Much of the code is written with AI agents (AGENTS.md, CLAUDE.md, co-author trailers).

## Caveats

- Beta: the project's own notes say a code and security review is still needed before churches move to 2.0, and several paths are untested on real hardware (Safari, iPad, multi-screen Chrome) (`docs/not-done-yet.md`, `docs/live.md`).
- Desktop packages are unsigned or ad-hoc signed.
- The website FAQ says self-hosting "comes later", while the README already documents it.

## Sources

- https://github.com/larsabrasha/GospelPresenter (README, AGENTS.md, TODO.md, `docs/`, `adr/`, `spec/`, tags, commit log)
- https://gospelpresenter.com
- https://api.github.com/repos/larsabrasha/GospelPresenter/releases
- https://github.com/storytold/deckcraft (as referenced by the project)
