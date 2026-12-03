# Himnova Live

Himnova Live (called Lumina Live until 2.7.2) is free, open-source church presentation software by Nicolas Amorosi (Argentina; sponsorship via GitHub Sponsors and Cafecito in pesos). It runs on Windows 10/11 x64, macOS 13+ on Apple Silicon and Linux (`.deb` and AppImage), with English, Spanish, Italian and Portuguese interfaces. The licence is GPL-3.0-or-later, there are no ads, accounts or telemetry, and the installers are not code-signed yet. It is built as a replacement for EasyWorship and keeps its two-step "pick, check the preview, then send LIVE" flow. The repository was created on 2026-10-22, has 35 GitHub releases (app plus separate `engine-N` releases) and is at 2.16.0 (2026-11-26). It has about 3 stars; the project is young and the author appears to work with Claude Code (the repo ships a detailed `CLAUDE.md` and `docs/knowledge/` guides).

## Development history

All within about five weeks.

| When | Version | What landed |
|---|---|---|
| 2026-10-22 | (repo created) | Rewrite of an earlier vanilla-JS app as Electron + React; branded Lumina Live. |
| 2026-10-23 | 2.2.0-beta.4 | First GitHub release. |
| 2026-11-02 to 11-03 | engine-1, engine-2 | Own libmpv media engine released as separate prebuilt binaries. |
| 2026-11-04 | 2.2.0 | First stable; auto-update from GitHub releases. |
| 2026-11-11 | 2.8.0 | Renamed Himnova Live; new mark and website with a four-language guide. |
| 2026-11-17 | 2.11.0 | What goes live leaves Preview; BLACK/LOGO toggle; auto-recovery of crashed control and projector windows; restore from backup if the DB is damaged; 160+ fixes from a full review. |
| 2026-11-18 | 2.12.0 | FFmpeg removed from the app; a failed video continues from where it was. |
| 2026-11-19 | 2.12.1 | Projector and stage keep their screens when Windows renumbers displays. |
| 2026-11-20 | 2.13.0 | Lighter control window. |
| 2026-11-24 | 2.14.0 | Preview shows what comes next; projector fit; PowerPoint-accurate timings; crash-safe editor drafts. |
| 2026-11-25 | 2.15.0 | Switch for transitions inside presentations; NDI in its own Settings tab. |
| 2026-11-26 | 2.16.0 | Stage screen draws lyrics and verses as large text for musicians. |

## Features (current version)

- **Presentations:** `.ppt`, `.pptx`, `.pps`, `.ppsx`, `.odp`, `.pdf`, all read and drawn by the app itself with nothing to install; `.pps` hymnals keep slide timings and embedded music; chosen end behaviour (logo, black, restart, hold, next schedule item).
- **Media:** any video or audio through its own libmpv engine (AVI, WMV, ProRes, AC3) with no conversion; end-of-video choice (logo, black, loop, hold, next).
- **Bible:** accent-insensitive full-text search, favourites and recents, nine bundled public-domain versions installed offline per language, two versions side by side on the projector, import of JSON, Zefania, USFX, OSIS and MyBible/MySword.
- **Songs:** pasted lyrics with `[Verse 1]`-style headers (four languages) become slides; order as draggable chips or a `V1 C V2 C B C` line; every slide of a song at one common font size; search by title, number, author or lyric word; live section jump keys (1-9, C, P, F, T hides lyrics); named themes with video backgrounds and a CCLI footer; translation under the lyrics with a live original/both/translation switch.
- **Imports:** EasyWorship 6 song database, OpenLP `songs.sqlite`, OpenLyrics, SongSelect `.txt`, ChordPro; daily CCLI usage CSV.
- **Stage screen:** musicians' view with chords, what is live, what is next, clock; lyrics as large text since 2.16.0.
- **Streaming:** NDI output of the projector with the app's own audio (needs the free NDI runtime).
- **Timers and overlays:** countdown, clock, stopwatch, lower thirds, logo; BLACK and LOGO that pause and resume media.
- **Operations:** auto-reconnect if the projector is unplugged, self-saving schedule, daily verified backups, relocate moved files, first-run welcome with a self-ticking checklist, in-app updates with sha512 check, light/dark themes.

## Innovative ideas

- **Every deck is "content", read and drawn by the app itself.** The slide pipeline picks a reader from magic bytes (not the extension): legacy hymnal `.ppt`/`.pps` made only of pictures are served picture by picture in about 1 ms; everything else becomes a per-slide model drawn in the renderer; PDFs are drawn on request by pdf.js. There is no PowerPoint, LibreOffice or conversion step, and it deliberately dropped an earlier design that remote-controlled a live PowerPoint. Evidence: `docs/knowledge/03-slides.md`, `src/main/slides/` (`ppt-binary.ts`, `pptx-worker.ts`, `odp/`, `ppt/`). The `.ppt` shapes are drawn from LibreOffice's Office shape table (MPL-2.0).
- **Honouring PowerPoint timing for hymnals.** Slide auto-advance times and embedded music from `.pps` files are kept, and since 2.14.0 each slide's time starts when its transition ends and "advance manually" shows stay manual; this fixed a hymn running 17 s ahead of its music. This targets Latin-American congregations that live on PowerPoint hymnals, which most worship software ignores.
- **Own media engine built on libmpv, also the NDI sender.** A separate prebuilt process (`native/`, releases `engine-N`, pinned by sha256) plays anything, probes files for thumbnails (so FFmpeg was removed from the app), and sends NDI frames and captured system audio (`--ndi-send`). On Windows every video goes through it to avoid a Chromium stall when the projector screen is slower than the main one. The cost is a known 60 fps to 30 fps limit.
- **Preview is a real second stage, with "what comes next" preloaded.** After GO LIVE the Preview empties so a stray Enter cannot restart a hymn; since 2.14.0 it loads the next schedule row, following the "Next item" end-behaviour chain, so the next Enter sends it. BLACK and LOGO are toggles that pause media and resume it in place.
- **Projection as a pure function of the last output.** The projection renderer holds no domain logic; main keeps the last `ProjectionOutput` and replays it when a window is recreated. This lets the control and projector windows crash and come back on their own over what was live, and NDI and the stage are "mirrors" fed the same display and media events.
- **Survive-the-service engineering.** Editor drafts autosave for five editors with a "Recover what you were editing?" prompt (nothing goes on air by itself); the DB is backed up and verified daily with an offer to restore if damaged; what is on air plays from the app's copy so pulling a USB stick does not stop a hymn; slow drives and network folders are read with time limits and in the background; projector fit (80 to 100 %) with a test pattern for TVs that crop edges.
- **Songs: one font size per song and a structure inferred from plain text.** Pasted lyrics with no headers have the repeating block detected as the chorus; all slides share the largest size at which all fit; song order is a chip list or a one-line code. The text format is shared by four language header sets.
- **Compile-time-checked four-language UI.** Spanish is the reference type; a missing or extra key in the English, Italian or Portuguese dictionary fails typecheck; main-process dialogs have their own dictionary. A first run follows the OS language.
- **EasyWorship familiarity plus migration.** Direct read of EasyWorship 6 song databases and OpenLP SQLite targets churches switching from them without retyping libraries.
- **Documentation as an AI contract.** `CLAUDE.md` forces "99% certainty or ask" with a list of recurring questions (does it affect the projection, what if it is live, new IPC channel, store vs effect). It is an unusual process idea rather than a product feature, but it explains the project's pace and the detail of its changelog.

## Tech stack

Confirmed (README, `CLAUDE.md`, `package.json`):
- Electron with `electron-vite`, TypeScript 5.9 strict, React 19, Tailwind v4, Zustand, `lucide-react`.
- SQLite via `better-sqlite3` with Drizzle ORM and FTS5 for the Bible.
- Typed IPC contract in `src/shared/ipc/contract.ts`; separate control, projection and stage windows.
- Media engine: own C++ process on libmpv (`native/engine/`), prebuilt per platform; NDI SDK headers (MIT) with runtime installed by the user; pdf.js for PDFs.
- `electron-updater` 6.8.9 from the GitHub release marked Latest; `electron-builder` (NSIS, dmg, AppImage, deb).
- Vitest and Playwright (`_electron`) end-to-end tests; GitHub Actions; website on Vercel.

Inferred:
- A worker thread (`pptx-worker.ts`) does the OOXML and legacy parsing; the renderer draws slide models, likely as HTML/SVG with embedded fonts (the release notes mention per-slide font waiting).
- Linux and macOS builds are lighter-tested than Windows (Windows-specific issues dominate the release notes; macOS is Apple Silicon only).

## Sources

- https://github.com/NicolasAmorosi/himnova-live
- https://github.com/NicolasAmorosi/himnova-live/releases
- https://github.com/NicolasAmorosi/himnova-live/blob/main/CLAUDE.md
- https://github.com/NicolasAmorosi/himnova-live/blob/main/docs/knowledge/03-slides.md
- https://himnova-live.vercel.app/
- https://himnova-live.vercel.app/en/guide
