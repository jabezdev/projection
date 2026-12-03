# Kinak

Kinak is a free Slovak "liturgical projection program" (`Liturgický projekčný program`) for Catholic parishes: it works out the day's liturgy, suggests what to project, and shows hymns, readings, Vespers, psalm refrains and prayers on a second screen. It is a volunteer project for the parish of Kremnica, published by GitHub user `pkt2021`; the README says it runs during the liturgy in all Kremnica churches (self-reported). Platform: Windows. Licence: MIT; free. UI and content are Slovak. Current version: 3.1; the latest commit is dated 2026-08-29. The repository has no tags or GitHub releases, 0 stars and issues disabled (checked 2026-12-03). The download page is <https://kinakprojekcia.github.io/Kinak/>.

Correction to the earlier lead: there is **no QR phone remote**. The QR code in the app only links to the download page.

## Development history

The repository has 138 commits, mostly web-upload and "aktualizácia" (update) messages, so features cannot be dated from the log. There is no changelog.

| When | Version | What landed |
|---|---|---|
| 2026-07-08 | n/a | Initial commit, first file uploads |
| 2026-07-27 | n/a | README and MIT licence written |
| 2026-08-16 to 08-25 | 3.1 | Repeated re-uploads; `Kinak_v3.1.zip`, program folder and bundled `piesne` (songs) folder added and later removed |
| 2026-08-29 | 3.1 | Latest source upload of `Kinak.py`; `Kinak_v3.1.zip` deleted from the repo |

The GitHub repository object was created on 2026-08-29, later than its oldest commit, so the history was probably pushed from an earlier copy.

## Features (current version)

**Projection**
- Fullscreen borderless output on a chosen monitor, with text colour, font size and fade-in speed settings.
- Automatic font fitting per verse, with a vertical reserve (percentage) and a bottom reserve (pixels) against projector/TV overscan.
- Live preview in the control window; text can be hidden and shown without leaving the song.

**Songs and texts**
- Plain `.txt` files in a `piesne` folder, split into verses; lookup by number (`1` finds `001.txt`, also variants like `001a`) or by name.
- Filters by liturgical season, and a `Večeradlo` (Cenacle prayer meeting) subfolder ordered by file-name prefix.
- Converter that rewrites legacy Windows-1250 files as UTF-8.
- Built-in helper window for editing texts.

**Liturgical engine**
- Computes Easter, Advent and the other movable dates, Sunday cycle A/B/C, weekday cycle I/II and Psalter week I-IV for the Slovak calendar.
- Handles precedence, transferred solemnities, omitted celebrations and vigils.
- Directory window (hymn recommendations by day) and Celebrations window with season filters.

**Downloads (on demand, then offline)**
- Mass readings from lc.kbs.sk; Vespers from breviar.kbs.sk.
- Psalm refrains in bulk, by month, season, week or feast for a chosen year.
- Reformatting of downloaded readings into projection-sized blocks.

**Controls**
- `+`/`-` or arrows for next/previous verse (numpad included), Enter to show or hide, Backspace to erase the number and blank the screen, Esc to close.

**Not found:** phone or web remote, images or video, stage display, NDI/OBS output, Bible search, cloud sync, service playlist editor.

## Innovative ideas

**1. The calendar is the playlist.** Instead of an operator building a service order, the app computes the liturgical day from the date and derives what is needed. The main title states relations such as "3rd day of the Easter octave" or "5th day after Ash Wednesday" (`zostavit_casove_vztahy_titulku`). The stated goal is that everything is ready in two clicks before Mass.

**2. A status bar that explains the day.** `zostav_text_status_baru` shows the psalm-refrain codes to use, the breviary Psalter week, any vigil, and why something differs from usual: a solemnity moved from or to this date, a celebration omitted this year, or a Sunday outranking a feast. This turns calendar rules into plain notes the volunteer can act on. Each part can be toggled in settings.

**3. Hymn suggestions keyed to the day.** A built-in table (`DIREKTORIUM_DATA`) maps day codes such as `2AD` or `25C1` to recommended numbers from the JKS Slovak Catholic hymnal, taken from the official directory. Choosing a psalm file can load the matching recommendations, and clicking one loads that hymn.

**4. Short codes as the data model.** Liturgical days have compact codes (`1AD`, `PS`, `VG`, `3VN`, `25C2`, `1L`-`12L`) that double as file names for psalm refrains. The same code links calendar, files, directory recommendations and downloader, with no database. The `1L`-`12L` monthly set is always offered as a fallback when the suggested codes have no suitable psalm.

**5. Bulk prefetch of a whole year.** Rather than downloading only today's text, the operator can fetch psalm refrains for a chosen year by category; the code searches nearby years to find a date that actually occurs for each slot (`_roky_podla_blizkosti`). It reuses one HTTPS session, has a circuit breaker for server outages, backs up existing files first (`_BackupManager`) and reports failed codes. The parish can then work without internet.

**6. Web pages turned into projection scripts.** The scrapers do more than copy text: Vespers are reformatted into verses, with antiphons and responsories handled, and lines are marked `[L]`/`[P]` (left and right choir) for antiphonal recitation, plus `V./R.` (`oznac_chory`). The choir marks stay in the file and can be hidden at projection time by a setting. Readings get a separate pass that splits them into blocks of about 180 characters with the psalm refrain re-inserted (`upravit_citania_pre_projekciu`, `vloz_dalsi_refren`).

**7. Type a number, press Enter.** The input field auto-loads as digits are typed, so a hymn number announced in church is all the operator needs. Backspace both edits the number and immediately blanks the projection, which stops the old hymn staying on screen while the next is selected.

**8. Overscan reserves instead of layout design.** There is no slide editor; legibility is handled by two numbers, with suggested values in the app for projector, TV and monitor. This suits parishes with mixed, poorly calibrated displays.

**9. Calendar correctness as the test suite.** The repository holds many pytest files that check liturgical calculations year by year up to 2050, collision cases, parsers against saved lc.kbs.sk HTML fixtures, and projection formatting. For a one-parish volunteer tool this is unusually thorough. The tests were not run for this research.

## Tech stack

**Confirmed**
- Python, one source file `Kinak.py` of about 16,900 lines, using mixins for the main window.
- Tkinter/ttk UI and projection window.
- `requests` (with urllib3 retry) and BeautifulSoup for scraping; all optional imports, so projection works without them.
- `screeninfo` for monitor detection.
- PyInstaller one-file, windowed build (`Kinak.spec`, UPX on).
- Config as JSON and a diagnostics log under `%LOCALAPPDATA%\Kinak\`; atomic file writes; rotating log handler.
- pytest test suite.
- `index.html` is a static download page.

**Inferred**
- Single developer, given the commit style and single-file layout.
- Distributed as a zip with `Kinak.exe` beside a `piesne` folder (the README describes this; the zip is no longer in the repo).
- Windows only in practice: Python and Tkinter are portable, but paths, packaging and monitor imports target Windows.

**Cautions**
- Readings and Vespers depend on scraping two third-party sites, so markup changes can break downloads. The README says the content is not part of the program and is fetched for the parish's own use.
- Song texts are supplied by the user.

## Sources

- <https://github.com/pkt2021/Kinak> (README, `Kinak.py`, `Kinak.spec`, `cmd.txt`, `LICENSE`, `index.html`, `tests/`, commit history, repository metadata via the GitHub API)
- <https://kinakprojekcia.github.io/Kinak/> (address taken from the source; page content not reviewed)
- <https://lc.kbs.sk> and <https://breviar.kbs.sk> (data sources named by the project; not reviewed)
