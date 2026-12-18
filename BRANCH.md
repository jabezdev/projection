# Group 21: Bible extras (`group-21-bible`)

Status: done

## Goal

Extend PALTO's existing `bible` crate, Bible dialog (`Ctrl+B`), Bible looks, and native wgpu renderer with full-text search operators and scopes, recent and favourite passages, live verse stepping and appending, red letter and verse-number styling, versification alignment for parallel translations, a curated offline-downloadable Bible catalogue, and online plus licensed Bible support, while preserving Architecture Decision 11 (passages are stored as references and translation IDs; licensed text never leaves the computer).

## Features covered

- [Full-text search](research/features/bible-search.md): **built** (quoted phrases, `-exclusions`, `OR`/`|`, diacritic folding, CJK substring support, OT/NT/Book/All scopes, search across all installed Bibles, cached folded index, forgiving reference lookup with "Interpreted:" feedback).
- [Recent passages and favourites](research/features/bible-history.md): **built** (SQLite-backed recent history capped at 50 deduplicated entries, pinned favourite passages with one-click star toggle in the Bible dialog, and pinned favourite translations sorted first).
- [Verse stepping](research/features/bible-stepping.md): **built** (previous/next verse crossing chapter and book boundaries, append next verse, shrink end, chapter stepping, exposed in the Bible dialog, `BibleCard` in the operator stream, and global `Ctrl+Arrow` / `Ctrl+Shift+Arrow` shortcuts).
- [Red letter and verse-number styles](research/features/bible-formatting.md): **built** (red-letter import for OSIS, USFM, Zefania, and USFX plus KJV whole-verse fallback; hidden, superscript, inline, and bracketed verse numbers; custom red-letter and verse-number colors; top/bottom/hidden reference placement; translation abbreviation toggle; multi-verse packing 1 to 5 verses per slide; rendered natively in `render_engine` and mirrored in `SlidePreview`).
- [Versification](research/features/versification.md): **built** (English/KJV, Synodal/LXX, Vulgate, and Hebrew/Luther schemes; automatic detection from chapter and verse counts on import; manual override in Settings; aligned parallel lookups with dual-address captions when numbering differs).
- [Download catalogue](research/features/bible-download.md): **built** (curated 15-Bible public-domain/CC0 catalogue across 10 languages with copyright shown before download, streaming download with progress events, SHA-256 verification when pinned, atomic `.tsv.gz` install, plus OpenSong XML, Beblia XML, and USFX XML importers).
- [Online Bible sources](research/features/bible-online.md): **built** (HelloAO free API, Crossway ESV API with church key, and API.Bible with church key; local 28-day chapter cache; interactive on-demand fetch in lookup with zero network calls during live service resolution).
- [Paid and licensed Bibles](research/features/bible-paid.md): **partial** (offline `.palto-bible` ZIP pack format with `manifest.json` license/copyright/publisher metadata, local-only storage without cloud sync, mandatory translation abbreviation retention on slides, and church-key access via ESV API / API.Bible; commercial in-app billing and publisher store contracts remain outside the open-source desktop repo).

## What was built

### `bible` crate
- `desktop/crates/bible/src/versification.rs`: `Versification` enum, chapter-length heuristic detector (`detect_versification`), bidirectional English/Synodal/Vulgate/Hebrew verse mapper (`map_verse`), wired into `passage.rs`, `bible.rs`, and `store.rs`.
- `desktop/crates/bible/src/search.rs`: query parser (phrases, negation, `OR`, prefix and CJK matching), `SearchScope`, multi-translation `search_bibles`, and `OnceLock`-cached folded text in `bible.rs`.
- `desktop/crates/bible/src/reference.rs`: forgiving reference normalization (`jn 3 16`, `John 3v16`, `John 3:16-`, `Gen 1:1-2+5`).
- `desktop/crates/bible/src/step.rs`: `step_reference` supporting `PrevVerse`, `NextVerse`, `AppendNext`, `ShrinkEnd`, `PrevChapter`, and `NextChapter` using binary search over the translation's actual verses.
- `desktop/crates/bible/src/red_letter.rs`, `import/{osis,usfm,zefania,extra_xml,mod}.rs`: Words of Christ extraction (`<q who="Jesus">`, `\wj`, `<STYLE>`, `<J>`, `<wj>`), optional 5th `.tsv.gz` column, KJV whole-verse fallback table, OpenSong/Beblia/USFX importers, and `.palto-bible` pack manifest import.
- `desktop/crates/bible/src/catalogue.rs` and `desktop/fixtures/bible-catalogue.json`: bundled public-domain/CC0 catalogue.
- `desktop/crates/bible/src/online_cache.rs`: local `online-sources.json` config, 28-day chapter cache in `online-cache/`, and JSON parsers for HelloAO, ESV API, and API.Bible.

### `persistence`, `protocol`, `core_engine`, `render_engine`
- `desktop/crates/persistence/src/repo/bible_history.rs` and `schema.rs` (schema v6): local `bible_recent` and `bible_favourite` tables (storing references and translation IDs only) plus favourite translation order in `app_meta`.
- `desktop/crates/protocol/src/{output_config/mod.rs,output_config/bible_look.rs,model/look.rs,library.rs,program.rs}`: optional `TextSpan`/`TextSpanKind` on `SessionItemKind::Text` and `ProgramState`, plus optional scripture formatting fields on `OutputConfig` and `LOOK_KEYS`.
- `desktop/crates/core_engine/src/engine/selection.rs`: forwards `active_spans` and `active_parallel_spans` into `ProgramState`.
- `desktop/crates/render_engine/src/{text/layout.rs,paint/draw_list.rs,paint/batching.rs,scene/style.rs,scene/mod.rs,main_scene/fit.rs,main_scene/renderer.rs}`: per-glyph color styling (`Normal`, `RedLetter`, `VerseNumber`), crisp superscript layout (62% rasterized size raised on the baseline with adjusted advance), `CaptionPosition` (bottom/top/hidden), and span-preserving `split_to_fit`.

### `app` backend and React control panel
- `desktop/crates/app/src/library/{bibles.rs,scripture_format.rs,bible_download.rs,bible_online.rs,fit.rs}`: Tauri commands for lookup, search, recents, favourites, stepping, catalogue downloads, online source browsing/caching, license metadata, and live slide formatting in `Fitter`.
- `desktop/crates/app/frontend/src/modals/bible/{BibleDialog.tsx,SearchBar.tsx,SlidesPanel.tsx,SavedPassages.tsx,bible.css}`: unified reference/search box with interpreted-reference hint, search scopes and All Bibles toggle, Browse/Recent/Favourites tabs, favourite star button, and verse-step strip.
- `desktop/crates/app/frontend/src/columns/lyrics/stream/BibleCard.tsx`, `app/App.tsx`, `app/useShortcuts.ts`: live `Prev`, `+ Verse`, `Next` buttons in `BibleCard`'s `ItemBar` and `Ctrl+Arrow` / `Ctrl+Shift+Arrow` stepping shortcuts.
- `desktop/crates/app/frontend/src/screens/settings/{BibleSettings.tsx,BibleCatalogue.tsx,BibleOnline.tsx,BibleLooks.tsx}` and `song/SlidePreview.tsx`: catalogue downloader, online API key & browser panel, licensed Bible guidance, versification picker, favourite-Bible pinning, and Scripture formatting controls in Bible Looks.

## Decisions and assumptions

- **Cached folded verse vectors instead of SQLite FTS5:** Pre-folding a loaded `Bible`'s ~31k verses once in memory via `OnceLock` keeps startup cost zero, avoids duplicating licensed text into SQLite, keeps `.tsv.gz` as the single storage format (Decision 11), and finishes full-Bible searches in a few milliseconds on the Ryzen 3 2200G target. Alternative not taken: SQLite FTS5 tables, which would duplicate Bible text on disk and complicate license cleanup.
- **Structured `TextSpan` sidecar instead of inline markup strings:** Carrying red-letter and verse-number ranges in optional `spans`/`parallel_spans` fields keeps `active_text`, confidence output, and `/feed/v1` OBS feed completely clean plain text without stripping logic everywhere. Alternative not taken: embedding HTML or custom escape tags inside slide strings.
- **Interactive online fetch, synchronous cache-only live resolution:** `bible_passage` fetches missing chapters for online translations with an 8-second timeout and writes them into a local 28-day cache; `persistence::resolve_service` only reads local files and cache synchronously so a live service can never stall on church Wi-Fi. Alternative not taken: blocking `resolve_service` on HTTP requests.
- **Reference-rewriting for live verse stepping:** Stepping updates the `ItemContent::Scripture.reference` through the normal save queue rather than mutating resolved slides directly. This keeps Decision 11 intact, gives free undo/redo (`Ctrl+Z`), and stays consistent with cloud sync. Alternative not taken: ephemeral engine-only slide overrides that would diverge from the saved service item.
- **KJV whole-verse red-letter fallback:** Bundled `kjv.tsv.gz` was imported from plain OSIS without `<q who="Jesus">` tags; a compact table of whole-verse Words of Christ ranges lets operators see red letter immediately out of the box without inflating the repo, while imported OSIS/USFM/Zefania/USFX Bibles preserve their exact sub-verse markup. Alternative not taken: replacing `kjv.tsv.gz` with a different external dataset.
- **Mandatory translation abbreviation on licensed and online Bibles:** `Fitter` forces `keep_translation_name = true` whenever `Bibles::is_licensed` is true (licensed imports, `.palto-bible` packs, or online translations), preventing accidental copyright-notice omission while letting public-domain Bibles hide the abbreviation if desired. Alternative not taken: allowing users to hide abbreviations on all translations.

## Not done and follow-ups

- **Commercial Bible store / publisher payment backend (`bible-paid.md`):** Paid per-translation purchasing requires publisher licensing agreements and a backend store/entitlement service outside this repository. The desktop client is ready for offline `.palto-bible` licensed packs and church-key API access (ESV API, API.Bible).
- **Sub-verse red-letter tagging for bundled KJV / ADB1905:** Only whole-verse Jesus speeches are tagged in the KJV fallback; partial-verse speeches (e.g. narrative lead-in followed by Jesus's words) require importing a red-letter OSIS/USFM/Zefania source.
- **Automatic background prefetch on service load:** Online chapters currently fetch on first open in the Bible dialog or Scripture editor and stay cached for 28 days; adding a one-click "Cache all online passages in this service" button before Sunday would be a useful polish item.
- **External catalogue manifest URL refresh:** The catalogue currently loads from the compiled `desktop/fixtures/bible-catalogue.json`; pinning SHA-256 digests per upstream file or hosting a versioned mirror can be added once a release mirror is chosen.

## How to test by hand on the church PC

1. **Search and forgiving lookup (`Ctrl+B`):** Type `jn 3 16` (confirm "Interpreted: John 3:16"), `John 3v16`, `"for god so loved"`, `shepherd -want`, `"jesus wept" OR "for god so loved"`, and `40 days`. Switch scopes (`All`, `OT`, `NT`, current book) and toggle `All Bibles` to find Tagalog (`pagsinta sanglibutan`) from KJV mode.
2. **Recents and favourites:** Show two passages, reopen `Ctrl+B`, switch to `Recent`, and verify both appear with one-click recall. Click the star next to a passage title, check `Favourites`, then pin ADB1905 first in `Settings -> Bible` and confirm it moves first in the translation bar.
3. **Live verse stepping:** Put `John 3:36` on air, click `Next` (or press `Ctrl+Right`) and verify it advances cleanly to `John 4:1`. Click `+ Verse` (or press `Ctrl+Shift+Right`) and verify the passage expands to `John 4:1–2` and cues verse 2 on air. Press `Ctrl+Z` to verify undo restores the prior reference.
4. **Red letter and verse numbers:** In `Settings -> Bible -> Looks`, pick `Reading` (or edit a look), toggle `Red letter`, switch `Verse numbers` between `Superscript`, `Inline`, and `Bracketed`, move `Reference position` to `Top`, and set `Verses per slide` to `2`. Put `John 3:16–18` on air on the 1080p projector and verify crisp superscript verse numbers, red text, and clean slide splitting on long verses.
5. **Versification:** Download `Russian Synodal Translation (SYN)` from `Settings -> Bible -> Download free Bibles`, pair `KJV + SYN`, and open `Psalms 23:1`. Confirm KJV shows Psalm 23:1 aligned beside Synodal Psalm 22:1 with dual caption `Psalms 23:1 (KJV), 22:1 (SYN)`.
6. **Online Bibles and offline safety:** In `Settings -> Bible -> Online Bible sources`, click `Browse HelloAO (free)` (or add an ESV / API.Bible key), enable a translation, open `John 3:16` in `Ctrl+B`, disconnect the network cable, restart PALTO, and confirm the cached passage still resolves and projects offline with zero delay.

## Merge notes

- **Base:** `main` (`874aa06`).
- **Files likely to conflict with other groups:**
  - `desktop/crates/protocol/src/{output_config/mod.rs,library.rs,program.rs,model/look.rs}` and `desktop/crates/app/frontend/src/api/protocol.fixtures.ts` (shared wire types; regenerate fixtures with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript` after merging).
  - `desktop/crates/persistence/src/repo/schema.rs` (`SCHEMA_VERSION` bumped from 5 to 6 with `CREATE TABLE IF NOT EXISTS` tables `bible_recent` and `bible_favourite`; reconcile schema version number if another branch also bumped it).
  - `desktop/crates/app/src/commands/mod.rs` (new Tauri command registrations).
  - `desktop/crates/app/frontend/src/{app/App.tsx,app/useShortcuts.ts,ui/Icons.tsx,output/outputState.ts,output/looks.ts}` (shared wiring and icons).
  - `ROADMAP.md` (Group 21 line ticked).
