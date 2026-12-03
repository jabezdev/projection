# Worship Studio

Worship Studio (찬양 스튜디오 in Korean) is an offline church lyric projection console delivered as one HTML file, `index.html`, of about 146 KB. It is made by GitHub user `hwalangx` (profile location "korea"). It runs from disk in Chrome or Edge with no install, build step, account or server; the README's projector instructions are written for Windows. It is free for noncommercial use under a custom source-available "Worship Studio Noncommercial License 1.0"; sales and commercial use need written permission. There are no releases, tags or version numbers: "current" means `main` at commit `4345ed8` (2026-12-02). The repository was created 2026-11-28 and had 1 star, 0 forks and no issues when checked on 2026-12-03.

No songs or lyrics are bundled. The README states that direct execution in Chrome 142 has not been verified. Nothing was run for this report; findings come from the docs, one screenshot and a reading of the source.

## Development history

There are no releases, so this table lists commits. Storage keys containing `20261122` and `console_studio` suggest private development before the first public commit (inferred).

| When | Version | What landed |
|---|---|---|
| 2026-11-28 | `217515a` | First public commit: single-file console and output window, portable HTML save, empty-start smoke check. |
| 2026-11-28 | `8cfaded`, `7aca315` | Korean setup guide and screenshots. |
| 2026-11-28 | `cf75a5f` | Korean and English interface switching. |
| 2026-11-28 | `659d247` | Separate English and Korean guides; English becomes the default. |
| 2026-11-28 | `558cb29` | Noncommercial licence, contributing guide, bug report template. |
| 2026-11-28 | `2c5e2aa` | Offline editable PowerPoint export of the selected song. |
| 2026-12-02 | `4345ed8` | Removal of superseded CSS. |

## Features (current version)

**Library and running order**
- Song library with single-level folders; each song lives in one folder, with "All songs" and "Unfiled" views.
- Separate playlist folders whose entries reference songs; the same song can appear more than once.
- Drag songs onto folders; reorder playlist entries with up and down buttons.
- Search over titles and lyrics, scoped to the selected library folder, with NFC normalisation.

**Slides and editing**
- Slide cards with thumbnails, adjustable card size and a LIVE badge.
- Edit one slide or all lyrics as text; blank lines split slides, `[Interlude]` or `[간주]` makes a blank one.
- Section labels (Intro, Verse, Chorus, Bridge, Interlude and others), colour coded, operator only.
- Multi-select, copy and paste across songs, delete, drag to reorder, insert blank slide.

**Live control**
- Click a card to go live; Left, Right and Space move through the song.
- Blackout (hides text and background) and Clear lyrics (keeps background).
- Top, centre or bottom text position.
- One separate output window, moved to the projector by hand and made fullscreen with F11.

**Look**
- 31 procedural canvas backgrounds, chosen per song.
- Fixed typography: bold, centred, shadowed; the source shows no font, size or colour controls.

**Storage and export**
- Browser autosave, "Save HTML" portable copy, PPTX export of one song.
- English and Korean interface; resizable panels.

**Not found in the docs or source:** Bible text, video or image backgrounds, imports from other software, stage display, remote control, NDI, transitions settings, cloud sync.

## Innovative ideas

### 1. The application file is also the backup file
"Save HTML" clones the running page, empties the UI, embeds a JSON snapshot in a `<script id="portableSnapshot">` tag and downloads it under a timestamped name. The snapshot carries songs, folders, playlists, language, text position, panel sizes and the current selection (`makePortableSnapshot`, `PORTABLE_KEYS`). Moving to another PC means copying one file that contains both program and data, and the original is never overwritten.

### 2. Timestamp rule between file and browser storage
Every write through `appStorage` bumps a monotonic saved-at stamp. On open, `seedPortableStorage` applies the embedded snapshot only if browser storage is empty or the file is newer, so opening an old copy does not overwrite more recent work. It is whole-snapshot "newest wins" with no merge.

### 3. Three redundant console-to-output channels
Each live packet goes out through `BroadcastChannel`, `window.postMessage` and a `localStorage` write that fires `storage` events. The output window sends `hello` on load (and again after 400 ms) and the console replies with the current state, and it also restores the last live packet from storage. This is aimed at `file://` pages, where browser policies differ, and at surviving a console refresh.

### 4. Preview laid out at the projector's real resolution
The output window reports its inner size back to the console. The preview lays text out in a box of exactly that size and scales it down with a CSS transform, so line wraps and aspect ratio should match the screen. A note under the preview shows the size in use (1920 × 1080 until an output is opened), and resizing the panel does not change the output.

### 5. LIVE badge that tells the truth after edits
A card is marked LIVE only if song id, slide index and the exact text all match what is on output (`liveSlideMatches`). Edits are saved after about 250 ms but not pushed to the screen, so an edited live slide loses its badge until it is sent again. The operator gets a visible "output differs from editor" signal without a separate staging step.

### 6. Search result goes to the matching line, and goes live
Choosing a result from a lyric search opens the song at the first slide containing the query and sends it (`searchSlideIndex`, `selectSong`). This helps when a leader jumps to a remembered line. The trade-off is that selecting any song immediately puts a slide on output unless blackout is on; there is no preview-only selection.

### 7. Backgrounds drawn in code, with a frame budget
All 31 backgrounds are Canvas 2D routines (particles, waves, aurora, sakura petals, church scenes), so the single file needs no media assets and works offline. The loop caps rendering at 30 fps on output and 20 fps in the console preview (24 fps for church scenes in both), skips drawing when the page is hidden or blacked out, limits canvas resolution and caches sakura petals as sprites.

### 8. PowerPoint writer with no library
`buildSongPptx` writes the Office Open XML parts and the ZIP container itself, including CRC-32 and uncompressed entries. Text is wrapped and shrunk to fit by measuring on a canvas, stays editable, and sits over a still render of the song's background. It gives churches a fallback deck for a machine that only has PowerPoint, still offline.

### 9. Translation as a layer over the rendered DOM
The UI is written in Korean; English comes from a dictionary and regular expressions applied to text nodes and attributes by a `MutationObserver`, with `alert` and `confirm` wrapped too. Selectors listed in `isUserContent` protect song titles, lyrics and folder names from being translated. It added a second language to existing code cheaply, though it is more fragile than keyed strings.

### 10. Empty by design, noncommercial by licence
The distribution ships with no songs, a smoke test asserts the library starts empty, and contributing rules forbid uploading lyrics or personal HTML saves. The licence explicitly says church services that take offerings still count as noncommercial, with a Korean explanation file. This addresses lyric copyright and "is church use commercial?" up front.

### Caveats seen in the source (untested)
- `downloadPortableHTML` uses `replace(/</g,'<')`; in a JavaScript string that escape is just `<`, so the replacement does nothing. A lyric containing `</script>` could break a saved file.
- No autofit on live output was found (font size follows window width), so long slides may overflow, although PPTX export does shrink text.

## Tech stack

**Confirmed**
- One hand-written `index.html` (HTML, CSS, vanilla JavaScript); no dependencies, framework or build step.
- Canvas 2D with `requestAnimationFrame` for backgrounds; lyrics are DOM text over the canvas.
- `localStorage` (with an in-memory fallback), `BroadcastChannel`, `postMessage`, `storage` events, `ResizeObserver`, `MutationObserver`, Blob downloads.
- Second screen via `window.open` of the same file with a `stage` query parameter.
- `smoke.cjs`: Node script that syntax-checks and loads the page script in a `vm` sandbox. No CI workflow in the repository.

**Inferred**
- Developed privately before 2026-11-28, from the dated storage keys and a first commit that is already a working application.
- Long minified-style lines and layered CSS overrides suggest iterative generated or patched code; the repository does not say how it was written.
- Developed mainly for Windows (F11 and "Extend" instructions, "Malgun Gothic" font in the PPTX layout).

## Sources

- https://github.com/hwalangx/worship-studio
- https://github.com/hwalangx/worship-studio/blob/main/README.md
- https://github.com/hwalangx/worship-studio/blob/main/index.html
- https://github.com/hwalangx/worship-studio/blob/main/LICENSE
- https://github.com/hwalangx/worship-studio/blob/main/CONTRIBUTING.md
- https://github.com/hwalangx/worship-studio/blob/main/smoke.cjs
- https://github.com/hwalangx/worship-studio/commits/main
- https://github.com/hwalangx
