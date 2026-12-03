# Lyrical

Lyrical is a very small desktop app for projecting song lyrics in church services, written by James Denton (GitHub `jamesgecko`; the name is from the LICENSE file) in Python with PySide (Qt). It is free and open source: the LICENSE file is ISC text, although the readme says "MIT". The code and build notes target UNIX-like systems and Windows, and two commits mention OS X focus and Windows requirements. There are no releases, tags or version numbers. The repository has 67 commits from 2012-07-14 to 2015-09-14 (US Eastern time), and its last push, 2022-12-26, matches a Dependabot branch with an unmerged dependency bump. It is an inactive, unfinished prototype. Everything below comes from reading the source; the app was not run.

## Development history

| When | Version | What landed |
|---|---|---|
| 2012-07-14 | unversioned | Initial Qt Creator setup. |
| 2012-07-17 to 07-27 | unversioned | Model class, check for enough screens, lyrics sent to the projector window, SQLite database class, editor and picker UIs, Makefile. |
| 2012-08 | unversioned | Working picker and controller, database tests, ISC licence, escape handling. |
| 2012-09-12 to 09-15 | unversioned | Tables created on first run, editor saves songs, search results refresh after an edit. |
| 2013-07-10 to 07-11 | unversioned | Readme with the song file format, move into a `lyrical/` package, `make test`, first window test (PR #1). |
| 2015-09-08 | unversioned | PySide installed from pip, error dialog for database failure, projector takes over the projection screen. |
| 2015-09-11 to 09-12 | unversioned | Window titles and icons, projector minimises and restores with the controller, projector hands focus back. |
| 2015-09-14 | unversioned | "Edit" button on the controller, simplified database creation (last commit). |
| 2022-12-26 | none | Dependabot PR #2 (`wheel` 0.24.0 to 0.38.1), still open. |

## Features (current version)

**Control window**
- Two lists: the slides of the selected song, and the songs added for this session.
- Selecting a song loads its slides; clicking a slide sends it to the projector.
- Buttons: Add (opens the picker), Edit, and Remove (present but not connected to anything).
- Escape or closing the window quits the whole app.
- A sample "Amazing Grace" is loaded into the song list at every start.

**Song picker**
- Search box that matches title or lyrics as you type, with a slide preview beside the results.
- Double-click or Add puts a song in the session list; New and Edit open the editor.

**Song editor**
- Title and a plain-text lyrics box; a blank line separates slides.
- Save requires a title and lyrics; failures only print to the console. The Cancel button is not connected.

**Projector output**
- Frameless full-screen window on screen index 1 (the second screen); the app exits if fewer than two screens are present.
- White 40 px text on black, slide text above and song title in a separate box below.

**Storage**
- SQLite file `~/.lyrical/songs.sqlite` with one table: `id, title, lyrics, copyright`.

**Not present**
- No blank or black button, themes, backgrounds, media, Bible, saved service plans, remote control or network features.
- The readme describes a text import/export format but says it is "coming soon"; no code for it exists. The editor has no copyright field.

**Defects visible in the source**
- The final commit removed the `os.makedirs` call, so a first run where `~/.lyrical` does not exist should fail to open the database. Its `except e:` handler would then raise a second error.
- New and Edit in the picker share one handler, so New edits the selected search result when there is one.
- `tests/test_control.py` builds the projector without its required screen number.

## Innovative ideas

Lyrical has no feature that is new to worship presentation software. It is a minimal take on the standard search, queue, click-to-project flow. The points below are small design choices worth noting, not inventions.

**Projector window that refuses focus.** The output window overrides `focusInEvent` so that clicking it raises and activates the control window again (`lyrical_projector.py`; commit "Projector sends focus to controller when clicked"). This keeps keyboard input with the operator even after a stray click on the second screen.

**Output tied to the controller's lifecycle.** The control window's `hideEvent` and `showEvent` hide and show the projector, and closing it quits the app (`lyrical_control.py`). Minimising the controller therefore also clears the projector screen back to the desktop, which avoids an orphaned output window but would be risky mid-service.

**Blank lines as the whole slide model.** A song is one text field, and slides are derived at display time with `lyrics.split('\n\n')` (`model.py`). There are no slide records, verse labels or ordering metadata, so editing is just editing text.

**Portable plain-text song format (planned only).** The readme sets out a file layout of title, copyright line, then one paragraph per slide, "for theoretical easy migration between programs". It was never implemented.

**Two-step go-live.** Choosing a song only fills the slide list; nothing reaches the screen until a slide is clicked (`click_song` and `update_screen`). The picker likewise previews slides without touching the output. This is ordinary behaviour, kept here with very little code.

## Tech stack

**Confirmed**
- Python 2 (`print` statements, `apply()`, `except OSError, e` in history).
- PySide 1.2.2 (Qt 4 bindings), pinned in `requirements.txt`; `wheel==0.24.0`.
- Qt Widgets with `.ui` files from Qt Designer / Qt Creator, compiled by `pyside-uic` through a `Makefile` or `build.bat`.
- `sqlite3` from the standard library, with hand-written SQL.
- `unittest` and `QTest` for tests.
- Output is a `QWidget` holding two `QTextBrowser` boxes styled with a Qt style sheet; line breaks become `<br>`.
- Icon by Sebastian Kraft under GPLv2 (readme).

**Inferred**
- The projector boxes use fixed coordinates from a 640x480 design with no layout manager, so they probably do not stretch to the full resolution of the projector.
- `QTextBrowser.setText` auto-detects rich text, so HTML-like text in a song may be rendered as markup.
- A code comment notes that centred text does not work with these widgets, so lyrics are likely left-aligned.
- No packaging or installer exists; it was meant to be run from source.

## Sources

- https://github.com/jamesgecko/Lyrical
- https://github.com/jamesgecko/Lyrical/blob/master/readme.md
- https://github.com/jamesgecko/Lyrical/blob/master/LICENSE
- https://github.com/jamesgecko/Lyrical/commits/master
- https://github.com/jamesgecko/Lyrical/tree/master/lyrical
- https://github.com/jamesgecko/Lyrical/pull/1
- https://github.com/jamesgecko/Lyrical/pull/2
- https://api.github.com/repos/jamesgecko/Lyrical
