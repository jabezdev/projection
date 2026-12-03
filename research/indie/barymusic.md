# BaryMusic

BaryMusic is a self-hosted web app for keeping a song library, building setlists and showing live lyrics on other screens through named "channels". The developer is GitHub user `barypia` (Poland, per the project's candidate list; interface and code comments are Polish and English). It runs in any browser against a Node.js server, shipped as a Windows x64 portable zip (bundled Node runtime) or a Docker image (`barypia/barymusic`). It is free under GPL-3.0 (the app's About screen says "3.0 or later"). The current release is 1.1 (2026-09-25); `main` has unreleased work up to 2026-11-20. The repository had 22 stars when checked on 2026-12-03.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-08-11 to 08-13 | pre-release | Repository created; English and Polish READMEs. |
| 2026-09-07 | 1.0 | First public version, uploaded in a single commit. |
| 2026-09-25 | 1.1 | Pinch-to-zoom for sheet music (viewer and lyrics editor), low/high performance notice, native context menus in the lyrics editor, fixes to chorus repeat counts and flat chord names, security policy. |
| 2026-10-10 to 10-14 | unreleased | Fixes: duplicate element IDs, Polish grammar, CSS variables. |
| 2026-11-01 | unreleased | Extended song metadata. |
| 2026-11-06 | unreleased | Commit hash shown in settings; new-version notification from GitHub releases. |
| 2026-11-19 to 11-20 | unreleased | Categorised song info panel, header overflow menu, animated lyrics scrollbar. |

Items below are read from `main`, so a few may not be in the 1.1 download.

## Features (current version)

**Songs and editing**
- Library with search and filters (visibility, tags, key, time signature, year, BPM, uploader, filled or empty metadata fields).
- Lyrics split into typed sections (verse, chorus, bridge, intro, outro, interlude) with repeat counts and a "repeat chorus" reference section.
- Inline `[C]` chords, transposition, show/hide chords; visual editor and JSON editor.
- Rich metadata: authors with roles, CCLI number, songbooks, alternative titles, capo, duration, comments.
- Per-song sheet music (SVG or raster) and MP3 audio.
- Lyrics and chords generated from a MusicXML file.

**Setlists and live use**
- Setlists with groups, songs and free text items; drag to reorder; a queue panel for the active setlist.
- Click a section card to send it; arrows, Space and PageUp/PageDown step through; Up on the first section clears.
- Multi-panel layout (song list, setlists, queue, lyrics, sheets, audio, info, channel status) and a "library mode" with no channel.

**Output and channels**
- Create or join a named channel; a joining browser becomes a text output screen.
- Output styling: font (Noto Sans or Google Sans Code), weight, auto or fixed size, line height, letter spacing, colours, shadow, background colour, alignment, four paddings. Fade between sections.
- No image or video backgrounds, Bible module or NDI found in the README, locale strings or output code.

**Accounts, data and administration**
- User accounts, admins, public or private songs and setlists, switches for registration and who may add songs.
- Import and export: native `.barymusic`, ZIP, OpenLyrics, ChordPro.
- Full server backup and restore, file diagnostics, server health panel.
- Polish and English interface.

## Innovative ideas

**1. Audio-driven auto-advance.** Each lyric section can store a timestamp in the song's MP3. With "synchronize with lyrics" on, a 50 ms poll of the audio player sends whichever section matches the playback position to the channel, and clicking a timestamp seeks the track there. This turns a backing track into a cue source without MIDI or a timeline editor (`frontend/js/song/audio.js`).

**2. Sheet music that follows the lyric cue.** A section can carry a "sheet anchor": the vertical position as a 0-1 fraction of the image plus a zoom relative to fit-to-width. When that section is highlighted, the sheet panel jumps there. The anchor does not depend on panel width, and the operator sets it by scrolling to the spot and saving from the section's menu (`song/sheets.js`, `song/lyrics.js`). The follow behaviour is on the operator interface; joined output screens show text only.

**3. Any browser is a screen, by joining a named channel.** There is no output window or display assignment. A logged-in host creates a channel and other devices pick it from a list and become outputs; the join screen does not require a login (see the limits below). One server can hold several channels at once, each owned by its creator, so separate rooms or groups can share a library.

**4. Cues are references, with private songs sent inline.** A live cue is `{songId, lyricId, lyricIndex}`, and each screen resolves it against the songs it loaded. If the song is private, which other users could not fetch, the server attaches the whole song to that one message (`server/barymusic.js`, `case 'lyric'`). This keeps messages small and lets private material be projected without publishing it.

**5. Output style is saved with the user and pushed to the channel.** The host edits the look against a resizable preview; the server stores it and broadcasts it to every joined screen, and sends it again to late joiners. The screens need no setup of their own. Each screen fits the text itself, using a binary search on an off-screen copy for the largest font that fits inside percentage paddings (`output/output.js`).

**6. Repeats stay as meaning, not duplicated text.** A section can be marked `x2`, shown on the output as brackets with "x2" around the text, and "repeat chorus" is a reference to the chorus rather than a copy. On export to OpenLyrics or ChordPro the repeats are expanded into repeated sections, and the app says so.

**7. Lossiness is explained before you transfer.** The import/export dialog has a table comparing BaryMusic, OpenLyrics and ChordPro field by field (yes, partial, no, with tooltips). Import has an "Analyze" step with a summary and warnings, always assigns new IDs and never overwrites. The native archive records SHA-256 checksums for media and verifies them on import.

**8. The UI benchmarks the device and drops the glass effect.** For about 0.9 s it nudges up to four backdrop-blurred elements each frame and measures frame times. Below 45 fps, or with more than 35% of frames over 25 ms, it turns blur off and tells the user why (`core/settings.js`). This is a practical answer to old church laptops and cheap tablets.

**9. First-run restore.** On a server with no users, the setup screen offers to restore a whole-instance backup (users, settings, library, setlists, config, media; not sessions) in place of creating the first admin. Moving to a new machine is therefore one upload.

**10. Portable Windows build around a server app.** A console launcher asks three things (language, this computer or LAN, port), prints the LAN addresses to open on other devices, offers a new port if one is taken, and keeps data in `%LOCALAPPDATA%\BaryMusic\` so unpacking a new version does not touch it. The default is localhost only.

**Limits seen in the code**
- On join, the server sends display settings but not the current lyric, so a screen that joins mid-song stays empty until the next cue.
- From reading the code (not tested): the song list needs a login and is skipped on screens 600 px or smaller in either dimension, while a public song's cue carries only IDs. A guest or small-screen receiver therefore appears unable to resolve public lyrics.
- Channels live in server memory, and a channel is deleted when its owner's socket closes.
- SQLite means a single instance only (README).

## Tech stack

**Confirmed**
- Server: Node.js 22+, Express 5, `ws`, SQLite (`sqlite3`), bcrypt, cookie sessions, `express-rate-limit`, multer, sharp, archiver and unzipper, fast-xml-parser, semver. Mostly one file, `server/barymusic.js` (about 4,000 lines), plus `song-metadata.js`.
- Front end: plain JavaScript with no framework, Tailwind CSS 4, i18next, Lucide icons, all vendored locally.
- Tests: `node:test` for transfer formats and related server logic.
- Packaging: multi-stage Alpine Dockerfile with a health check and non-root user; PowerShell script that downloads Node, verifies its checksum and builds the zip; releases carry a `.sha256` file.

**Inferred**
- Designed for LAN use: the README says LAN mode belongs on a trusted network, and the portable launcher serves plain HTTP.
- Phones and tablets are expected clients (pinch-to-zoom, a separate narrow-screen connect flow).
- A one-person project: all releases are by `barypia`, and the 1.0 code arrived in one commit, so earlier history is not public.

## Sources

- https://github.com/barypia/barymusic
- https://github.com/barypia/barymusic/releases/tag/v1.0
- https://github.com/barypia/barymusic/releases/tag/v1.1
- https://github.com/barypia/barymusic/blob/main/README.md
- https://github.com/barypia/barymusic/blob/main/server/barymusic.js
- https://github.com/barypia/barymusic/tree/main/frontend/js
- https://hub.docker.com/repository/docker/barypia/barymusic/general (linked from the README; not opened)
