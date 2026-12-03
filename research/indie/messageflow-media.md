# MessageFlow Media

MessageFlow Media is a free, offline Windows 10/11 (64-bit) operator and projection app for sermons, Bible verses and songs, in English, French and Kiswahili. The developer is Josue Kabuya (`josuekb09`, South Africa per our candidate list), who says they serve on their church's media desk. Its core library is the sermons of William Branham ("Brother Branham") and the publications of Ewald Frank ("Brother Frank"), so it is built for churches of that tradition, though it also does Scripture and songs. The source is public (C#), but there is no open-source licence: [NOTICE.md](https://github.com/josuekb09/messageflow-media/blob/main/NOTICE.md) allows free church use and forbids sale, ads, subscriptions and fundraising. The current version is **v1.0.11** (2026-11-22). The installer is about 697 MB, and the installed app and library take about 2 GB. At the time of research the repo had 141 commits and 1 star.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-06-27 | MVP | Sermon import, paragraph search, projection, Quick Project mode, backup/restore |
| 2026-06-29/30 | pre-release | Bible module (KJV) and Bible favourites |
| 2026-07-06 | pre-release | Songs imported from local PowerPoint files |
| 2026-07-08 | v1.0.0 | First public free release |
| 2026-08-09 | v1.0.1 | Branding, Brother Frank publications, size controls, multi-display |
| 2026-08-22/24 | v1.0.2–1.0.3 | French and Swahili UI and content, hymn books, website |
| 2026-09-06 | v1.0.4 | Localised Bible book names kept in the search bar |
| 2026-09-26 | v1.0.5 | Frank library repair, light theme, stall fixes |
| 2026-10-23 | v1.0.8 | Startup rebuild bug fixed, per-screen auto-fit, safer install folder (1.0.6/7 never published) |
| 2026-10-25 | v1.0.9 | Whole library audited against source files, projector hot-plug |
| 2026-11-15 | v1.0.10 | Smoother Bible search, centred auto-fit |
| 2026-11-22 | v1.0.11 | 798 new transcriptions, French line-break typography |

## Features (current version)

**Library**
- Branham sermons: 1,206 English, 416 French, 622 Kiswahili.
- Frank documents: 148 English, 700 French.
- Bibles: KJV, Louis Segond 1910, SWHULB.
- Songs: 357 English, 499 French hymns, 281 Swahili.

**Search and operation**
- Full-text sermon search filtered by language; also by title, sermon code, year or paragraph number. Search within the open sermon with next/previous match.
- Bible reference and keyword lookup, with localised book names. Song search by title or lyric.
- Favourites and projection history.
- `Ctrl+F` search, `Ctrl+P` project, `Ctrl+1..5` library tabs, arrows to move, `Ctrl` +/-/0 for text size.

**Output**
- Operator window plus a separate projection window; F11 toggles fullscreen, Esc closes.
- Auto-fit with A-/A+/Auto, and automatic "1 of 2" continuation pages.
- Reacts to a projector being plugged in or removed.
- French hymns repeat the refrain after each verse.

**App**
- UI in English, French and Kiswahili; dark and light themes.
- Import tools for local PDFs, Bible CSV and content sources; admin and backup tools.
- No account, ads or telemetry claimed; internet is needed only for the download.
- Website with a feedback form and opt-in release emails.

**Not found in the README, releases or source tree:** stage display, remote control, NDI or stream output, video or image backgrounds, service playlists. Mobile apps exist only as a [plan](https://github.com/josuekb09/messageflow-media/blob/main/docs/MOBILE_APP_PLAN.md).

## Innovative ideas

### Paragraph parity with the printed book
Sermon paragraphs are numbered as in the printed books, so when a minister says "paragraph 36", the screen shows the same one. For 1.0.9, 1,262 documents were re-cut on the printed numbers, and a re-cut was accepted only if it kept exactly the same words in order with no number gaps. This treats the paragraph number as a stable, citable address for long-form text, much as chapter and verse work for the Bible. It is not complete: some documents kept their old numbering, and Frank publications have no printed numbers (per the audit).

### Auditing the whole bundled library against its sources
The [source accuracy audit](https://github.com/josuekb09/messageflow-media/blob/main/docs/SOURCE_ACCURACY_AUDIT.md) compared 2,294 PDFs, 1,137 songs and 93,373 verses using readers independent of the app's importers (`pdftotext`, `python-pptx`). It found running page heads inside paragraphs, words glued where an em dash was lost, and dropped opening words. It publishes before/after error counts and lists what is still wrong, which is unusual honesty about content quality.

### Corrections as guarded, reviewable data patches
`tools/ApplySourceCorrections` applies a JSONL list of fixes, each carrying the exact text currently stored. If any stored text differs, the whole transaction is rolled back, and without `--apply` it is a dry run. It never creates text and recomputes the search columns with the importers' own normalisers.

### Exhaustive projection-fit verification on real content
`tools/VerifyLibraryProjectionFit` renders library text through both the layout engine and the real projection window across screen sizes and DPI settings. It checks for overflow, text below the readable minimum, changed or reordered words, merged song lines and correct A+/A-/Auto behaviour. For 1.0.11 the developer reports 161,216 layout configurations and 212,310 window page checks with 0 failures.

### Fit rules that protect words and readability
The auto-fit engine has a readable floor (sermon text at least 6.5% of stage height) and splits longer paragraphs into continuation pages at sentence boundaries instead of shrinking. It measures the widest word so that none is cut. A+ is capped at the largest size that fits, and each new section or paragraph resets to its own best fit, so one A- does not carry over.

### One "next" key across pages and paragraphs
Right first advances through continuation pages and then moves to the next paragraph; Left reverses. The same works from the projection window with arrows, Space and Backspace. The operator does not need to know where a long paragraph was split.

### Language-aware typography applied only at display time
French text keeps `: ; ! ? »` with the preceding word, and `«` with the following one, by swapping in no-break spaces at layout time. Stored text stays byte-exact, and private-use markers carry the protection through the text cleaner.

### Language selects the whole content set
Choosing English, French or Kiswahili switches sermons, Bible and songbook together, and French documents never mix into English search. The release notes say a language switch either completes or returns fully to the previous language.

### Fail-safe: never put substitute or empty text on screen
If a favourite or history item no longer exists, nothing is projected, the screen is left unchanged and the operator sees why. Errors appear only on the operator desk, and the app and projection keep running.

### Safe handling of display changes
Display-change events are debounced for 1.5 s while Windows settles. The projection then goes fullscreen on the projector, or drops to a normal window on the operator screen if the projector was unplugged. This avoids a borderless topmost window covering the controls.

### Ordinary but thoughtful distribution touches
The installer needs no admin rights, suggests the local data drive with the most free space and warns about OneDrive folders. Release emails are triggered by a GitHub Actions workflow, which records announced tags in Supabase so a version is not emailed twice.

## Tech stack

**Confirmed** (source and project files)
- C#, .NET 10; WPF desktop app, with Windows Forms also enabled.
- SQLite through EF Core 10, with FTS5 full-text indexes.
- PdfPig for PDF import; Microsoft.Extensions.Hosting and DI.
- Projects: App, Core, Data, Search, Importer, tests, and many one-off C# tools; Python audit scripts.
- Inno Setup installer.
- Website: Next.js on Vercel, with Supabase for the announcement list; GitHub Actions for release emails; GitHub Releases hosts the installer.

**Inferred**
- Projection is a second WPF window positioned on the target display, with no separate rendering engine (from `ProjectWindow` and `ProjectionDisplayService`).
- The installer is not code-signed (the README tells users to click through SmartScreen).
- Development is by one person, possibly AI-assisted (`website/CLAUDE.md` and `AGENTS.md` exist).

**Caveats**
- Rights to the bundled sermon content are stated only as "permission or allowed free-use conditions"; the app is not affiliated with Voice of God Recordings.
- Test and verification figures are the developer's own; nothing was built or run for this profile.

## Sources

- https://github.com/josuekb09/messageflow-media (README, RELEASE_NOTES.md, NOTICE.md, source tree, commit log)
- https://github.com/josuekb09/messageflow-media/releases
- https://github.com/josuekb09/messageflow-media/blob/main/docs/SOURCE_ACCURACY_AUDIT.md
- https://github.com/josuekb09/messageflow-media/blob/main/docs/MOBILE_APP_PLAN.md
- https://www.messageflow.tech
- https://messageflow-media.vercel.app
