# VisioBible

VisioBible is a Windows program for projecting Bible text, song lyrics and free text in churches, with experimental media playback. The site is signed "LaserBeam Soft"; no person or country is named (the `.org.ua` domain, a wartime prayer notice about Ukraine and Ukrainian content point to a Ukrainian developer: inference). It is free ("Бесплатна. ;-)"), closed source, accepts support for the project, and requires a site login to download. It runs on Windows 8.1 and later, and unofficially on Linux under Wine "with some limitations". The current version is **2.5.0.1332**, dated 15.06.2026 on the download page (site news: 29 Jun 2026), as an installer and a Portable Edition.

It is not legacy-frozen: after 2.4 there were two 2.5 builds in 2026.

## Development history

| When | Version | What landed |
|---|---|---|
| (undated) | 1.0 | First working version. |
| (undated) | 1.2 to 1.3.2 | Output window moved into an ActiveX component and later back; settings window; second-monitor auto-detection; per-tab backgrounds; paging toggle. |
| (undated) | 1.4 | Multiple Bible translations; XP styling; better HTML verse parsing; Strong's numbers handled. |
| 2009-07 | 2.0 beta | Texts loaded into memory, fast search, translation manager, quick reference entry, animation editor, smooth transitions. |
| 2011-08 / 10 | 2.1 beta (build 1148) | New text renderer (outline, soft shadow), module cache, per-mode "slide templates", configurable hotkeys, songs plugin, interface translation editor, Portable Edition. |
| 2012-04 | 2.2.0.1156 | Extra-monitor duplication, live copy of the slide window inside the main window. |
| 2015-08 | 2.3.0.1195 | Two translations on one slide, black/blank/background states, hotkey set load/save, protection against Aero Peek and Win+M, drag-and-drop module import. |
| 2017-08 | 2.4 beta | Beta testing began. |
| 2021-11, 2022-03 | 2.4.0.1286 | Unicode, Hebrew right-to-left, MyBible import, SoftProjector SQLite songbooks, deferred module loading and reload, UI styles, tile book picker, experimental media. |
| 2026-02-16 | 2.5.0.1328 | High-DPI scaling, translation of addresses across numbering standards, Remote API (listed for 2.5). |
| 2026-06 | 2.5.0.1332 | Current build; the site gives no separate notes per 2.5 build. |

A companion program, **LiveRecorder** (multichannel service audio recording), shares the site: 1.1 (2010), 2.0 (2014), 2.2 (2019).

## Features (current version)

**Bible**
- BibleQuote modules (HTML files plus `bibleqt.ini`); import from MyBible.
- Several translations as tabs; two on one slide (Ctrl+click a second tab); synchronised passages across Russian, Ukrainian, English and Polish.
- Class / book / chapter / verse columns; tile book picker; quick address entry with verse ranges; fast search.
- Multi-verse selection within a chapter; automatic paging of long quotations.
- Plan (queued references) and History; Hebrew right-to-left; Strong's numbers stripped.
- Ships with many translations (Russian, Ukrainian, English, Belarusian, Hebrew, Greek, German, Polish, Lithuanian, Armenian and others).

**Songs and text**
- Songbook editor, whole-song editing, custom song numbers and groups, copy between songbooks, text export, `.txt` and SoftProjector `.sps` import.
- Several bundled songbooks (for example Песнь Возрождения, Євангельські Пісні).
- Song number on slide; configurable end-of-song marker (for example `***`); auto line wrap.
- A Text tab for announcements and arbitrary text.

**Output and design**
- Second-monitor auto-detection or manual coordinates; duplication to further monitors.
- Slide templates with a built-in constructor and thumbnails; animation; text outline and shadow; PNG transparency; thumbnail background picker.
- Separate Show, Hide, Black screen, empty slide and background-only states.
- NDI output of the slide with transparent background.
- Experimental media playback; slide screenshot saving.

**Control, UI, distribution**
- Configurable hotkeys with loadable sets; Wireless Presenter R400 support.
- Remote API for external programs to read the current slide text.
- Multilingual UI with a built-in translation editor; UI styles.
- Installer and Portable Edition; single-instance check; first-run language and settings-import wizard; error reporting to the developer.

## Innovative ideas

**1. A Remote API that publishes the slide as data, not only as pixels.** Version 2.5 added "RemoteAPI" so external programs can fetch the current slide text; the site's example is a browser source in OBS. According to Slovo, an independent reimplementation, it runs over WebSocket, TCP 8101 and UDP 8100 with JSON packets, `ShowSlide` / `HideSlide` events and ready-made HTML pages for OBS captions, a minister's stage screen and lobby monitors. Each output then does its own styling from the same live state.

**2. Subscribers ask for the detail they need, including the next slide.** In Slovo's reconstruction of the protocol, a packet carries mode (Bible, Text, Song), one entry per translation with module name, reference and text, and a `NextSlide` section. A client can request `Out0`, which gives the text split into the same pages as on projector 0, plus the current page index. A web view can thus stay in step with the hall's pagination without recomputing layout. This detail is third-party evidence, not official documentation.

**3. Translating addresses between verse-numbering systems.** Psalm chapters and superscriptions are numbered differently between Septuagint/Synodal and Masoretic/KJV traditions, so a naive parallel slide shows the neighbouring verse. The 2.5 notes list a mechanism for translating addresses between numbering standards. Slovo reports that the data is a SQLite file beside the modules (`inconsistencies.sqlite3`) with 338 rules, and offers an editor for it.

**4. Two translations driven by one selection, positioned by the template.** Ctrl+click on a second translation tab toggles it onto the slide, with no separate layout mode. Where the second text and its reference go is defined by the slide template. The screenshots show Russian and Ukrainian stacked with a combined reference, "Бытие (Бут.) 1:1".

**5. Templates as typed objects, separate from fonts.** The slide constructor places boxes for quote, reference, second quote, second reference, module names, song title, previous/next-page arrows, static text and decorative images. Slovo's analysis of the `.sch` XML finds colours, frame geometry (in percent of the slide) and animation there, while fonts stay in the program settings. A template can therefore be swapped without resetting typography, and each mode keeps its own choice.

**6. Page arrows as slide objects.** When a quotation is too long it is split into pages, and templates can carry previous-page and next-page indicators. The congregation can see that a verse continues.

**7. Keyboard-first reference and song entry.** A "quick entry" field accepts a Bible address including ranges, there are hotkeys for jumping to book, chapter or verse entry, and 2.5 lets Backspace behaviour be configured. Songs can be selected by number (F7), matched against either list order or the songbook number. This suits an operator who has to follow an unannounced reference.

**8. Separate output states, including a global background.** The operator can show the slide, show only the background (F9), an empty slide, or a black screen. The UI has two background slots, one for the slide and a "general" one used when no slide is up, so hiding text need not blank the room.

**9. Confidence monitoring inside the control window.** The main window has a preview and a live copy of the actual slide window, which can be combined into tabs or placed side by side. This shows what is really on the projector when the operator cannot see the screen.

**10. Protecting the output from the operating system.** Since 2.3 the slide window is guarded against Aero Peek, Aero 3D and Win+M, with experimental protection from Win+D. It is a small, practical defence against desktop gestures disturbing the projection.

**11. Content stays plain and repairable.** Bible modules are folders of HTML files, so the FAQ tells users to fix typos in any text editor and send the file back to the author. Songbooks are single `.vbm` files whose `.vbi` search index is rebuilt automatically, and saving keeps the previous version as `_vbm.old`.

**12. Gentle edit safety.** A changed, unsaved songbook gets a red tab title and "(*)", and the user can still switch to another songbook. Dragging a module or songbook file onto the main window imports it.

**13. Multichannel service recorder as a sibling tool.** LiveRecorder records ASIO inputs (window sized for up to 34 channels) to preset files without asking for names or paths at service time. It has a pre-record buffer, per-channel limiter, FFT/RTA analyser and stops on low disk space. It is a separate program, not part of VisioBible.

**Ecosystem effect.** Slovo (macOS and Windows) deliberately copies VisioBible's workflow and reads its `.vbm`, `.sch`, `.lng`, INI settings, hotkeys and Remote API, so existing OBS pages connect unchanged.

## Tech stack

**Confirmed (stated by the site)**
- Windows desktop application, x86 with MMX and SSE, 1 GB RAM, 1 GB disk, two display outputs recommended.
- BibleQuote HTML modules; `.vbm` songbooks with `.vbi` index; data in `C:\ProgramData\VisioBible Vx.x\Modules`.
- Own binary cache for text modules; own text renderer; NDI output; Remote API.
- Early history used ActiveX for the output window.
- LiveRecorder: ASIO, LAME, libZPlay.

**Third-party evidence (Slovo's source and README)**
- `.vbm`: header `VisioBibleModule` followed by a zlib stream of UTF-16LE strings.
- `.sch`: XML with root `VisioBibleScheme`; settings in `VisioBible.ini`; numbering rules in SQLite.
- Remote API ports and JSON shape as described above.

**Inferred**
- Written in Delphi with VCL (Slovo notes Delphi number and `TColor` formats, a `TSlideConstructorForm` and VCL `.vsf` themes; the look of the screenshots agrees).
- Media backend and network protocol library are unknown.

## Gaps and cautions

- The installer, help files and `RemoteAPI_ru.txt` were not examined (downloads need an account).
- The published screenshots are from 2.3 and earlier; 2.5 UI may differ.
- The FAQ still says Unicode is unsupported, which predates 2.4.
- `_candidates.md` lists v2.4; the site shows 2.5. Its claim of Holyrics converters was not checked.

## Sources

- https://visiobible.org.ua/
- https://visiobible.org.ua/?page=visiobible
- https://visiobible.org.ua/?page=download
- https://visiobible.org.ua/?page=faq
- https://visiobible.org.ua/?page=screenshort
- https://visiobible.org.ua/?page=liverec
- https://visiobible.org.ua/?page=contacts
- https://github.com/roman885-85/slovo (README; `Sources/SlovoCore/Web/RemoteAPIPacket.swift`, `Sources/SlovoCore/Slides/SlideScheme.swift`, `Sources/SlovoCore/Songs/SongBook.swift`, numbering translation source)
