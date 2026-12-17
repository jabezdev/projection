# Branch group-09-data

Status: done. Base: `main` at 874aa06 (v0.5.0). Checks: `bun run check` and `bun run test:rust` green with zero warnings; `cargo xwin check --target x86_64-pc-windows-msvc -p app` green.

## Goal

Move data in and out of PALTO without losing it: import songs from other presenters, clean up pasted lyrics, export songs, share a whole service or a theme as one file, restore a backup, choose where the data lives, and run a portable copy from a folder or USB stick.

## Features covered

| Feature | Research | Status |
|---|---|---|
| Song importers | [import-formats](research/features/import-formats.md) | partial |
| ChordPro and chord sheets | [chordpro-import](research/features/chordpro-import.md) | partial |
| Smart paste | [smart-paste](research/features/smart-paste.md) | built |
| SongSelect files | [ccli-songselect](research/features/ccli-songselect.md) | built (files only) |
| Song export | [export-formats](research/features/export-formats.md) | partial |
| Service packages with media | [service-packages](research/features/service-packages.md) | built |
| Restore from backup | [backup-restore](research/features/backup-restore.md) | built (restore; backups already existed) |
| Data folder location | [data-location](research/features/data-location.md) | built |
| Portable install | [portable-install](research/features/portable-install.md) | built, untested on Windows |
| Theme files | [theme-sharing](research/features/theme-sharing.md) | built |

Skipped inside those features, on purpose: EasyWorship 2009 (Paradox) databases, PowerPoint, PDF, Word and image (OCR) imports, VideoPsalm, MediaShout, Holyrics, Quelea, SongPro and the other long-tail formats; chord storage (the model has no chords on `main`); PDF, PPTX, CSV and HTML export; in-app SongSelect login; password-protected backups; cloud backup folders; service (playlist) imports from other presenters.

## What was built

**New crate `desktop/crates/interchange`** (pure Rust, no Tauri, 63 tests). One job per file:
- `headings.rs`, `sheet.rs`, `chords.rs`, `paste.rs`: the smart paste engine. Headings in English, Spanish, Indonesian, Russian and more ("Verse 1", "1 Verse", "Chorus x2", "Koro", "Estrofa 3"); chord lines, inline `[G]` chords and tab lines removed; SongSelect footers turned into authors, copyright, year and CCLI number; `Title:`/`Key:`/`Author:` header lines; numbered stanzas; unlabelled paragraphs between headings become verses. Output is the editor's own `[Heading]` sheet text, so the editor, the importers and the exporters all speak one format. `sheet.rs` is a Rust port of `song/sheet.ts` (same auto-detect of chorus, pre-chorus and bridge).
- `chordpro.rs` (reader and writer), `songselect.rs` (`.usr`), `opensong.rs`, `songbeamer.rs` (`.sng`), `openlp.rs` (`songs.sqlite`), `easyworship.rs` (6/7 `Songs.db` plus `SongWords.db`), `propresenter.rs` (`.pro6` XML, `.pro` protobuf, `.probundle` zip), with `protobuf.rs` (a 60-line wire reader) and `rtf.rs` (RTF to text).
- `detect.rs`: picks the reader by extension and content, opens zips of songs (caps: 64 MB a file, 1 GB total, 5000 entries), gives each result a source name, and makes the duplicate fingerprint.
- `export.rs`: OpenLyrics, ChordPro and plain text, one file per song or a zip.
- `package.rs`, `archive.rs`: the `.paltoservice` zip (manifest, service, songs, themes, media list, media and slide images by SHA-256) with safe-name checks and streaming extraction.
- `theme_file.rs`: the `.paltotheme` zip (manifest, theme, image layers).
- `restore.rs`, `relocate.rs`, `location.rs`: staged restore, path rewriting, data folder resolution and copy, portable detection.

**App (`desktop/crates/app/src`)**: `commands/import_songs.rs`, `export_songs.rs`, `service_packages.rs`, `restore.rs`, `data_folder.rs`, `theme_files.rs`, `dialogs.rs` (thin Tauri wrappers); `library/packages/` (service package export and import against the repository, 3 tests); `startup/data_folder.rs` (resolves the folder, applies a staged restore, shows notices); `settings::locate`. `import_openlyrics` is replaced by `import_songs` (OpenLyrics is one of its formats).
**Persistence**: `SCHEMA_VERSION` made public, `Repository::import_records` and `insert_songs` (atomic, marked for sync).
**Frontend (`src/data/` plus small additions in existing places)**:
- Library: Add menu "Import songs…" (replaces "Import OpenLyrics…"), a new "Export" menu in the header (all songs as OpenLyrics, ChordPro or text), an "Export" menu on a selected song, and an import report dialog.
- Song editor, Words page: pasting multi-line text is cleaned; a one-line note says what changed, with Undo and Keep. Title, authors, key and copyright are filled only when empty.
- Service menu: "Export package…", "Export package without media…", "Import package…" (also an "Import" button in the service list footer, so it works with no service loaded).
- Themes: "Import" and "Export" buttons in the existing button bar.
- Settings, System: "Restore backup…" next to the backup buttons; a new "Data folder" box; the update box explains portable copies.
- Tools: `desktop/tools/build-portable.sh` (also run by `build-windows.sh`, attached by `release.sh` and the CI release).

## Decisions and assumptions

- **One text format for everything.** Importers produce a `Draft` (title, credits, sections, arrangement, notes); anything text-like is turned into the editor's `[Heading]` sheet and parsed once. Alternative: a parser per format straight to sections, which would have duplicated the heading logic seven times.
- **Imports never overwrite and never prompt per song.** New ids always. A song whose normalised title and words match one in the library is skipped and listed in the report. Alternative: a "replace or keep both" prompt per duplicate, too slow for a 4000-song library and hostile to a volunteer.
- **Songs are inserted in one transaction after all files are parsed**, so a bad import never leaves half a library and parsing does not hold the database lock.
- **Chords are read and dropped, with a note** ("Chords were left out of 12 lines"). `main` has no chord field. When group 5 merges, change `strip_inline` and the ChordPro reader in one place (`chordpro.rs`, `chords.rs`) to keep them.
- **Restore and data folder changes take effect at the next start** (ARCHITECTURE 17). Restore copies the backup database into `restore-pending/`, checks integrity, the schema version and the tables, then PALTO restarts and swaps the files before opening the database. The old library and settings are copied to `backups/before-restore-<time>/` first. Alternative: swapping a live database, which locks files on Windows and risks a half-restored library.
- **Restart is refused while outputs are shown** (same rule as updates).
- **Backups record the data folder** (new `data_dir` key in `manifest.json`, older backups simply lack it). On restore, media paths under the old folder are rewritten to the new one; backups still hold only the media list, so missing files show in Library, Missing, with the existing "Find them in a folder" button.
- **Data folder change copies, never moves.** The database is copied with `VACUUM INTO`, paths inside the copy are rewritten, the pointer file `data-location.json` is written in the default folder last, and the old folder is left alone. The target must be empty. If a chosen folder is gone at startup (USB unplugged), PALTO starts on the default folder and shows a centred popup saying so, instead of silently showing an empty library.
- **Order of data folder sources**: `PALTO_DATA_DIR`, then portable, then the chosen folder, then the default (with the old `com.tauri.dev` fallback).
- **Portable is a marker file** `portable.txt` beside the program; data goes to `PALTO-data` beside it. The zip does not contain `PALTO-data`, so unpacking a new zip over the folder keeps the library. Portable copies do not self-update (the updater would run the installer): the update box says to download the new zip. Alternative: a PortableApps launcher, which is a separate packaging chain.
- **Service packages**: songs are included as the version the service uses (pinned versions are respected), Bible passages stay references (ARCHITECTURE 11), capture sources are dropped (device-only, ARCHITECTURE 9), looks are not packed. Media is matched by SHA-256 against files of the same size already in the library, so re-importing the same package adds nothing. Existing songs with the same title and words are reused and per-service arrangements are re-pointed by section position. Imported services always get a new id and are not loaded automatically (the dialog has "Open the service").
- **Media left out** ("without media"): the media entries stay in the package; on import those items become empty text items rather than broken media, and the dialog lists the files to bring.
- **Theme files** are zips so image layers travel; fonts do not (licences), and the import message lists the fonts to install.
- **Smart paste runs in Rust through `clean_lyrics`**, called from the editor paste handler, instead of a second TypeScript copy. In the browser sandbox (`dev:ui`) the paste is left raw.
- **Format choices for export**: OpenLyrics (what OpenLP and most others read), ChordPro (what the chord apps read), plain text with a header (round-trips through the paste engine). PDF and PPTX are skipped: they need page layout and fonts, a different job.
- **No account integration for SongSelect**: CCLI has no open API (FreeShow, OpenLP and ProjectOn all report the in-app login breaking). Files and pasted text cover it.

## Not done and follow-ups

- Nothing here has been run against real files from the other programs. EasyWorship (`Songs.db` and `SongWords.db` column names and RTF layout), ProPresenter 7 (field numbers taken from the community `greyshirtguy/ProPresenter7-Proto` schema) and OpenLP are built from published documentation and importer code, with fixtures made by hand in the tests. First job on the church PC: import a real EasyWorship library, a few `.pro` files and an OpenLP `songs.sqlite`, and fix whatever differs.
- "Use the default folder again" is not offered (choosing the default folder is refused because it is not empty). Delete `data-location.json` from the default folder by hand for now.
- A data folder change does not carry edits made between the copy and the restart.
- Group 5 (song model): keep chords from ChordPro, OnSong and ProPresenter chord charts; add chords to the ChordPro writer.
- Possible later: PowerPoint, PDF and Word lyrics import, more formats (VideoPsalm, MediaShout, Quelea), service imports from other programs, PDF export of songs and the order of service, password-protected backups, media inside backups, a backup picker for the automatic ones.

## How to test by hand on the church PC

1. Library, Add, Import songs…: pick a SongSelect `.txt` and `.usr`, a `.cho`, an OpenSong file with no extension, an OpenLyrics `.xml`. Check parts, order, authors, CCLI. Import the same files again: all listed as skipped.
2. Import an EasyWorship `Songs.db` (the `SongWords.db` must sit next to it), a ProPresenter `.pro`, `.pro6` and `.probundle`, and an OpenLP `songs.sqlite`.
3. Song editor, Words: paste a chord sheet from a website, and a SongSelect copy; check the note, then Undo.
4. Export one song and all songs in each format; open the files in Notepad; import them back.
5. Service menu, Export package; copy the file to another computer (or another data folder with `PALTO_DATA_DIR`), Import package; open the service and play the videos. Repeat without media.
6. Settings, System, Restore backup…: pick a backup, confirm, check the popup after restart and the `backups\before-restore-*` folder.
7. Settings, System, Data folder: change to an empty folder on D:, restart, check media still plays; unplug the drive, start PALTO, check the popup.
8. Run `desktop/tools/build-portable.sh` after a Windows build; unzip the result to a USB stick, start `PALTO.exe`, check `PALTO-data` appears and Settings shows the portable text.
9. Themes: export a theme, import it on another computer.

## Merge notes

- Base: `main` 874aa06. Adds the crate `crates/interchange` (workspace members in `desktop/Cargo.toml`, dependency in `crates/app/Cargo.toml`) and a lockfile update.
- Likely conflicts: `ARCHITECTURE.md` (line 17 will clash with other groups adding decisions; renumber), `ROADMAP.md` line 9, `crates/app/src/commands/mod.rs` (handler list and module list), `crates/app/src/startup/mod.rs` (the data folder lines at the top of `run`), `crates/app/src/settings.rs` (`data_dir` is now `locate`), `crates/app/src/system/updates.rs` and `backup.rs`, `persistence/src/repo/mod.rs`, `screens/library/LibraryScreen.tsx` and `Inspector.tsx`, `columns/rundown/service-menu/ServiceMenu.tsx` and `ServicePopover.tsx`, `screens/themes/ThemesScreen.tsx`, `screens/settings/system/SystemSettings.tsx`, `screens/song-editor/words/WordsPage.tsx`, `ui/Icons.tsx` (new `export` icon), `styles/index.css`.
- Group 5 (chords) touches the same song-editor and `protocol::model` areas: the importers build `Section` values directly, so a new optional field there needs no change here.
- Released wire formats are unchanged: no Convex, `/feed/v1` or `protocol` type was touched. The backup manifest gained one optional key.
