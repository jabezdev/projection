# Cloud of Worship

Cloud of Worship (CoW) is a church presenter for lyrics, scripture, hymns, media and custom slides, run in the browser or as a desktop app, with a hosted account, API and real-time backend. It is made by CoW Labs; the copyright holder and main author is Favour Felix (the Nigeria origin comes from the candidate list and was not confirmed on the pages read). The client is AGPL-3.0-only (name and logo excluded); the API is a separate hosted service. Platforms: web/PWA, and a Windows x64 installer (the only desktop build shipped in the latest release; the Tauri config also targets macOS `dmg`). Price: Starter is free (5 schedules, 100 MB, 1,300+ hymns); Teams is $10/month or $108/year. Current version: **v1.5.5, 1 December 2026** (1,995 commits since 14 March 2024, 31 stars).

## Development history

Dates are from git tags, first-commit dates of files and the project changelog.

| When | Version | What landed |
|---|---|---|
| Mar 2024 | first commit | Nuxt/Vue web app with Tiptap editing and a separate live page |
| May 2024 | v0.6.2-beta | Early public beta (Bible, hymns); first Tauri support commit |
| Nov 2025 | v0.28–0.29-beta | Tauri reintroduced; "fairly stable" desktop app, Bible search |
| Dec 2025 | v0.36-beta | Slide templates |
| Jan 2026 | v0.39-beta | Real-time updates over websockets |
| Feb 2026 | (migration) | Moved to Nuxt 4 |
| Apr 2026 | v0.47.8-beta | Sermon transcription, mic/camera settings |
| Aug 2026 | v0.52–0.57-beta | NDI from desktop, stage display |
| 8 Sep 2026 | v1.0.0 | Left beta; desktop auto-update |
| Sep 2026 | v1.1–1.3 | Phone operator page (`/mobile`), interludes |
| Oct 2026 | v1.3.x–1.4.x | Native FFmpeg YouTube streaming, camera slides, slide pairs, camera effects |
| Nov 2026 | v1.4.6–1.4.7 | Licence moved to PolyForm Shield, then two days later to AGPL-3.0 |
| Nov 2026 | v1.4.9–1.5.x | Team camera sharing, EasyWorship import, new template system, offline edit conflicts, offscreen NDI |
| 1 Dec 2026 | v1.5.5 | NDI renderer launches from installed Windows builds |

## Features (current version)

**Content**
- Slide types: song, song setlist, hymn, Bible, text, media, PDF/presentation, countdown, clock, camera, interlude, YouTube/Vimeo, alerts and overlays.
- Multiple Bible versions with whole-Bible search; built-in hymnal; shared song catalogue (pricing says 12,000+, changelog 15,000+); song translations.
- EasyWorship backup import (desktop).
- Slide templates, schedule templates, canvas-style text boxes, transitions, slide pairs.

**Live and output**
- Operator window plus `/live` projector window; secondary display auto-detect and hotplug.
- Stage display (Now, Next, Timer, Clock), local or over the network by code.
- Livestream viewer link; desktop NDI (Live, Stage, Slides); native YouTube streaming with audio mixer (feature-flagged at v1.4.11; current flag state not checked).

**Team and offline**
- Shared schedules, presence, slide locking, conflict dialog, invites.
- Phone operator page that can drive the projection computer.
- Bibles, hymns, songs and media cached locally.

**AI-adjacent**
- Cloud sermon transcription with scripture detection, auto-live and voice commands.

## Innovative ideas

### Preaching drives the Bible slide
Audio streams to the CoW API (keep-alive comments name Deepgram upstream), which returns transcripts and detected references; the first reference can create or update a Bible slide and take it live. The guard rails are the clever part: a cooldown, de-duplication of repeated interim hits, later "final" results allowed to correct a "provisional" one, and chapter-only or *inferred* references only ever shown as click targets (`useDeepgramTranscription.ts`). The marketing page says references are only suggestions, but the code and customer guide show auto-live exists and defaults on.

### Voice commands with no wake word, hardened against sermon speech
"Next verse", "go to verse 12" and "next verse in Amplified" work on interim results. `voiceCommands.ts` requires the word "verse" for navigation because phrases such as "next one" or "go back to that part" are ordinary preaching, and restricts verb-less version changes to strict aliases. Dropped connections buffer 30 s of audio and replay it at about 5x real time.

### Remote control that names its target screen
`useLiveOutputControl.ts` records that symmetric "every client follows" sync was pulled in mid-2026 because any open window could move the congregation screen. The replacement has three structural rules: a request names one device ID; only a session with an open projector window (and remote control enabled) advertises as a host; control is one-way so there is no echo to suppress. The phone mirrors what the host announces as live, and a temporarily missing host blocks the action rather than falling back to local projection.

### Stage and livestream views joined by a speakable code
Each schedule has a 6-character code from an alphabet without vowels, 0/O or 1/I/L, so it can be read off a projector and typed on a phone. For the stage view the console computes finished NOW/NEXT text and sends only that, so the viewer needs no Bible or schedule data and the link cannot expose the rest of the service. Late joiners get a server-measured `ageMs` so countdowns stay correct without trusting device clocks.

### Slide pairs
A camera (or picture) can sit beside, inside, captioned over or as a lower third with another slide, composed at go-live time as one "pair" instead of a hand-built scene. The model is an array (`MAX_PAIR_SIZE = 2`), and a media handoff keeps video or audio at its position when a slide moves between solo and paired.

### Camera slides with broadcast-style effects, on-device
A camera is just a slide type. "Main character echo" repeats the person in fading, red/cyan-fringed copies using a 1.2 MB BodyPix model in TensorFlow.js plus WebGL, with no frame leaving the machine; "Light leak" replays a film burn measured frame by frame from a reference clip, randomly mirrored or reversed.

### Borrow a teammate's camera over WebRTC
A camera plugged into one computer can be shown on another, with the existing socket used only for signalling. It is preview-grade (about 540p, 15 fps, under 1 Mbps), STUN only with no TURN relay, and limited to two viewers, or one on machines with four or fewer threads.

### Code-drawn motion instead of video loops
Interludes are a deterministic engine: every frame is a pure function of time, with a 2.4 s intro then a seamless 8 s loop at 120 BPM including a "drop" palette wipe. Template motion (aurora, rays, candle, confetti, etc.) uses a few pre-painted shapes that only transform or fade, seeded so two windows line up. No video download or decode is needed.

### NDI without opening a window or capturing the screen
Desktop NDI renders the same Vue projection route in offscreen windows of one shared, bundled Electron helper under a Rust (Tauri) host, which owns the NDI sender. Live, Stage and Slides are three independent sources with their own quality, audio comes from the renderer tab only (no system audio, no screen-recording permission), output drops to 1 fps with no receivers, and "NDI only when I go live" avoids opening projector windows. The README is candid that this uses GPU readback, not zero-copy.

### Resilient YouTube streaming in the presenter
The desktop app captures its own output window (no picker) and encodes with FFmpeg locally. Encoding and pushing are separate processes joined by MPEG-TS, so a network drop restarts only the pusher while encoding carries on (`src-tauri/src/stream/mod.rs`).

### Revision-checked offline collaboration
Every slide carries a server `rev`; a write with a stale `baseRev` gets a 409 and a conflict dialog, saves are serialised per slide with Web Locks across tabs, and device-local `blob:` URLs are scrubbed before upload. Slide locks cover concurrent editing, while taking live stays with the device owning the projector.

### Low-end hardware as a device-local setting
"Lite mode" removes blur and frosted glass, freezes the operator's video preview and caps cameras at 720p. It is deliberately never synced, so tuning the church's slow laptop changes nothing elsewhere; NDI tiers are also greyed out below set CPU thread counts.

### Importing and cleaning real-world song data
EasyWorship `.zip` backups are decoded on the church's machine (a hand-written Paradox table and RTF reader in Rust), replacing an earlier server route. Pasted lyrics with bracketed English glosses are detected and split into a proper translation, with word lists for languages including Yoruba, Igbo and Hausa and rules to avoid misreading English echoes.

### Accessible-market packaging
Starter is free, with metered tastes of paid features (monthly song claims, one-off 10 transcription minutes); paid panels can be previewed and are gated only at the commit step. Payments include Paystack and mobile money, the homepage says 90% of Teams profit goes to gospel work, and churches that cannot afford it are asked to get in touch.

## Tech stack

**Confirmed**
- Nuxt 4 (SPA), Vue 3, TypeScript, Pinia, Nuxt UI, Tailwind, Tiptap, GSAP.
- Dexie/IndexedDB, service worker/PWA; BroadcastChannel (plus Tauri events) between operator and projector.
- Socket.IO to a hosted API; WebRTC for camera sharing; TensorFlow.js; pdf.js.
- Desktop: **Tauri 2 (Rust)**, not Electron; a pinned Electron 41 helper is used only for offscreen NDI. NDI runtime installed separately; FFmpeg for streaming.
- PostHog analytics and flags, Vitest, NSIS installer with auto-update.

**Inferred**
- Deepgram is the speech-to-text provider (code comments; server code not seen).
- A Node/MongoDB API (ObjectId-style IDs, `$set` in comments).
- Account sign-in is required to use the app, so "offline" means after sign-in and caching.

## Sources

- https://cloudofworship.com
- https://cloudofworship.com/pricing
- https://cloudofworship.com/download
- https://cloudofworship.com/changelog
- https://cloudofworship.com/docs/going-live/stage-display
- https://cloudofworship.com/docs/teams-and-collaboration/sermon-transcription
- https://cloudofworship.com/features/live-transcription
- https://cloudofworship.com/features/team-workflow
- https://github.com/CoW-Labs/cloudofworship (README, CLAUDE.md, source, tags; read at v1.5.5)
- https://github.com/CoW-Labs/cloudofworship/releases
