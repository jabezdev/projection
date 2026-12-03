# TheOpenPresenter

TheOpenPresenter (often shortened to "TOP") is an open-source, browser-based presentation system aimed at small churches, with side uses for meeting rooms, kids' rooms, lobby signage and events. A project (one service) is built in a web app and shown on any number of "screens": a browser tab, a TV stick, a kiosk app or the desktop app. It is made by Michael Salim (GitHub `Vija02`), who founded it, and is run through Epicat Ltd, a company registered in Newcastle upon Tyne, United Kingdom, trading as TheOpenPresenter. The code is licensed AGPL-3.0, with a hosted cloud service (Free, Cloud and Lifetime plans) and a self-host option. It runs in any modern browser, in an Electron desktop app ("Studio") for Windows 10+, macOS (Apple Silicon) and Linux, and as kiosk/TV apps for Fire TV, Android TV/Google TV and desktop, with a phone remote app (Expo) added in v0.15.0. The repository was created on 2024-06-25, the founder says work began in 2023, the first GitHub tag (v0.0.1) is dated 2025-04-16, and the latest stable release is v0.15.0 (2026-12-01). The desktop app (Studio) carries its own version, 1.3.0 in `native-apps/studio/package.json`. Researched on 2026-12-03 from the official site, the GitHub repository and API (README, releases, source tree, package manifests), the project's blog and the GitBook developer docs; no independent reviews exist (see Patterns).

## Development history

Release dates are the GitHub `published_at` timestamps. Release notes are auto-generated lists of pull-request titles, so the "what landed" column is condensed from those titles and from the monthly blog posts written by the founder. Nightly/pre-release channels (`nightly`, `desktop-nightly`, `desktop-screen-nightly`, `electron-screen-nightly`, `runtime-nightly`) exist besides the numbered tags.

| When | Version | What landed |
|---|---|---|
| 2023 (per About page) | not public | Founder starts building it for Hope Newcastle, a church that meets in rented space and sets up every Sunday. |
| 2024-06-25 | repo created | First commit date of the public repository. It started from the `graphile/starter` template (credited in the README). |
| 2025-04-16 | v0.0.1 | First tag. |
| 2025-06-17 | v0.0.2 | E2E tests (Playwright), plugin script preloader, "UI revamp". |
| 2026-05-31 | v0.1.0 | Large first "real" release (PRs #47–#202): import/export of projects, embedded PostgreSQL, Tauri desktop test build, cloud connection and host connection, public projects, QR login and "remember me", media library and multi-media picker, video player rework (HLS upload, portrait video, YouTube), lyrics arrangement, lyrics styles, vertical alignment, song and scene sorting, timer plugin, Google Slides plugin (plus later improvements), multiple renderers, "Screen" feature (pairing a display via QR), TV app (Android/Fire TV, React Native), first Vega OS (Amazon) app, org switcher and org types, homepage demo, OpenTelemetry logging, Apollo replaced by URQL, Chakra replaced by Tailwind. |
| 2026-05-31 | v0.1.1 | Desktop tweaks. |
| 2026-06-01 | v0.2.0 | Desktop tweaks 2, quality-of-life improvements. |
| 2026-06-01 | v0.3.0 | macOS app signing. |
| 2026-06-15 | v0.4.0 | Pricing page and plans, organization type exposed to plugins, screens unassign on idle, "present" button on screens, media updates, new radio sources, Electron app for Linux, playback method and logging update. First outside contributor (`moon636`). |
| 2026-06-26 | v0.5.0 | App bundling changes, experimental-features setting, Stripe integration, PPT conversion process available in Studio, empty-project page shows plugins, macOS deep signing, Tauri error dialog and diagnosis. |
| 2026-07-24 | v0.6.0 | AI lyrics features, church "Quick Present", plugin database support, scenes page, songbook (lyrics rework), Bible plugin, screen-share plugin, upload to slides, sync rework with status tracking, lifetime pricing, "present on TV" guide, Cloudflare Turnstile, social login, download analytics, embed plugin UI, image plugin merged into slides. |
| 2026-08-12 | v0.7.0 | Layout engine and layout editor (text, shapes, image and video elements, gradient fill, rotation), AI chat that edits layouts and auto-layout, Canva slides, Google Slides transitions, blog, lyrics public access, presenting UX, demo grace period, Hocuspocus upgrade and minimum Node set to LTS. |
| 2026-09-11 | v0.8.0 | Custom slides built in-app, AI slide deck, client plugins (plugins authored inside the app), layout video playback and defaults, video preload, PostHog analytics, renderer sessions, slide public upload. Blog: "August 2026 update" reports 187 commits in the month. |
| 2026-09-24 | v0.9.0 | Planning Center integration, chords support (ChordPro/OpenSong), confidence monitor on the new layout, blank lyric slides, slide notes import, derivations (plugin-based), Slido plugin, data binding (feeds), plugin icons, first "runtime manager" and runtime upload to a CDN, electron-screen recovery on load failure, onboarding upgrade. |
| 2026-09-24 | v0.9.1 | Runtime build clean-up and Windows runtime fix. |
| 2026-09-29 | v0.9.2 | Duplicate project, assign project to screen, "Studio app V2". |
| 2026-10-01 to 10-03 | v0.9.3, v0.9.4, v0.9.5 | Studio publish and production fixes (runtime key, PG runtime, startup issues), Studio upgrades. |
| 2026-10-13 | v0.10.0 | The Tauri-based Studio build removed in favour of the new Electron desktop app; speaker view, slides presenter upgrade, sync upgrade, ChurchSuite integration, music player (from radio plugin), lyrics layout (lyrics moved to the layout engine), column-fit for layout text, musician view (chord chart), video autoplay and upgrade, audio amplitude, onboarding for Studio, public-access fixes, S3 resource fix. |
| 2026-10-14 | v0.11.0 | Confidence monitors: Program, Output and Looks. |
| 2026-10-19 | v0.11.1 | "Offline proof", saved music playlists, Spotify search/import in the music player. |
| 2026-10-26 to 10-29 | v0.12.1–v0.12.4 | Invitation flow update, e2e fixes, renamed virtual screen, public Bible template, cloud live sync, studio tweaks, bridged Yjs awareness, fix for Studio without internet, Google Slides black-border fix, smaller macOS runtime deltas via reused signed binaries. |
| 2026-11-04 to 11-05 | v0.12.5, v0.12.6 | "Rework output & looks", Studio sync UX. |
| 2026-11-11 | v0.13.2 | Yjs BroadcastChannel between browser tabs. |
| 2026-11-13 | v0.14.0 | Kiosk Studio. |
| 2026-11-19 | v0.14.2, v0.14.4, v0.14.5 | New scene (component) update, peer-to-peer Studio (connect to other Studios), initial offline PowerPoint and linking a PPT file. |
| 2026-11-25 | v0.14.6 | Categories update (schedules), custom font support. |
| 2026-12-01 | v0.15.0 | Mobile remote app, categories UX, Google Slides fallback, FireOS signup disabled, new-build reload fix, mobile tweaks. |
| ongoing | nightlies | `desktop-nightly`, `desktop-screen-nightly`, `electron-screen-nightly` and `runtime-nightly` pre-releases are refreshed on every push to `main` (observed 2026-12-01). |

Monthly blog summaries, as published by the project:

- Aug 2026 (post of 2026-09-04): layout engine, AI chat editing layouts, custom slides, client plugins, Canva import.
- Sep 2026 (post of 2026-10-02): Planning Center import, upload links, chords, host elements and derivations, data feeds, Slido, duplicate project; announces the rebuilt desktop app (the Tauri one "never really worked on macOS because the system web view mangles media playback").
- Oct 2026 (post of 2026-11-04): new desktop app (offline mode, cloud sync, macOS moved from beta to stable), musician view, speaker view with annotations, PowerPoint mode with animations/transitions/Morph and video, music player with Spotify import, ChurchSuite, WebP images; exhibited at CRE (Christian Resources Exhibition).
- Nov 2026 (post of 2026-12-01): Looks, category schedules, custom fonts, linked PowerPoint files, public-link import, new present dialog, desktop app declared stable, connect-to-other-computers, virtual screens, clicker support, right-to-left text, sponsorship application on the billing page. Announces the iOS/Android phone app as next.

### Patterns

- Cadence: very fast. Tags v0.1.0 to v0.15.0 cover about six months (2026-05-31 to 2026-12-01), with 20+ numbered releases and rolling nightlies. The repository has about 2,767 commits (GitHub pagination) and the About page says "2,500+" public changes. The founder authors roughly 2,700 of the commits; four other accounts have contributed a handful (`moon636` 51, `ss24afk` 4, plus bots and one tool account).
- Release notes are only PR titles; there is no hand-written changelog besides the monthly blog posts. Several releases are single-fix hotfixes (v0.9.3–v0.9.5, v0.12.6, v0.14.5).
- Direction: from a web app plus Tauri wrapper, to a cloud web app with offline-first desktop (Electron plus a downloadable "runtime" containing Node, PostgreSQL and the server), then to a unified layout engine for all outputs, AI assistance, in-app client plugins, and a phone app. The README says the project is "built with a focus on smaller venues" and that "more advanced, enterprise-grade features may land further on".
- Repeated themes in fixes: production migrations missing or failing (v0.6.0, v0.8.0, v0.9.3), runtime/Studio build and signing issues on macOS and Windows (v0.3.0, v0.5.0, v0.9.1, v0.12.4), Google Slides embedding breakage and fallbacks (v0.7.0, v0.12.4, v0.15.0), video playback reliability, Studio offline behaviour.
- Desktop strategy changed twice: a Tauri desktop app (v0.1.0 era, with a separate Tauri "desktop-screen" kiosk), then an Electron app on Linux (v0.4.0), then a rebuilt Electron Studio with a Rust "runtime manager" sidecar (v0.9–v0.10, Tauri Studio build removed in v0.10.0). The blog says the macOS Tauri build was unreliable.
- Business model: pricing introduced in v0.4.0/v0.5.0 (Stripe), Lifetime licence added in v0.6.0, sponsorship programme for small churches (Nov 2026). The marketing site is positioned against ProPresenter per-seat pricing; no pricing controversy was found in the sources read.
- Ownership: one founder-developer and Epicat Ltd; a Contributor License Agreement is referenced in v0.4.0 ("Update CLA to a new branch"). The repo's `AGENTS.md` states copyright is "Michael Salim and contributors" and notes commercial licensing can be arranged with the maintainer, which indicates dual licensing is possible.
- Third-party coverage: AlternativeTo and Slashdot list it with zero reviews/ratings (searched 2026-12-03). No Reddit or forum threads were found. The repo has 47 stars and 2 forks (2026-12-03), 63 open issues.

## Features (current version)

Based on the v0.15.0 release, the site feature pages, monthly blog posts and the source tree. Items the project itself marks as limited or missing are noted as such.

### Service planning / playlist

- A **project** is one service or event; it holds an ordered list of scenes/"components" from plugins (lyrics, Bible, slides, video, music, timer, embed, etc.). In the Nov 2026 post, "scenes" were renamed "components".
- **Categories** group projects (for example "Sunday service"). A category can carry a schedule such as "Every Sunday at 10:30 AM" and a template project; creating a project in that category fills in the next date, time and the template. Projects have date and time, and the dashboard shows what is coming up next.
- Tags, tag picker, project duplicate ("copy last week's service"), assign a project to a screen from the dashboard, export/import of projects, archive of past sessions, templates through category template projects.
- Several people can edit the same project at once (real-time collaboration through Yjs); "Plan the service together from home, then run it from any phone or laptop on Sunday".
- Public projects: tick "Make project public" in the Share dialog so anyone with the link can open and control it without an account. A QR code in the Share dialog opens the project on a phone.
- A "church quick present" flow and a present dialog that asks where to show the output: a monitor attached to this computer, a virtual screen, or another device.
- Experimental-features switch per organization (client plugins and some plugins are shown only when enabled).

### Songs and lyrics

- Lyrics plugin with a **songbook** (organization song library), sorting, search, and online song-library search ("an online library of worship songs").
- **Arrangement**: set an order such as verse, chorus, verse, chorus, chorus; slides follow it, and any section can be tapped to jump to it.
- Slide splitting: a section name in brackets, and a dash starts a new slide; live preview. Blank lyric slides allowed. Format button offers 2 or 4 lines per slide.
- **AI Format** (Cloud plan): paste raw lyrics, and it breaks lines to fit, groups them into slides, and marks verses/chorus; "It never changes a word"; chord-aware since Nov 2026.
- Setlist import from **Planning Center**, **ChurchSuite** and **MyWorshipList**, matched against existing songs to avoid duplicates; keys and lyrics come across.
- Export saves every song in the set as **OpenSong** files.
- Per-song background and layout; a "whole song on one screen" mode for reflective moments; vertical alignment; lyric styles through the layout engine; right-to-left text (Arabic, Hebrew) displays correctly since Nov 2026.
- The site states: no CCLI SongSelect import and no CCLI reporting.

### Chords and music

- Chords in **ChordPro** (`[G]Amazing [C]grace`) or "chords above the words" lines starting with a dot; conversion between ChordPro and OpenSong placement; chord toolbar in the editor; instrumental bars; song key stored and shown; older MyWorshipList songs can be upgraded to the new chord format.
- **Musician view**: a tablet-friendly chord chart that follows the live slide, fits to the screen or scrolls, lets each musician transpose to their own key and toggle chords or dark mode, with settings saved per device; also usable on a confidence monitor. Chords never show on the projected slides.
- **Music player** (grew out of the "radio" plugin): playlists with crossfade, uploaded audio, YouTube playlists, internet radio (Icecast player library in `plugins/radio`), Spotify playlist import (each song is matched), saved playlists, Spotify search.
- **Worship pads** plugin (ambient pad audio, Howler.js based) and an **audio recorder** plugin (records audio and saves it for later playback, waveform display).

### Bible/Scripture

- Bible plugin with a passage-reference parser; the compare source says "2,300+ translations + custom upload" (catalogue built from HelloAO and the Beblia XML Bible repository, with language filtering across ISO codes).
- Global Bible style and a public Bible template applied across projects; layouts through the layout engine; next-verse preview on the confidence monitor.

### Slides and presentations (PowerPoint/PDF/Keynote/Google/Canva)

- Imports: **PowerPoint** (.pptx and .ppt), **PDF**, images (each page or picture becomes a slide), **Google Slides**, **Canva**, plus public Google Slides/Canva links without connecting an account, and PowerPoint files picked from Google Drive.
- **PowerPoint mode** plays animations, transitions and Morph; the site says fonts, SmartArt and charts look as in PowerPoint. Entrance/exit effects (Appear, Fade, Fly In/Out, Wipe, Zoom, Float, Grow & Turn and about 30 more), emphasis (Grow/Shrink, Spin, Pulse, Teeter), text builds by paragraph, word or letter, on-click/with-previous/after-previous timing, repeat and delays. Transitions include Fade, Push, Cover, Wipe, Split, Flip, Cube and more, with reverse on going back. Embedded video plays with volume, trimming and looping, in step on every screen.
- Stated limits (site and `SUPPORT.md`): motion paths, triggers, links/action buttons, custom shows, transition sounds, background music and rehearsed timings do not work; 3D transitions like Vortex play as a fade; video cannot be paused or seeked from the remote; resolution up to 1920×1080 then upscaled; if a deck cannot be captured it imports as still images; Keynote must be exported to PowerPoint or PDF.
- Importing a PowerPoint requires internet (conversion by PowerPoint for the web); once imported the show runs offline. On Windows with PowerPoint installed, Studio can convert offline but as still images.
- **Google Slides** keeps animations, transitions and videos (YouTube, and Drive videos after access is granted) and speaker notes; if it fails it falls back to images; decks without animations are shown as images for speed. Sync is manual: press Replace to bring in a new version. **Canva** pages come in as still images (no animations, video or notes yet).
- Mixed sets: Canva notices and a Google Slides sermon in one set.
- **Linked PowerPoint** (desktop app): link a file on the computer; saving in PowerPoint updates the slides automatically (v0.14.4).
- **Custom slides** built in-app from blank or layouts (title, quote, two columns) with text, shapes, images and video; click a slide to play its video; video preload.
- **Speaker view**: current slide, neighbours, speaker notes (imported from Google Slides/PowerPoint, editable), timer, next-animation preview; Arrow and Page Up/Down keys work, so most clickers work.
- **Draw on slides**: pencil, highlighter and laser tools, shown live on the big screen.
- **Autoplay** with seconds per slide for loops.
- **Upload links**: a link for a guest speaker to upload slides or pick from their own Google Slides/Canva, no account on their side; slides land in the project already processed.
- Slido plugin: paste a Slido link or event code to present a poll or Q&A.

### Media (images, video, audio, backgrounds)

- Media library with chunked resumable upload (tus), a multi-select media picker, S3-compatible or local storage, images served as WebP where supported, video HLS upload.
- **Video player** plugin: uploaded video, YouTube (and other embeds), queue videos one after another, adjustable speed, autoplay, portrait video, preload.
- Motion video, image or colour backgrounds for lyrics, per song or global.
- **Screen share** plugin: share a screen into the output (marked "limited" in competitor tables, "Yes" on the TOP side of the project's own table).
- **Embed** plugin: live web page in the output (the compare table lists this as a feature).

### Live input (cameras, NDI, capture)

- No camera/capture-card or NDI input is listed in the features. The project's own comparison table states no NDI and no SDI/professional video I/O ("We don't offer SDI or NDI professional video I/O yet"), while the Oct 2026 post says "some features that are impossible to do in the web app such as NDI" need the desktop app. The repository search shows NDI only in the blog and comparison pages, not in code. Treat NDI as not shipped as of this research.
- Screen share (browser capture) is the only live-video-like input confirmed.

### Text styling and themes/templates

- A single **layout engine** (`@repo/layout`): a JSON "layout document" with text, shapes and image/video fills, element rect, rotation, opacity, lock/hide, fill (colour, gradient, image, video), stroke, effects, radius, clip. A PowerPoint-like layout editor (move/resize/rotate via moveable/selecto, inspector, component tab) and a text-fitting algorithm that fills the frame without overflow (column fit added in v0.10.0).
- **Looks**: a look is how a plugin appears for a purpose (Main, Confidence monitor, Overlay). Lyrics, Bible and slides each ship presets for every look with live preview; custom ones open in the layout editor.
- **Custom fonts**: upload under Settings → Fonts; available in every screen and the desktop app. Bundled fonts include Inter, Montserrat, Open Sans, Oswald, Playfair Display, Source Sans 3.
- Data binding: named feeds and tokens such as `{{next.notes}}` in layout text.
- **AI chat panel** that edits the layout document through tool calls (change text, move, restyle; undoable). The AI provider is configurable on the server, so self-hosters bring their own key.

### Transitions and animations

- PowerPoint and Google Slides animations/transitions play as described above. The project's own comparison table lists transitions for its own content as "Fade only" (the Morph limits for imported PowerPoint are given above).
- Smoother deck swaps: when a deck is replaced, the old one stays on screen until the new one has loaded.

### Audience output and multiple screens

- A **screen** is a named display. Any device with a browser can be a screen; screens pair by QR code and are assigned to a project. Several outputs can show different content at the same time.
- Free plan: up to 3 connected displays (the pricing FAQ text also mentions "more than five", an inconsistency on the page); Cloud: unlimited.
- Virtual screens in the desktop app: turn any attached display into a screen that starts when the computer boots (lobby TV, dedicated projector PC).
- Kiosk/TV apps: Fire TV (Stick 2nd gen and newer, 4K, 4K Max, Cube, Fire TV TVs), Android TV and Google TV (Chromecast with Google TV, Google TV Streamer, NVIDIA Shield, Android TV sets), and a Windows/macOS/Linux kiosk app (Tauri) installed with `curl -fsSL https://theopenpresenter.com/install.sh | bash` on Linux (x86_64 and aarch64, Raspberry Pi 4/5 mentioned), Windows .msi, macOS Apple Silicon and Intel. The kiosk boots into fullscreen, supports monitor choice, tray icon, Esc to hide, live mute, a "wait for host" boot gate that polls every 5 seconds, and QR sign-in. An Amazon Vega OS app exists in the repo.
- Overflow, lobby and kids'-room use is described on solution pages; kids' rooms can each have a leader controlling their own screen from a phone or tablet.
- Disabling account signup from the Fire OS app (v0.15.0).

### Stage/confidence display

- Confidence monitors are layouts: a "host element" shows what the plugin is presenting now, a "derivation" shows next, previous, or live plus notes. Defaults are applied to new confidence outputs. Program, Output and Looks views (v0.11.0), next verse below the current one, slide number and notes.
- The competitor table describes the stage display as "Beta"; lower thirds/overlays/props are listed as not available (an Overlay look exists for livestream lower thirds as of Nov 2026).

### Remote control and mobile apps

- The **web remote** works on any phone or tablet browser with the same login or a public project link; a QR code opens it. Real-time sync across devices.
- Phone app (**TheOpenPresenter** for Android and iOS, Expo/React Native, in v0.15.0 "Mobile remote"): a native shell around the web remote; sign in with email/password or browser sign-in (QR flow), project list ("coming up" first, search, org switcher), keeps the screen awake, server address configurable for self-hosters.
- Clicker support: a presentation clicker plugged into a screen computer moves that screen's slides (Linux only so far; implemented with an EVIOCGRAB helper).
- Peer-to-peer: Studios on the same network discover each other (mDNS service `_theopenpresenter._udp`) and connect, even without internet; remote access over an iroh tunnel (dumbpipe-compatible) so the cloud can reach a local server without port forwarding.
- No Stream Deck, MIDI or DMX support is mentioned; the comparison table lists "Macros / MIDI / show control" as No.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- Not available as listed above: no NDI, SDI, alpha key output, or OBS plugin were found. A browser source style output can be opened as a screen in any browser (so a stream tool can capture it), but this is an inference, not a documented feature. An "Overlay" look is meant for livestream lower thirds.

### Timers and messages

- **Timer** plugin (countdown to a time or duration) and a timer in the speaker view. The project's table lists "Countdown / timer / rundown" as available. No audience message/alert feature is documented.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- Planning Center (OAuth import of plan songs, lyrics, keys), ChurchSuite, MyWorshipList, Google Slides and Drive picker, Canva (several accounts), Spotify (playlist import), YouTube, Slido, Stripe (billing), OpenSong export, Google/GitHub/Apple sign-in (code references to Google, GitHub and Apple web client IDs).
- No CCLI SongSelect, no MIDI, no DMX, no Stream Deck.
- Plugin API for developers and **client plugins**: write `remote.tsx`, `renderer.tsx` and `manifest.ts` in a code editor inside the app (React), versioned and publishable per organization; an AI chat panel in the editor; marketplace planned.

### Cloud, sync and collaboration

- Hosted cloud at theopenpresenter.com with organizations, invitations (invitation flow update in v0.12.1), tags, categories, project metadata, media, live sync, and a guest portal (Cloud plan).
- Desktop app modes: use theopenpresenter.com, point at your own server, or run the server on this computer offline. Cloud sync mirrors categories, tags, project metadata, project documents and media (per `CLOUD-SYNC.md`; "Anything else does not sync"). Screens also sync to the cloud as of Nov 2026. On first setup the user can pick which organizations to copy.
- Real-time collaboration uses Yjs documents with BroadcastChannel bridging between tabs.
- Self-hosting: Docker images (`ghcr.io/vija02/theopenpresenter_server`), PostgreSQL, Redis, S3-compatible or local storage.

### Import/export and backup

- Project import/export (v0.1.0), OpenSong export of songs, upload links, PowerPoint/PDF/image import, songbook import from Planning Center/ChurchSuite/MyWorshipList.
- Desktop data directory: `%APPDATA%\TheOpenPresenter` (Windows), `~/Library/Application Support/TheOpenPresenter` (macOS), `~/.local/share/TheOpenPresenter` (Linux); `state/` holds uploads, database and settings, `runtimes/` the server. The runtime manager README tells users to back up `data/`.

### App, settings and languages

- Web app, desktop app (Studio, tray icon, borderless fullscreen on a second monitor or projector, menu "File > Settings and mode", sign-in through the system browser so passkeys work), kiosk app, TV apps, phone app.
- Studio updates through electron-updater; the server runtime updates separately and "only fetch what changed, so a routine update is a few megabytes rather than several hundred"; about 500 MB installed with the offline runtime.
- Interface language: no localisation system is documented; RTL text display for content is supported. Email preferences, light/dark UI in the app and site, analytics (PostHog) with replay options configurable.
- Experimental-features setting; log and observability via OpenTelemetry.

### Licensing and pricing

Prices as listed on the pricing page on 2026-12-03, in GBP:

| Plan | Price | What it includes |
|---|---|---|
| Free | £0 forever, no card | Unlimited users, up to 3 connected displays, 1 GB storage, all official plugins, PowerPoint import and Google Slides sync, community support |
| Cloud | £19/month or £190/year (two months free) | Everything in Free plus unlimited displays, guest portal, 50 GB storage, AI lyric formatting, priority support, cancel any time |
| Lifetime | £990 one-time ("Talk to us") | The Cloud plan bought once; bug fixes and security updates included; monthly payments credited against it |
| Self-host | Free, AGPL-3.0 | Run on your own hardware, no limits beyond hardware, you handle updates and backups |

- No per-seat pricing; every plan has unlimited users.
- 30-day money-back guarantee on paid plans.
- Small-church sponsorship: churches with under 50 weekly attendance get the full Cloud plan (storage and AI credits included) free, applied for by email or from the Billing page.
- Studio (the desktop app) is free and open source. A donate page exists.
- Source licence AGPL-3.0; contribution is under a CLA; commercial licensing by contacting the maintainer.

## Tech stack

### Confirmed

- **Monorepo**: Yarn 4 workspaces plus Turborepo (`package.json`, `turbo.json`, `.yarnrc.yml`), Node >= 24 (`engines`, `.nvmrc` = `lts/*`), TypeScript 5.9.3, Vitest, Playwright e2e (`e2e/`), Prettier. Languages by bytes on GitHub: TypeScript about 8.0 MB, Astro 0.65 MB, PL/pgSQL 0.6 MB, Rust 0.52 MB, JavaScript, HTML, CSS, Python, Kotlin, Swift.
- **Web UI**: React 19.1 with Vite for `apps/project` (management/editor app), `apps/remote` (the operator remote) and `apps/renderer` (the output page); Tailwind CSS 4; wouter routing; urql plus graphql-ws for GraphQL; tRPC 11 for plugin calls; TanStack Query; zustand and valtio; dnd-kit; react-hook-form; Monaco editor (client-plugin editor); react-moveable/selecto (layout editor); TipTap (lyrics editor); react-virtuoso; react-icons. The marketing site (`apps/homepage`) uses Astro 5.
- **Output rendering**: DOM/CSS in the browser. The renderer is a React web app that reads Yjs state; layouts are rendered by `@repo/layout/react` with text measurement and a fitting algorithm; plugins register as web components (`@r2wc/react-to-web-component`). PowerPoint playback is a custom renderer (`plugins/slides/src/office/` with `timeline.ts`, `transitions.ts`, `morph.ts`, `sprites.ts`) built from data captured from PowerPoint for the web (`tools/office/capture.mjs`); Google Slides is an embedded copy of the Google embed HTML served by the server, driven by synthetic keyboard events, as the founder describes in the August 2026 "Reverse Engineering Google Slides" post. PDF handling uses `mupdf`.
- **Video/audio playback**: HTML5 video and audio in the renderer; HLS for uploaded video; YouTube via `youtubei.js` and embeds (`react-player` in the project app); Howler.js for worship pads; wavesurfer.js for recordings; `icecast-metadata-player` for radio streams; ffmpeg/ffprobe on the server (v0.1.0 "Reuse ffmpeg for ffprobe").
- **Realtime sync**: Yjs 13.6 documents with `@hocuspocus/server` 4.4 (websocket server), `valtio-yjs` binding for plugin state; Server-Sent Events via `better-sse`; GraphQL subscriptions via graphql-ws; remote and renderer coordinate through the Yjs doc, as stated in the developer docs ("Each plugin maintains its own state within a Yjs document").
- **Backend**: Node.js and Express 4 (`backend/server/package.json`), PostGraphile 4 generating the GraphQL schema from PostgreSQL (so much logic lives in the database), graphile-worker background jobs (`backend/worker`, crontab), graphile-migrate migrations (`backend/db`, `.gmrc.js`), Passport (GitHub, Google OAuth), express-session with connect-pg-simple or Redis, helmet, Stripe SDK, `sharp` 0.34 for images, tus server (`@tus/server`) for uploads, OpenTelemetry, PostHog.
- **Database/storage**: PostgreSQL (docker-compose, `@repo/embedded-postgres` using `embedded-postgres` 17.4 for local installs); Redis for sessions/QR login; media on S3-compatible storage or local (`STORAGE_TYPE`, `STORAGE_S3_*` environment variables in `docker-compose-prod.yml`).
- **PowerPoint conversion**: `plugins/slides` pulls `@docwagen/unoserver-node` (LibreOffice unoserver) and `SUPPORT.md` documents conversion by PowerPoint for the web; local conversion on Windows uses installed PowerPoint (`convertPptToPdfLocally.ts`).
- **AI**: `@repo/ai-chat` and `@repo/layout/ai` (prompts, tool schemas, tool execution); the repo's CI uses Gemini workflows and the changelog mentions "Update Gemini"; the post says the provider is configurable on the server.
- **Desktop app (Studio)**: Electron 43.7 (`native-apps/studio/package.json`, version 1.3.0), electron-vite, electron-builder 26 and electron-updater (GitHub provider); targets Windows NSIS, macOS dmg and zip, Linux AppImage/deb/rpm/pacman/tar.gz; appId `com.theopenpresenter.studio`. It launches sidecars written in Rust: `top-runtime-manager` 1.2.0 (downloads, verifies with ed25519 and sha256, activates and supervises the server runtime: PostgreSQL, Node server and worker, content-addressed store with zstd/tar) and `top-studio-helper` 0.2.0 (iroh 1.2 QUIC tunnel with dumbpipe ALPN, mDNS discovery, evdev `grab-input` on Linux). `runtime.toml` lists the plugins in the runtime and pins a real Node 24.22.2 for Linux x64 because Electron's Node clashes with sharp on Linux.
- **Kiosk screens**: Tauri 2 desktop-screen app (Rust, tauri plugins tray-icon, store, autostart, single-instance, global-shortcut; `webkit2gtk` 2.0.2 on Linux for mute); an `electron-screen` app (Electron 33, version 0.1.0); `native-screen` Expo 55 with `react-native-tvos` 0.83 for Fire TV and Android TV; `vega-screen` for Amazon Vega OS with `@amazon-devices/*` packages.
- **Phone app**: Expo 55, React Native 0.83.10, expo-router, react-native-webview 13.16, expo-secure-store, expo-updates (`native-apps/mobile-remote/package.json`).
- **Packaging/CI**: `production.Dockerfile`, `migrator.Dockerfile`, Docker Compose, GitHub Actions (nightly tags, smoke tests on Windows and macOS, signed macOS builds); runtime published to `runtime.theopenpresenter.com` channels (`stable`, `nightly`) per `RELEASING.md`.
- **Networking for remotes**: HTTP and websockets to the server (cloud or local), QR sign-in flow (`/qr-auth/*`), optional iroh tunnel and mDNS for Studio-to-Studio use.
- **OS requirements** (download page): Windows 10 or newer (64-bit), macOS on Apple Silicon (M1 or newer; Intel build for the kiosk), Linux any distro with AppImage, packages for Debian, Fedora/openSUSE and Arch. Fire TV Stick 2nd gen and newer; Android TV/Google TV devices.

### Inferred

- The renderer is a normal web page, so output quality, video decode and performance depend on the browser engine (Chromium in Electron, WebKitGTK in the Tauri kiosk, system WebView on TVs); there is no native video engine. This follows from the React/Vite renderer and the blog's complaint about macOS WebView media playback.
- No NDI/SDI is implemented, since no code or dependency for it appears in the repository (search for "NDI" hits only blog/compare/AGENTS text). Browser-capturable outputs could be fed to OBS as a window or browser source, but this is not documented.
- Hosting appears to be the founder's own Docker deployment behind Caddy (`docker-compose-prod.yml` networks `caddy`, `db`, `logs`) with Cloudflare (a `cloudflare:import` script and Turnstile). Hosting region and cloud provider are not stated.
- Database logic in PL/pgSQL (0.6 MB) with row-level security (commit "Fix/screen rls") suggests multi-tenant access control is done in PostgreSQL.

## Sources

- https://theopenpresenter.com/
- https://theopenpresenter.com/about
- https://theopenpresenter.com/pricing
- https://theopenpresenter.com/download
- https://theopenpresenter.com/support
- https://theopenpresenter.com/terms
- https://theopenpresenter.com/privacy
- https://theopenpresenter.com/church/sponsorship
- https://theopenpresenter.com/features/lyrics
- https://theopenpresenter.com/features/slides
- https://theopenpresenter.com/features/powerpoint
- https://theopenpresenter.com/features/google-slides-canva
- https://theopenpresenter.com/kids-ministry
- https://theopenpresenter.com/lobby-screens
- https://theopenpresenter.com/portable-church
- https://theopenpresenter.com/how-to/control-with-phone
- https://theopenpresenter.com/how-to/present-on-tv
- https://theopenpresenter.com/how-to/use-studio-for-church
- https://theopenpresenter.com/blog
- https://theopenpresenter.com/rss.xml
- https://theopenpresenter.com/blog/whats-new-november-2026
- https://theopenpresenter.com/blog/whats-new-october-2026
- https://theopenpresenter.com/blog/whats-new-september-2026
- https://theopenpresenter.com/blog/whats-new-august-2026
- https://theopenpresenter.com/blog/reverse-engineering-google-slides
- https://docs.theopenpresenter.com/ (and /llms.txt, /introduction/system-architecture.md, /introduction/server-communication.md, /networking/introduction.md, /plugins/introduction.md, /plugins/official-plugins.md)
- https://github.com/Vija02/TheOpenPresenter (repository, API metadata, releases, tags, contributors, commit count)
- https://github.com/Vija02/TheOpenPresenter/releases
- https://github.com/Vija02/TheOpenPresenter/blob/main/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/AGENTS.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/SECURITY.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/runtime.toml
- https://github.com/Vija02/TheOpenPresenter/blob/main/docker-compose-prod.yml
- https://github.com/Vija02/TheOpenPresenter/blob/main/docs/agents/CLOUD-SYNC.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/docs/agents/PLUGINS.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/docs/agents/RELEASING.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/backend/server/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/apps/renderer/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/apps/remote/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/apps/project/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/packages/layout/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/packages/embedded-postgres/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/plugins/slides/src/office/SUPPORT.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/plugins/bible/scripts/gen-beblia.mjs
- https://github.com/Vija02/TheOpenPresenter/tree/main/plugins (audio-recorder, bible, embed, lyrics-presenter, radio, screen-share, slides, slido, timer, video-player, worship-pads)
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/studio/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/studio/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/studio/electron-builder.yml
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/runtime-manager/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/runtime-manager/Cargo.toml
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/studio-helper/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/studio-helper/Cargo.toml
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/desktop-screen/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/desktop-screen/src-tauri/Cargo.toml
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/electron-screen/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/native-screen/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/vega-screen/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/mobile-remote/README.md
- https://github.com/Vija02/TheOpenPresenter/blob/main/native-apps/mobile-remote/package.json
- https://github.com/Vija02/TheOpenPresenter/blob/main/apps/homepage/src/pages/compare/propresenter-alternative/index.astro (read only for the project's own statements about what TheOpenPresenter does and does not offer)
- https://alternativeto.net/software/theopenpresenter/ and https://slashdot.org/software/p/TheOpenPresenter/alternatives (listings with no reviews, via web search)
