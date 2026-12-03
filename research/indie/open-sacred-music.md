# Open Sacred Music

Open Sacred Music is a free, MIT-licensed, personal and noncommercial Windows desktop app by GitHub user **hifihedgehog** (USA) for the hymns and music of The Church of Jesus Christ of Latter-day Saints. It is meant to replace the Church's retired Sacred Music app. It is a hymnal player and viewer first and a lyric projector second: it renders notated hymn scores, accompanies the congregation with sampled instruments, plans sacrament-meeting setlists, and shows words full screen on a second display. It runs on Windows 10 and 11 (x64, ARM64, x86) and installs through one unsigned-publisher `Open-Sacred-Music-Setup.exe`. The latest release is **v2.7.5 (2026-12-02)**. The repo was created on 2026-11-29, had about 46 commits and 0 stars when checked, and is not affiliated with or endorsed by the Church. (The README describes the app as "personal, noncommercial".)

## Development history

The whole history spans four days. It was built in very fast, apparently AI-assisted, bursts: the repo has a `.claude` ignore entry and a `tools/l10n/AGENT-BRIEF.md`. Versions below come from commit messages and release tags.

| When | Version | What landed |
|---|---|---|
| 2026-11-29 | "Hymns 2" initial | WinUI 3 app with SQLite library, score processing and a WebView2 viewer. Packaging, CI and docs followed. |
| 2026-11-29 | 2.1-2.2 | Sampled instruments and reflowing music size. "Full hymn" playback: the introduction, then every verse. |
| 2026-11-29 | 2.3-2.4 | Start anywhere, fermatas, final ritardando, save as audio. Practice tracks, media keys and page-turner support, prelude mode, setlist "next song". Offline downloads of all books, a book, favorites or a setlist. |
| 2026-11-29 | 2.5 | Parallel multi-part downloads. Print with chosen size, key, verses and parts. One-file setup installer that installs an MSIX app. |
| 2026-11-30 | 2.6-2.7.0 | Renamed to **Open Sacred Music**. "Church music" page for more collections and languages. Descants. App UI in 135 languages (machine-translated). |
| 2026-11-30 | v2.7.2-2.7.3 | Music-player-style play lists, Windows media controls, first-run books in the app's language. MIT licence and repo polish. |
| 2026-12-02 | v2.7.4 | Instruments can change while playing, audio recovers by itself, presenter "Follow along" syllable highlighting. |
| 2026-12-02 | v2.7.5 | One app icon everywhere (Start, taskbar, search). |

## Features (current version)

- **Library**
  - Bundled and offline: *Hymns* (1985, 341 songs), *Hymns—For Home and Church* (90) and the *Children's Songbook* (268). That is 699 songs, of which 689 have MusicXML.
  - "Check for new songs" adds newly released hymns.
  - Optional "Church music" collections: youth albums, choir, instrumental, General Conference and more, in every language the Church publishes.
  - "My music": drag in MusicXML, PDF, MIDI or MP3 files, or watch a folder.
  - Favorites, recents, ratings, notes and tags.
  - Search covers number, title, first line, any verse line, topic, author, composer and scripture, including CJK, Thai, Lao, Khmer and Burmese substring matching.
  - Typing a number and pressing Enter opens that song.
- **Display**
  - Music reflows to any window size. Other views are words only or the printed page (PDF). An "Original" button restores the written key, tempo, verses and parts.
  - Verse selection, fit-to-screen, Ctrl+wheel size, large print, and white, sepia or dark paper.
  - Transposition to any of 12 keys or by an octave, with accidentals and chord symbols respelled.
  - Melody-only view, show-only-some-parts (women, men, one voice), and soprano/alto/tenor/bass highlighting.
  - Pen annotation, remembered per song and layout.
  - Print or PDF of exactly the configured view, on Letter or A4.
- **Presenter**
  - A second full-screen window for a projector or TV, showing words or music. The main window steps verses and songs, and `B` blanks the screen.
  - Optional "One verse at a time" and "Follow along", which highlights each syllable as it is sung.
- **Playback and practice**
  - "Full hymn" mode plays the book-marked introduction, then every chosen verse with a breath between. The presenter turns to each verse as it begins.
  - Start at any measure or verse. Fermatas are held, repeats, D.C. and codas are followed, and the last verse slows gently.
  - 16 sampled-instrument ensembles (organ, piano, choir, strings, brass quartet and others), or about 50 instruments chosen per part, with adjustable hall reverb.
  - Tempo, count-in, metronome, measure looping, and mute/solo per voice part.
  - Church MP3 recordings with a seek bar. Attached MP3 or MIDI files.
  - Save as audio. Keep-awake.
  - Audio recovers automatically after a device change.
- **Setlists**
  - Meeting roles (opening, sacrament, intermediate, rest, closing hymn) with per-song verses and notes, drag to reorder, and Ctrl+←/→ between songs.
  - "Play as prelude" plays the whole list softly in a loop.
  - Play all / Shuffle behaves like a music player, with an "Up next" queue and Windows media controls and media keys.
  - Programs can be printed, saved as PDF, shared, and exported as `.hymnset` files.
- **Offline and sharing**
  - Bulk download with size estimates, 8 files in parallel and 3 parts per large file. It resumes where it left off, and music/words and recordings can be removed separately.
  - Windows share sheet (picture or link), copy citation, PNG/PDF export, ZIP backup and OneDrive library location.
- **Other**
  - 135-language UI (33 marked rough), with right-to-left mirroring.
  - Light, dark and high-contrast themes, Mica backdrop, and accessible control names.

## Innovative ideas

1. **A presenter driven by a playing score.** In "Full hymn" mode the accompanist plays the printed introduction, then each verse in turn, and the second-screen presenter advances to each verse as it begins. Most worship software only steps slides by hand. Here the playback sequencer acts as the clock for the display, and "Follow along" extends that to per-syllable highlighting. Evidence: README Display and Playback sections, and the v2.7.4 notes.
2. **Notation-aware accompaniment from MusicXML.** The app turns a real score into performance. It holds fermatas, follows repeats, D.C. and codas, and slows at the end of the last verse. It offers 16 ensembles or about 50 instruments per part, mute/solo per voice, and a moving cursor, and instruments can change mid-play. Typical lyric presenters have no music model at all. Evidence: README and `tests/Hymns.Tests/SequencerTests.cs`.
3. **Reflowing sheet music with per-view transformation.** The score is re-laid out for any window. Transposition, melody-only, show-only-some-parts, SATB highlighting and verse selection all re-render the same MusicXML, and print/PDF reproduces exactly that configured view. Pen marks are stored per layout, and line breaks are pinned while marks exist so marks stay attached to their notes. Evidence: `docs/DEVELOPMENT.md`.
4. **Hybrid native and web rendering split.** Native WinUI XAML handles the shell, library and playback, while WebView2 with OpenSheetMusicDisplay only draws, plays and takes pen input. C# prepares the MusicXML and playback data and sends it over (`ViewerHost`, `Web/viewer.js`). The data and logic stay in a UI-free `Hymns.Core`. This reuses a mature music-notation renderer without giving up a native UI. Evidence: DEVELOPMENT.md architecture notes.
5. **Role-aware setlist and a prelude mode.** Setlist entries carry sacrament-meeting roles. The same list can be presented, played as a soft looping prelude, or shared as a printable program. When a hymn ends, the next song opens ready, and page-turner pedals and media keys work. This models the structure of the actual meeting rather than generic slide ordering.
6. **Offline-first with lazy online library.** 699 songs are seeded in the installer, with a SQLite FTS5 index over every verse, person, topic and scripture. The wider Church library downloads per song on first open, or in bulk with parallel segmented, resumable transfers. The code is written to respect the source site's terms: it only fetches when the user asks. Evidence: README Offline and Library sections, and the terms note in DEVELOPMENT.md.
7. **Machine-translated 135-language UI via a scripted pipeline.** Strings go through a translator layer. A tool under `tools/l10n` extracts them, and an agent brief and translator guide let contributors or agents regenerate or fix languages. Right-to-left languages mirror the layout. Weak drafts are labelled in the app. This is an unusual breadth for a one-person app.
8. **Agent-friendly UI testing and distribution.** Unit tests (46 at the last status note) plus UI Automation smoke scripts (`tools/Ui.ps1`, `tools/Snap-Window.ps1`) test the real UI. A single universal setup EXE (a custom WinForms bootstrapper, `Hymns.Setup`) installs a self-signed MSIX across x86, x64 and ARM64.
9. **Pen annotation on the score.** Ink is drawn in the web view with pointer events, and marks persist per song and layout. This is something paper hymnals allow and few presenters do.

## Tech stack

**Confirmed** (README, DEVELOPMENT.md, csproj and source tree):
- C# on .NET 10, WinUI 3 with Windows App SDK 2.7, MVVM via CommunityToolkit.Mvvm, and DI via Microsoft.Extensions.Hosting.
- Solution `Hymns.sln` with `Hymns.App` (UI), `Hymns.Core` (data, music and text logic), `Hymns.Setup` (installer) and `Hymns.Tests`.
- SQLite with FTS5 for the library, bundled seed data (`Seed/`, built by `tools/Build-Seed.ps1`).
- WebView2 with OpenSheetMusicDisplay for score rendering, with `Web/viewer.js` as the glue.
- Sampled instruments (the `Sounds` folder), an MSIX single project bundle, a GitHub Actions `build.yml` workflow, and a self-signed certificate (`HymnsSigning.cer`).
- Design follows the Church's "Eden" web design language: accent `#006184`/`#49CCE6`, 2px corners, serif for titles.

**Inferred:**
- The sequencer and synthesis are done in-process, in `Hymns.Core/Music` or the App audio services, using a sample player. The audio library is not named in the docs I read.
- The presenter window is a second `Window` bound to the same view-model, since the main window steps it.

## Sources

- https://github.com/hifihedgehog/open-sacred-music
- https://github.com/hifihedgehog/open-sacred-music/blob/main/README.md
- https://github.com/hifihedgehog/open-sacred-music/blob/main/docs/DEVELOPMENT.md
- https://github.com/hifihedgehog/open-sacred-music/releases
- https://github.com/hifihedgehog/open-sacred-music/tree/main/release-notes
- https://github.com/hifihedgehog/open-sacred-music/commits/main
- https://api.github.com/repos/hifihedgehog/open-sacred-music
- /home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md (row for Open Sacred Music)
