# Reuna Presenter

Reuna (a.k.a. Reuna Presenter / Reuna App) is a browser-native church presentation system for song lyrics, scripture, announcements, video and countdowns, positioned as a modern alternative to ProPresenter and EasyWorship. It is built by a small, apparently solo, Buenos Aires-based team (founded 2024; the "Martin, solo developer" attribution comes from the candidates list and is not stated on the site; the blog is signed "Equipo Reuna"). It runs in any modern browser (app.reunapresenter.com) and, since Oct 2026, as a free desktop wrapper for Windows (Microsoft Store) and macOS (direct download). It is closed-source SaaS: a free plan (1 simultaneous screen, 70 songs) plus subscriptions, Pro at USD 12/mo (3 screens, stage display, QR remote, animated backgrounds, MIDI/timeline, AI connector, 500 songs) and Church at USD 30/mo (4 screens, shared cloud library, up to 3 workspaces, 1100 songs). The site reports web version 2.174.0 and desktop app 1.1.0 (Dec 2026), and claims "1000+ churches use Reuna every week" (self-reported). UI languages: Spanish, English, Portuguese (BR). Website: https://reunapresenter.com

## Development history

Dates from the public changelog (/novedades, "we build Reuna in public") and blog; pre-April 2026 history is not published.

| When | Version | What landed |
|------|---------|-------------|
| 2024 | n/a | Founded (schema.org `foundingDate`); in "beta" through at least Apr 2026 |
| 3 Apr 2026 | web | Song editor with paste-lyrics auto-section detection and 4 structure templates; in-app feedback button |
| 5 Apr 2026 | web | MIDI control and Timeline/Cues (ms-precise automation); both moved to Pro-only from 5 May 2026 |
| 8-9 Apr 2026 | web | Global "Estilo" section, Silk Waves/Halftone WebGL backgrounds; UI in English + Spanish |
| 11 Sep 2026 | web | OBS overlay renewed (full-screen verses, side panel); "Clean" stage display; unified style system |
| 22 Sep 2026 | web | "Atmospheres" (22 configurable colour backgrounds), content box, text item editor |
| 25 Sep 2026 | web | YouVersion Bibles plus dozens of ES/PT/EN versions |
| 1 Oct 2026 | desktop 1.0 | Desktop app for Mac and Windows: per-output monitor pinning, full-screen lock, auto-reconnect |
| 3 Oct 2026 | web | Per-section song styling; masks and frames (arch, circle, stained glass) |
| 12 Oct 2026 | web | Auto-advance: record slide timings once, replay at any BPM |
| 7-8 Nov 2026 | web | Projector-seam "Calibrate" (also from phone); "Connect your AI" (Claude/ChatGPT) sermon intake |
| 11-19 Nov 2026 | web | Remote "Search" tab; upload your own Bible; resilience work (survives internet or server outage) |
| 25-28 Nov 2026 | web/desktop 1.1 | Plan sections with times, editable template fields, band sheet, NDI/Syphon/Spout output (beta) |
| 1 Dec 2026 | web | Reuna Originals fonts, text textures (print/ink-bleed), 10 new style looks |

## Features (current version)

- **Service plan:** drag-and-drop order of songs, scripture, text, video (incl. YouTube link without download), media, PDF, countdown, clock; sections with per-section time budgets; estimated total duration; private per-item notes; autosave; one "Add" search box that accepts "Juan 3:16" or item types; `+` key adds a song or verse.
- **Songs:** section-based editor (verse/chorus/bridge/pre-intro/ending), chords and key, BPM, import (ProPresenter, OpenLyrics, plain text), cloud shared library (Pro/Church), "band sheet" printable/WhatsApp-able per-service chord sheet, per-song style override.
- **Bible:** search by reference or fuzzy text (partial phrases), multi-verse sequences, YouVersion and many other versions, user-uploaded Bible, chapters cached locally for offline use.
- **Outputs:** congregation, stage display, OBS browser-source overlay (transparent), lobby/announcement rotation, network screens, NDI/Syphon/Spout (beta, desktop only).
- **Remote and collaboration:** QR phone remote (no app install; service, slides, search, "mini Presenter"), multi-user plan, Preacher Portal and Musicians Portal (private no-account links that submit requests the operator approves).
- **Look:** animated shader backgrounds (Aurora, Plasma, Silk, Halftone, GridScan), Atmospheres, masks/frames, transitions (fade/slide/zoom/blur), style collection, per-section styles, templates with editable fields, Christmas packs, custom fonts.
- **Automation:** Timeline/Cues (ms-accurate), MIDI triggers, Auto-advance synced to BPM or MIDI clock (Ableton/Playback), audio-reactive backgrounds (beta).
- **Screen Studio:** visual canvas of all screens with roles, rotation/mirror/overscan/safe zone, shared canvas and edge blending.

## Innovative ideas

1. **Browser as the output surface; the desktop app is only a "kiosk wrapper".** Every output (congregation, stage, OBS, remote) is just a URL. The native app exists solely to remove what breaks live: it remembers which monitor each output belongs to, opens it full-screen there, blocks accidental Esc/browser prompts, re-opens it when a projector is unplugged and replugged, and inhibits sleep (/funcionalidades/app-de-escritorio). The app is free on every plan, so the paywall is feature-based, not platform-based. A lean model for a Rust engine: keep rendering in a portable surface and make the OS shell thin.
2. **Any device with a browser becomes a screen via QR pairing, over the internet.** A QR next to each output pairs a phone, tablet or smart TV, on any network, not necessarily the same WiFi (/funcionalidades/salida-por-red). The paired screen inherits the role, style and geometry configured in Screen Studio and counts against the plan's screen limit. This replaces HDMI/NDI infrastructure for small churches and implies a cloud relay as the sync bus.
3. **Screen Studio: software-only videowall and edge blending.** Screens are placed on a visual canvas with per-screen role, rotation, mirror, overscan, text safe zone and bezel. Two or more congregation screens can merge into one shared canvas so a word crosses the seam between projectors; the app computes the blend gradient in software, with gamma, black-level and px alignment tuned against a test pattern, from desktop or phone (/funcionalidades/fundido-de-bordes). Normally this takes hardware blenders or separate tools.
4. **Auto-advance lyrics with a tempo-independent timeline.** Record slide change times once (tapping Space or the clicker), stored relative to a base BPM; at show time the live tempo (+/- keys, tap tempo, per-service BPM, or MIDI clock/Start from Ableton or a playback rig) rescales all timings, and operator manual jumps re-anchor the clock instead of fighting it (/funcionalidades/avance-automatico). Few worship tools tie slide timing to a tempo model.
5. **AI as an intake clerk with a human approval gate.** "Connect your AI" lets Claude or ChatGPT (apparently via an MCP-style connector; mechanism not documented) read the sermon document, look up each passage in the church's own Bible version, and drop a "request" into the plan: verses marked "Verified", sermon points as items. Nothing enters the plan until the operator approves (/funcionalidades/conectar-ia). Combined with the Preacher Portal (a guest preacher sends passages via a no-account link) this makes the plan an inbox of proposals reviewed by the operator.
6. **Request/approval inbox for non-operators.** The Preacher Portal and Musicians Portal give each service a private tokenised link; musicians pick, reorder and add chords to songs, and the operator approves into the plan. Role-limited collaboration without accounts or seat licences.
7. **Offline and failure resilience in a web app.** Bible chapters are cached locally, the service "prepares itself", and the changelog states the congregation never sees an error if internet, the server, or a major provider fails: what is on screen no longer depends on the network (changelog 19 Nov 2026). Notable because the usual objection to browser-based presenters is reliability.
8. **Responsive rendering with container units.** Templates and outputs adapt to 16:9, ultrawide or vertical totems without letterboxing, described as container-query-based (cqw/cqh, from an aggregated third-party summary; plausible but unverified). Combined with "unlimited resolution" outputs, one design serves any screen shape.
9. **Shader-driven backgrounds and per-section style cascade.** WebGL shader backgrounds with tunable parameters, a unified style system (workspace > song > section override) and a "style collection" of full looks that can be applied per song or per section (chorus bigger, bridge italic, own background). Includes masks (arch, stained glass) and text textures (print, ink bleed), a design-led direction rare in worship software.
10. **Phone remote as a second Presenter.** The remote is a mini Presenter, not just next/prev: full plan, slide thumbnails, a faithful on-air view with background, a search tab that adds songs/Bible to the plan, and a two-tap mark-then-project interaction to avoid mistaken live cuts (/funcionalidades/control-remoto).

## Tech stack

**Confirmed (site/changelog):** web app at app.reunapresenter.com served from a Next.js site (marketing site uses Next.js `/_next/` assets and fonts via next/font); WebGL shaders for backgrounds; NDI, Syphon, Spout outputs; MIDI control (Web MIDI or native); desktop app distributed via Microsoft Store (auto-updated by the Store) and a Mac direct download (background update, installs on quit); Windows 10 1809+ and macOS 13+; web install as PWA from Chrome/Edge on Linux/ChromeOS; YouVersion integration; OBS browser source.

**Inferred:** React frontend, Supabase backend (realtime, auth, storage) per third-party summary (unverified); desktop wrapper likely Electron (Spout/Syphon/NDI native addons, multi-monitor window pinning, sleep inhibition); realtime sync over WebSocket/realtime channels with a cloud relay (remote and network screens work across networks); service-worker or IndexedDB cache for Bible offline; account-bound cloud data model (songs, plans, styles per workspace). Closed source; no public repository found.

## Sources

- https://reunapresenter.com (home, schema.org `SoftwareApplication` data: version 2.174.0, offers, feature list)
- https://reunapresenter.com/funcionalidades and subpages: /app-de-escritorio, /screen-studio, /fundido-de-bordes, /salida-por-red, /avance-automatico, /conectar-ia, /control-remoto
- https://reunapresenter.com/novedades (changelog, Apr-Dec 2026)
- https://reunapresenter.com/blog/salidas-ndi-syphon-spout-reuna (desktop 1.1.0, NDI/Syphon/Spout beta)
- https://reunapresenter.com/precios (plans)
- Search summary of the product (third-party; source of Next.js/React/Supabase and cqw/cqh claims, unverified)
- Local: research/indie/_candidates.md (row for Reuna Presenter)
