# BibleTime (anthonycifuentes) — `bibletime-presenter`

BibleTime is a free, local-first church presentation app by Anthony Cifuentes (GitHub `anthonycifuentes/bibletime`) covering Bible verses, songs, sermon/notes slides, images, video and YouTube on a projector, with a separate operator console. It runs as a web app (https://bibletime-app.vercel.app, installable as a PWA) and as an Electron desktop app for macOS (arm64/x64), Windows (x64) and Linux (x86_64 AppImage). Licence: MIT for the source; bundled fonts and the Reina-Valera 1960 text are *not* MIT (RVR1960 is © Sociedades Bíblicas Unidas). Price: free, no account or subscription. Latest release is **v0.1.1 (2026-08-09)**; `main` continued to 2026-08-25 (about 45 commits, roughly 4 weeks of history). Builds are unsigned (macOS ad-hoc sealed). Not to be confused with the SWORD-based BibleTime study app. Note: commit trailers show it was largely written with AI coding assistants (Claude), driven by OpenSpec change proposals.

## Development history

| When | Version | What landed |
| --- | --- | --- |
| 2026-07-28 | – | Initial commit; screaming-architecture modules, Electron shell, offline RVR1960 reader as a four-column console |
| 2026-08-01 | – | Presentation console, template builder, settings; Bible version download |
| 2026-08-02 | – | Nitro preset so Vercel deploys the SSR server |
| 2026-08-08 | – | Songs, Media, Notes tabs; desktop packaging with icon; project autosave; overflow action rail |
| 2026-08-09 | v0.1.0 | First open-source release: CI, repo rulesets, `pnpm ship` auto-merge flow, OS-detecting landing page, Bible data docs |
| 2026-08-09 | v0.1.1 | macOS bundle sealing, in-app update check, Media tab in web build + YouTube slides, vitest harness |
| 2026-08-09 | (main) | `/slideshow` presenter view with speaker notes, timer, filmstrip; output opens as a chrome-less popup |
| 2026-08-25 | (main) | Output stays fullscreen across sends; compact console density; bundled Bible catalog fallback; 96px default template text |
| — | (unfinished) | Per-slide style override (25/34 tasks) committed as WIP |

## Features (current version)

- **Bible:** browse book → chapter → verse or jump by reference; RVR1960 bundled; 26 more translations (7 English, 12 Spanish, 7 Portuguese) downloadable for offline use; bundled catalog fallback if the remote list fails.
- **Songs:** stored repertoire as one OpenLyrics-aligned JSON file per song; full-screen lyrics editor where blank lines define slide boundaries; LRCLIB web import; labeled sections; next-slide preview.
- **Media:** registered root folders browsed in place (referenced, not copied); images, video, PDFs, PowerPoint and Google Slides normalized to page images (desktop); YouTube slides; Media tab also works in the web build.
- **Notes:** text written in the moment (sermon notes, announcements); one note = one slide.
- **Templates:** typography, gradients (gradient generator), animated backgrounds (Aurora, Beams, Dark Veil, Dither, Grainient, Silk, Waves, Soft Aurora via WebGL), text entrance animations, FeralUI-style CSS backgrounds, per-slide style override (WIP).
- **Projects / service plan:** nested folders with drag and drop; running order built from any module; save, duplicate last week's plan; autosave bound to a file with visible save state.
- **Output:** operator console plus a separate `/present` output window for the second display; blank (B) / white (W); press F for fullscreen hint.
- **Slideshow view:** current slide, next slide, speaker notes, elapsed timer and clock, numbered filmstrip, single-key advance.
- **App:** en/es/pt UI, light/dark theme, aspect-ratio context, in-app update check, installable PWA.

## Innovative ideas

1. **Two windows, one same-origin app, synced through `localStorage`.** The operator console and the `/present` output are two routes of the same app. The console writes a "live slide" payload to localStorage and the output reacts to the `storage` event; the output also writes a heartbeat so the console knows whether an output window exists. This makes the identical code work in a plain browser (popup window) and in Electron, with no server or IPC for sync. Evidence: commit "keep output fullscreen across sends" (heartbeat in localStorage, never re-target an open output window).

2. **Blank is a field, not an empty slide.** Blanking (B/W) is a boolean on the live payload, so the output keeps the slide mounted underneath. `setLiveSlideBlank` deliberately preserves `sentAt`, the field media playback keys off, so blanking structurally cannot restart a countdown video. Evidence: the `feat(slideshow)` commit message.

3. **Slideshow cursor is an item id, not an index.** Editing the folder underneath a running slideshow makes the cursor follow the slide rather than drift, and no deck edit ever pushes to the projector on its own; output changes only on a human key press. The slideshow is a *controller* of the existing output channel, not a second output. Preview panes use `playback="still"` so only the current slide plays video and only thumbnails are still frames, saving decoders and WebGL contexts.

4. **Driver port for filesystem access shared by desktop and web.** A `MediaAccessDriver` abstraction with capability flags replaces "am I Electron" checks. Desktop uses a path-contained `bibletime-file://` scheme; the browser uses the File System Access API with IndexedDB-persisted, re-grantable handles (Safari/Firefox get a flat file stash and are told why). Features the build lacks are absent rather than present-and-failing. Media is referenced in place and never uploaded.

5. **Per-window resolution of media URLs.** Object URLs are only valid in the context that created them, so `SlidePreview` takes a resolved `mediaUrl` and each window resolves media references itself. This fixed a bug where media slides did not render on the output window.

6. **Bible text as downloadable open JSON, not hosted.** Translations are fetched by the user from third-party open JSON datasets (mrk214) at request and stored locally; the catalog is fetched live (so new translations appear without an app update) with a bundled fallback and a 5s timeout. This sidesteps redistribution licensing while staying offline-capable afterwards.

7. **Desktop shell runs the SSR server in-process.** Electron starts the bundled Nitro server on a free 127.0.0.1 port and points a BrowserWindow at it, so desktop and web share one TanStack Start codebase. Evidence: `docs/architecture.md`; electron-builder `extraResources` keeps the server unpacked.

8. **Autosave bound to a user file, with managed storage as source of truth.** Projects write through about 2s after edits stop and flush on close, and save state (saved/saving/unsaved/failed, bound path) is always visible. Dismissing the save dialog still creates the project; the file is a mirror.

9. **Notice-only update check.** Instead of an auto-updater, it reads the GitHub releases feed, picks the installer for the running platform/arch and downloads it to the Downloads folder with a reveal action. Nothing installs itself mid-service.

10. **Spec-driven AI-assisted development.** OpenSpec change folders (proposal, design, specs, tasks) precede features; modules follow screaming architecture and never import components from each other.

## Tech stack

**Confirmed (README, docs, tree):**
- pnpm + Turborepo monorepo; TypeScript throughout; Node 20+, pnpm 10.33.4.
- `apps/bibletime`: TanStack Start (React 19) with Nitro SSR, TanStack Query, Tailwind CSS 4, shadcn/ui (Base UI) in `packages/ui`, bundled fonts in `packages/fonts`.
- `apps/desktop`: Electron with electron-builder 26 (dmg, exe, AppImage), preload bridge, `bibletime-file://` protocol.
- Vercel hosting for the web build; GitHub Actions CI with required status check; Vitest; Dependabot.
- OpenSpec for change management; i18n dictionaries en/es/pt.
- Data: OpenLyrics-aligned JSON songs, LRCLIB import, mrk214 Bible JSON datasets.

**Inferred:**
- WebGL (likely OGL/three-style React Bits components) for the animated backgrounds.
- PDF rasterization through pdf.js in the renderer.
- IndexedDB for browser projects and file handles; localStorage `storage` events for window sync.
- No audio mixing, NDI, remote control, or multi-user sync (none seen in the tree or docs).

## Sources

- https://github.com/anthonycifuentes/bibletime (README, `docs/architecture.md`, `docs/install.md`, `docs/bible-data.md`, `openspec/`)
- https://api.github.com/repos/anthonycifuentes/bibletime (releases, commits, tree)
- https://github.com/anthonycifuentes/bibletime/releases
- https://bibletime-app.vercel.app
- https://github.com/mrk214 (Bible data repos)
- Starting row: `research/indie/_candidates.md` line 68
