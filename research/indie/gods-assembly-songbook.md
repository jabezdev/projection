# God's Assembly Songbook

God's Assembly Songbook (GAS) is a free song-projection tool built around the song leader instead of a booth operator: the leader keeps an iPad on the music stand and drives the audience screen from it. It is by Adonai Reigns (GitHub `adonai-reigns`, profile location New Zealand), licensed AGPL-3.0. It is a local web app: a Node server runs on a Windows or Linux computer, and the leader and projector screens are browsers on the same network; the build script also targets macOS. There are no releases or tags. The package version is `0.0.1`, and the last commit (a README update) is dated 2024-03-02, so development appears dormant. Facts below come from reading the repository on 2026-12-03; the app was not run.

## Development history

44 commits, from 2023-11-26 to 2024-03-02.

| When | Version | What landed |
|---|---|---|
| 2023-11-26/27 | none | Repository, licence, Docker development environment |
| 2023-12-01 | none | Song creation and editing pages |
| 2023-12-11 | none | Audience projector screen and song leader controls |
| 2023-12-18/19 | none | Legacy-browser support (down to Android 4.2 era) |
| 2023-12-26/29 | none | Song editing moved into the song leader area; custom background uploads |
| 2024-01-16 | none | Presentation clicker support; setting tooltips |
| 2024-02-15/19 | none | Video backgrounds, animated background slideshow, WebP |
| 2024-02-23/26 | none | Rich slide text formatting, duplicate-on-add songs, server IP on settings page, roadmap |
| 2024-02-28 to 03-01 | none | Standard song metadata, zip export and import of songs and playlists, error logs |

## Features (current version)

**Songs and playlists**
- Songs made of ordered slides, each typed Intro, Verse, Pre-Chorus, Chorus, Post-Chorus, Bridge, Outro or Hook.
- Quill rich-text editor: bold, italic, underline, alignment, four sizes.
- Copyright record per song: description, author, publisher, year, URL.
- Playlists with drag ordering, a song picker with name search, and their own Start, Pause and End slides.

**Live (song leader)**
- Three-part landscape view: song list, slides of the queued song, and Current plus Next previews.
- Live! and Next badges on songs and slides; colour-coded slide types.
- Pause button, an audience-screen config dialog and a confirmed Exit.
- Portrait orientation shows a "turn the screen" message instead of the controls.

**Audience screen**
- `/audience` page in any browser, with a fullscreen button (or F11).
- Font size, padding, line padding and margin, alignment, and optional slide-type label, in named steps (Extra Small to Jumbo).
- Image or video backgrounds (80 MB per file), slideshow with interval and fade, bounce or zoom transitions.

**Data and setup**
- SQLite database; zip export and import as JSON or plain text.
- Settings page shows the network address for other devices.
- Rebindable clicker keys, long-press and debounce timing, suppressed browser keys.
- Serves the UI on port 80 and the API and socket on port 3000.

**Not present** (some are on the roadmap): Bible, chords or musician view, backing music, tags, multiple coordinated leaders, authentication, multiple distinct outputs.

## Innovative ideas

**1. The song leader is the operator.** The primary control surface is a tablet on stage, and the projection computer is only a server and a browser. The README's pitch is that the app "puts the slides back in the hands of the songleader", who can pick any slide of any playlist song at any moment. The live view is sized for this, with large tiles and a landscape-only layout.

**2. Queue, then take.** Tapping a slide or song tile does not change the projector: it sets Next (`doQueueSlide`, `doQueueSong` in `sing.tsx`). Tapping the Next preview, or clicking forward, publishes it and advances the queue. This lets a singing leader line up a detour (repeat a chorus, jump to a bridge) ahead of the downbeat without the congregation seeing the navigation. The Start Slide tile is an exception and goes live at once.

**3. Pause as a covered screen.** Each playlist defines a Pause slide alongside Start and End. Pausing puts it on the audience screen while the leader keeps browsing and queueing; unpausing returns to the current slide, and holding right on the clicker unpauses and advances in one move.

**4. A full UI driven by a four-button presentation clicker.** Up and Down move a green focus frame between three zones (songs, slides, live), so the same Left and Right buttons mean different things per zone. Long-press adds a second layer: hold Right to publish the focused item (or queue it while paused), hold Right in the live zone to skip to the next song, hold Left to toggle pause. A hidden-element `RemoteClicker` component and `useKeyPress` hook implement it, so a cheap clicker or pedal that sends keys can run a whole set.

**5. Clicker learning and mis-press filtering.** Keys are bound by pressing the button in the settings field, which records the key code. Long-press time and an "ignore typing" delay are adjustable, and a configurable list of keys (F1 to F12 by default) has its browser behaviour suppressed during play, which handles clickers that emit F5 and similar.

**6. Adding a song to a playlist makes a copy.** `addSongsToPlaylist` duplicates the song and its slides, keeping `songTemplateId` back to the library original; the library lists only rows with no template ID. A leader can cut or reword verses for one service without altering the master song. The copy shares the original's copyright record, and no feature merges changes either way.

**7. Text styling belongs to the background.** Each uploaded background file carries its own text colour, backing colour and backing opacity, with a preview of sample lyric lines on the thumbnail. The audience screen renders every paragraph as its own boxed line, so as the slideshow rotates, the lyric style changes with the picture to stay readable.

**8. Dumb relay, leader as source of truth.** The NestJS socket gateway stores no state and only rebroadcasts events. A newly opened audience page emits `requestCurrentState`, and the leader's browser replies with what is live, so a projector refresh recovers by itself. The cost is that state lives in one tab, and the roadmap lists multi-leader synchronisation as unsolved.

**9. Old tablets on purpose.** The Vite build uses the legacy plugin and cascade-layer polyfills, with commits fixing crashes on Opera 50 for Android 4.2, plus a legacy dev server mode. A church can reuse a retired tablet as the leader or screen device.

**10. Reviewable, versioned import.** Exports are zips with a `.metadata.json` carrying an `apiVersion` and a description of contents. Uploads are staged in a temporary folder and listed with counts and format; nothing enters the database until the user confirms. The plain-text format (labelled verse and chorus blocks) is readable by hand and can be imported again.

**Planned only (ROADMAP.md, not built):** showing the first line of the next slide before it begins, per-slide repeat counts, uploaded backing music with slide durations, and a chord screen for band members.

## Tech stack

**Confirmed** (from the source)
- TypeScript throughout; Yarn 4.
- API: NestJS 10, Express, Socket.IO, Sequelize with SQLite, Multer, AdmZip.
- Client: React 18, Vite 5 (SWC, legacy plugin), React Router, nanostores, PrimeReact and PrimeFlex, Quill, SortableJS, animate.css, Sass.
- Packaging: `pkg` with Node 16 targets for Linux, Windows and macOS; `main.js` starts the API with `node` and the UI with `npx http-server`.
- Docker Compose development environment.
- Slides are stored as HTML strings; screen and background styles are JSON in text columns.

**Inferred**
- The packaged executables probably still need Node installed on the host, since `main.js` shells out to `node` and `npx`.
- No built binaries are published (they are git-ignored and there are no releases), so a church would likely have to build them itself despite the README's double-click instructions.
- With open CORS and no login, anyone on the network can probably edit songs or control the screen.
- Slide `duration` fields and timing code in the player look like groundwork for the unbuilt backing-music feature.

## Sources

- https://github.com/adonai-reigns/Gods-Assembly-Songbook
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/blob/main/README.md
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/blob/main/ROADMAP.md
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/commits/main
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/tree/main/client/src
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/tree/main/api/src
- https://github.com/adonai-reigns/Gods-Assembly-Songbook/tree/main/client/public/images/screenshots/March_2024
- https://github.com/adonai-reigns
