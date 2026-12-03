# Lumen Presenter

Lumen Presenter is free, open-source church presentation software by a developer credited only as "Tom" (GitHub `blue-tj01`). It is licensed GPL-3.0-or-later and describes itself as inspired by tools like ProPresenter. It runs as an Electron desktop app for Windows (64-bit installer) and Linux (AppImage and `.deb`), or as a dependency-free Node server driven from any browser. The current version is 0.3.0, released 2026-11-03, which is also the only tagged release. The repository was created 2026-10-18, has 132 commits (the last on 2026-11-03 in the local clone; GitHub shows a push on 2026-11-09) and one star. The installers are not code-signed. This is distinct from the other "Lumen" projects in `_candidates.md` (`OrisabinoneDanielO/Lumen`, `gowthamrajum/lumen-presenter`).

## Development history

All 132 commits fall in a three-week burst (5 on 10-18, 37 on 10-19, 37 on 10-20, 24 on 10-22, 25 on 10-23, 4 on 11-03). The first commit is "Add Lumen Presenter: browser-based live presentation app", and the branch names (`claude/project-thread-...`) suggest AI-assisted development. The CHANGELOG has a single entry.

| When | Version | What landed |
|---|---|---|
| 2026-10-18 | (initial commit) | Browser-based live presentation app: console, output and stage pages with a Node server. |
| 2026-10-19 to 10-23 | (untagged) | Electron shell, scripture, themes with a canvas layout editor, NDI, Companion/OSC/MIDI, importers, phone remote, network mode with tokens. |
| 2026-11-03 | 0.3.0 | First release. Per-item delta saving with conflict detection, undo/redo, backups UI, first-run setup, IndexedDB cache, 10,000-song performance work, keyboard and screen-reader access, Playwright e2e tests in CI. |

## Features (current version)

- **Services and playlists:** a dated service holds the playlist, which you copy forward a week with one button. Auto-advance with looping, and Next carries on into the next playlist item.
- **Slide editing:** a plain-text editor with colour-coded groups (Verse, Chorus), a custom play order (`Verse 1, Chorus, Verse 2, Chorus`), inline `**bold**`, `*italic*`, `__underline__` and colour marks, and `@bg:`, `@image:` and `@video:` directives.
- **Scripture:** KJV, WEB and BSB are bundled, and Zefania, OSIS and USFX Bibles can be imported. Search is by reference (`Jn 3:16-18; 1 Cor 13:4-7, 13`) or by words with full-text search. Go Live shows a passage without saving it. Verses per slide and splitting at sentence ends are configurable.
- **Media:** slideshows, playlist videos and live-linked media folders. PowerPoint, Impress and PDF decks are imported as 1920 px pictures (PDF drawn in-browser with pdf.js).
- **Songs and CCLI:** search as you type, credits on the last slide, a usage report, and a CCLI licence number set once. Importers cover SongSelect (`.usr` and `.txt`), OpenLyrics/OpenLP, OpenSong, ProPresenter 7 (`.pro`, `.probundle`, `.proplaylist`) and EasyWorship 2009, 6 and 7.
- **Themes:** a canvas layout editor with text boxes, shapes, lines, pictures, videos and gradients. Several layouts per theme, custom fonts served to every screen, designed one-off slides, and cut/fade/dip/push/zoom transitions.
- **Outputs:** audience output, stage display (clock, countdown, current and next slide, stage-only messages, laid out in the layout editor) and a phone remote.
- **Streaming:** NDI at 720p/1080p/4K and 25 to 60 fps, with an optional words-only mode on a transparent background.
- **External control:** Bitfocus Companion module (actions, feedbacks, variables, presets), OSC on UDP 8643, and MIDI Learn.
- **Reliability:** SQLite library, 10-minute backups plus a backup before every import or restore, undo/redo, and live state persisted so a restart never blanks the projector.
- **Network mode:** token links and a cookie per device. Setup lists signed-in devices and can disconnect them or rotate the token.
- **Updates:** electron-updater installs downloaded updates only when the app is next closed.

## Innovative ideas

- **One codebase, desktop and server.** The Electron app starts the same Node HTTP server in-process (`electron/main.js`), and the console, output, stage and remote are plain web pages. The same pages therefore run in Electron windows or any browser on the network, so a stage display on a spare laptop or a second operator needs no extra software. The README states this directly ("run the operator console on one computer and open the audience output and stage display on any screen on your network"). There is no build step: the console is served as native ES modules.
- **Optimistic-concurrency library sync with per-item merge.** `PATCH /api/library` takes a base revision and a change set (`put`/`remove`/`order`) per presentation and service, plus id- or value-keyed merges for themes, media, messages, the playlist and CCLI usage. If another console changed the same song since `base`, the server keeps the first save and returns it in `conflicts`. The 0.3.0 changelog says two consoles editing different songs no longer lose changes, and that editing one song in a 10,000-song library fell from about 0.4 s to 12 ms. Other consoles receive only the delta. Few worship apps treat multi-operator editing as a first-class case.
- **Words-only NDI with alpha.** The NDI sender (via `koffi` calls into the NDI runtime) can send only the lyric layer on a transparent background, using the same template as the audience output. The docs explain that OBS, Ecamm or vMix can then lay the words over a camera with no keying. Backgrounds, pictures and the logo are dropped, while messages and template boxes stay, and a `@video:` slide still plays over the stream. It is an unusually direct answer to streaming lower-thirds.
- **Frames at a fixed rate with no output window open.** NDI is rendered "at a steady frame rate, whether or not an output window is open" (`docs/ndi.md`), so streaming is decoupled from the projector display.
- **Text as the slide format.** The editor writes groups, play order and inline marks (`**bold**`, `@video:`) as text, and the text is resolved into runs that the output draws (`console/words.js`, `console/format.js`). Search, the stage display and imports see the plain words. A formatting bar writes the marks for people who don't type them. Layouts use bindings such as `pres.credits` and `pres.meta`, so a theme can place the CCLI line itself.
- **Importing the incumbents' libraries.** Parsers for ProPresenter `.pro` and `.probundle`, EasyWorship 2009/6/7 (including reading their SQLite and RTF), SongSelect, OpenLP and OpenSong are all written in the console (`console/propresenter.js`, `easyworship.js`, `rtf.js`, `sqlite.js`, `zip.js`). Imported songs keep sections as groups and replay repeated sections in order, which lowers the cost of switching from a paid app.
- **Synchronised video across screens.** Every output window follows one clock, so a window opened or reloaded mid-video joins at the right moment. Video sound plays only on the audience output, and the previews and thumbnails are muted. Video slides also drive auto-advance.
- **Undo for the whole library.** Ctrl+Z covers songs, themes, the playlist, services and messages. Changes made within a moment of each other merge into one step, and each step stores only what changed (`console/undo.js`). Restoring a backup keeps the replaced library as a backup, so a restore can itself be undone. Starting over requires typing START OVER.
- **Safe-by-default network mode.** Local-only to start. Turning network mode on requires the token even for reads. A token link signs a device in with a cookie that stands for the device, then strips the token from the URL. Devices are listed with what each is showing and can be disconnected individually, and the token can only be viewed on the host machine.
- **Console as the control hub.** The phone remote, Companion, OSC and MIDI all send commands "through the console", which carries them out as if its own button were pressed (`server/control.js`). That keeps one code path for all control surfaces, at the price that a console must be open (the hidden-to-tray desktop window counts).
- **Unsigned-safe updates.** Updates download in the background and install on the next close, "so it never restarts in the middle of a service".
- **Engineering rigour for a new project.** Strict `checkJs` type checking of every file, Playwright browser tests (including two operators editing at once), and CI on Windows and Linux. The setup is unusually heavy for a one-person, three-week-old app.

## Tech stack

**Confirmed (package.json, docs, source tree):**
- Electron 44 with `electron-updater` and `electron-builder` for NSIS/AppImage/deb packaging. Node 24 or later (`engines`).
- Plain JavaScript with JSDoc, type-checked by TypeScript 7 (`checkJs`). The repo is JS, not TypeScript source (GitHub shows about 739 KB JavaScript). No bundler: ES modules are served as they are.
- A zero-dependency Node HTTP server (`server.js`, `server/`) with SQLite (`lumen.db`, WAL), `settings.json` and Bible databases with full-text search.
- `koffi` FFI for the NDI runtime. The Companion module is TypeScript in `companion-module/`.
- pdf.js in `vendor/`, ESLint, Prettier, `node --test`, Playwright (e2e) and GitHub Actions.
- Optional PowerPoint, LibreOffice (`slides-uno.py`) and `pdftoppm` for deck import.

**Inferred:**
- Live updates to open pages likely go through a server-push hub (`server/hub.js`, `sync.js`). The transport, probably SSE or WebSocket, was not checked.
- Rendering is HTML/CSS in Chromium windows (`render.js`, `render.css`), with transitions in CSS or JS. There is no GPU or native renderer.
- AI-assisted authorship, from branch names. No claim is made in the repo.

## Sources

- https://github.com/blue-tj01/LumenPresenter
- https://github.com/blue-tj01/LumenPresenter/releases/tag/v0.3.0
- https://github.com/blue-tj01/LumenPresenter/blob/main/README.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/CHANGELOG.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/docs/network-and-control.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/docs/ndi.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/docs/server.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/docs/development.md
- https://github.com/blue-tj01/LumenPresenter/blob/main/docs/using-lumen.md
- `research/indie-presenters.md` (Lumen Presenter section) and `research/indie/_candidates.md` (row 18)
