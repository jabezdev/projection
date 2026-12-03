# Bible_Presenter (Tamil Nadu)

Bible_Presenter is a Tamil-first Bible, song and announcement presenter that runs in a browser from a local folder. It is by Navin Raj R (GitHub `navinrajrofficial-hub`), built for the author's church, நல்ல சமாரியன் இயேசு ஜெப வீடு (Good Samaritan Jesus Prayer House), and shared with other Tamil churches. The main app is plain HTML/JavaScript with Windows `.bat` launchers and small local Python and Java helpers. The README calls it free and open source, with use, modification and sharing allowed for churches, but the repository has no LICENSE file. No releases or tags were seen; the latest commit is dated 2026-11-29 (55 commits since 2026-03-10).

## Development history

Dates are commit dates. Groupings are by this research, as there are no versions.

| When | Version | What landed |
|---|---|---|
| 2026-03-10/11 | none | First commit; Tamil songs |
| 2026-03-14 | none | Song staging panel, SongSaver and file-based song editor, "anime" verse style |
| 2026-03-29 | none | Bible fullscreen navigation |
| 2026-04-03/05 | none | Local speech recognition, song queue history with server sync, clap and Amen graphics |
| 2026-04-18 | none | Media slide type |
| 2026-05-03/16 | none | Phone remote page; whisper.cpp voice control server |
| 2026-05-23 | none | AI verse extraction from images, auto-bookmarking, animated background |
| 2026-06-07 | none | Song-group navigation and rainbow slides |
| 2026-07-12 | none | Expanded README, hotkey refinements |
| 2026-08-23 | none | Verse pagination |
| 2026-09-26 | none | Angular rewrite added under `frontend/`, alongside the original app |
| 2026-10-04 | none | Simpler verse paging, better auto-fit |
| 2026-11-29 | none | Latest commits: song database and song history updates |

## Features (current version)

**Slides**
- Slide types: HTML, media (video/image), plain text, and styled verse ("வசனம்").
- Thumbnail list with drag reorder, live preview, insert at position, delete range, bookmarks.
- Autosave to `localStorage`; export/import of all or a range as `.prsn` (JSON), replace or append.

**Bible**
- Bundled Tamil Bible (README credits `aruljohn/Bible-tamil`, MIT).
- Book/chapter/verse picker with typed search, fullscreen verse display with next/previous verse, auto-fit and paging of long verses.
- Spoken reference lookup through a local speech server.

**Songs**
- About 15,300 song entries in a bundled JavaScript file.
- Search by title, number or artist; on-screen Tamil keyboard.
- Fullscreen song workspace: stanza list, chorus tagging, queue, history, in-app song add and edit.

**Presentation**
- Fullscreen overlay with random transitions, go-to-slide, back history, bookmark drawer, song-group navigator, screen wake lock.
- Hotkeys for clap, Amen, fireworks, floating church name and rainbow text.

**Control and extras**
- Phone remote web page (next, previous, back, go to, start, exit, open Bible, effects). The in-app QR prompt is switched off by default (`enablePhoneRemote: false`).
- Voice slide jumping (optional, whisper.cpp).
- Verse extraction from a pasted image using Gemini, OpenAI, Groq or OpenRouter with the user's own key.
- Ready-made HTML title, offering, announcement and occasion pages.

## Innovative ideas

**Chorus-aware song queue generator.** The operator splits a song on blank lines, ticks one stanza as main chorus (M), optionally another as sub chorus (m), and numbers the stanzas. The app builds the full sung order: main chorus first and last, stanzas in number order, and the sub chorus (or else the main chorus) between them. Chorus text can also be typed in by hand (`spAutoGenerateQueue` in `app.js`).

**Per-song arrangement history.** Each time a queue is committed, the arrangement is logged against that song in `song_history.json` and `localStorage`. Later the operator picks a past arrangement from a dropdown and previews, loads, adds or deletes it. This records how this church actually sang the song, separately from the lyrics database.

**Spoken Tamil Bible reference lookup.** Audio goes in 2.5-second chunks to a localhost Whisper server. The parser corrects known Tamil mishearings (for example பரிகாரம் to அதிகாரம், "chapter"), converts Tamil, Tanglish and English number words, matches book names with a loose phonetic key, and uses the positions of "chapter" and "verse" words to assign numbers. If no book is spoken, the currently selected one is assumed.

**Voice slide jumping by content.** A second voice mode transcribes short WAV chunks with `whisper.cpp` set to Tamil, scores the words against the text of every slide, and jumps to the best match at 0.2 or higher. It matches what is said or sung rather than commands, even though the README describes "next slide" style commands. Accuracy was not tested.

**Image or handwriting to verse slides.** A chat-style panel accepts a pasted screenshot, such as a handwritten reference list, sends it to a chosen vision model, and returns a checklist of references. Selected ones are looked up in the bundled Bible and added as slides, so the model supplies references and the scripture text stays local.

**Coding agents as service-prep operators.** The repo ships two agent definitions in `.github/agents/`. One expands Tamil book abbreviations and grouped references from a photo. The other takes a picture of a song sheet or order of service, checks history, then database, then the web, arranges the stanzas in the pictured order, and pushes the slides into the running app by POSTing `import_new_song` to the remote-control server.

**One command channel for phone and automation.** `remote_control_server.py` is a small queue: clients POST `/cmd`, the presenter polls `/poll`, and it publishes `/state` with previous, current, next, bookmarks and all slide snippets. The same channel that serves the phone remote lets an external agent import a whole song and start presenting. No authentication was seen, and it listens on all interfaces.

**Throwaway "temp slides" presentation.** From the song workspace the operator can present a queue, or freshly typed lyrics, at once without adding it to the service deck. The app backs up the deck, swaps in temporary slides and starts presenting. This suits unplanned songs.

**Songs stay grouped in a flat deck.** Committed songs get a group id, position and name on each slide, and the first slide is auto-bookmarked. During presentation a side navigator shows all slides of the current song with lyric previews, and the bookmark drawer works as a list of song starts.

**Slide to Bible jump.** If the live slide is a Bible reference (from stored metadata or a "book chapter:verse" name), one action, also available from the phone, opens it in fullscreen Bible mode. The operator can then keep reading verse by verse past the prepared slide.

**Congregation effects as hotkeys.** C, A, S/F, L and G overlay clapping hands with synthesised clap sound, an Amen/Hallelujah effect, fireworks, a bouncing church name and rainbow text. Several can also be fired from the phone. Mainstream presenters usually handle this with prepared media.

**Self-contained HTML slides.** Verse, lyric and title slides are full HTML documents with their own CSS, canvas animation and auto-fit script, shown in an iframe. A `.prsn` file therefore carries each slide's design with it, at the cost of repeated markup.

**Export collision comparison.** Exports go to a `Church Backup/` folder as dated files. If today's file exists, the user can save a numbered copy, compare the slides, or cancel. The repo commits these backups, so Git doubles as the service archive.

## Tech stack

**Confirmed**
- Vanilla HTML, CSS and JavaScript (`index.html`, `app.js` of about 7,000 lines, `ai_handler.js`, `styles.css`).
- Song and Bible data as JavaScript files; `tamilsongs.db` (SQLite) as the song source.
- Python `http.server` for static files (port 5500), remote control and export (8788), and voice (8123).
- Java `HttpServer` (`SongSaver.java`) to write song edits and history back to files.
- `whisper.cpp` for local speech (voice server, plus `whisper-server` on 8765 for Bible listening).
- Angular 22 and TypeScript rewrite under `frontend/`, with signals-based services and Vitest.
- Windows batch launchers; MediaRecorder, Web Audio and Wake Lock browser APIs.

**Inferred**
- Windows is the only practically supported desktop, given the `.bat` files and bundled `main.exe`; the web code itself should run elsewhere.
- Output is the same browser window made fullscreen on the projector; no separate output window or operator view was seen in the code read.
- The Angular rewrite does not yet replace the original app, since the README and launchers center on `index.html`.
- "Offline" applies to presenting and local speech; AI extraction needs internet, and some HTML slides load Google Fonts.

This review read the source only in part; nothing was run.

## Sources

- https://github.com/navinrajrofficial-hub/Bible_Presenter
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/README.md
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/app.js
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/ai_handler.js
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/remote_control_server.py
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/voice/voice_server.py
- https://github.com/navinrajrofficial-hub/Bible_Presenter/blob/main/LOCAL_ASR_SETUP.md
- https://github.com/navinrajrofficial-hub/Bible_Presenter/tree/main/.github/agents
- https://github.com/navinrajrofficial-hub/Bible_Presenter/commits/main
