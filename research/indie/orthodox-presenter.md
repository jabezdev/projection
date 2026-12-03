# Orthodox Presenter

**Orthodox Presenter** is a free, MIT-licensed, browser-based liturgical presentation web application created by **David Bishai** (`dbishai`, a software engineer in Nashville, Tennessee, USA), with substantial liturgical text contributions from collaborator **Abanoub** (25 commits across PRs `#1`–`#34`). Built specifically for Coptic Orthodox church services, it dynamically assembles and projects Divine Liturgies, the Book of Hours (*Agpeya*), Psalmody (*Tasbeha*), and Holy Pascha services in parallel English, Bohairic Coptic, and Arabic columns. It runs in any modern desktop, tablet, or mobile browser via GitHub Pages (`https://dbishai.github.io/orthodox-presenter`) and is also designed for offline sanctuary use with locally bundled fonts, scripts, and 335 modular JSON liturgical documents. There are no tagged GitHub releases (`package.json` stays at `0.0.1` and the live app shows a one-time `BETA` cookie alert); active feature and content development ran from December 2015 through **May 2018** (`master` last updated **2020-04-25** at 195 commits; `dev` last updated **2018-05-28** at 168 commits; latest repository push **2023-04-16** on an unmerged Dependabot branch; 13 stars, 8 forks). Note: `_candidates.md` records 171 commits from an earlier snapshot.

## Development history

Orthodox Presenter has no formal release tags; milestones below come from `master` and `dev` commit history and numbered content pull requests.

| When | Version | What landed |
|---|---|---|
| 2015-12-22 | Initial (`0.0.1`) | Initial commit, offline-local asset layout, JSON prayer samples, sidebar menu, and dark/light background toggle (originally GPL-3.0). |
| 2016-03 – 2016-04 | Early React rewrite | Full UI migration to React + Flux; `CopticCalendar.js` date converter and Julian Easter calculation; dynamic multi-language column widths, Coptic Psalms, and date/theme controls. |
| 2016-07 – 2017-06 | `DocumentBuilder` & MIT | Multi-part date-based document assembly (`DocumentBuilder`), deduplicated async JSON loader, Arabic support, Vespers & Matins, fullscreen trigger, and relicensing from GPL-3.0 to **MIT** (2017-06-09). |
| 2017-09 – 2018-01 | Calendar & Unicode | `react-dates` calendar picker, Coptic fast/feast engine, collapsible prayer sections (`visible` flag), `rc-slider` font scaler, legacy ASCII-to-Unicode Coptic migration (`FreeSerifAthanasius.ttf`), and liturgical role colors (an NKJV/SVD full-Bible PR `#11` was merged and reverted in `#12`). |
| 2018-02 | Beta & Pascha | Sidebar Table of Contents, custom domain (`orthodox-presenter.com` via `CNAME`), one-time beta banner, and Holy Pascha / St. Basil content expansions (Content PRs `7.0`–`8.0`). |
| 2018-04 – 2018-05 | Auto-load & Presentation Mode | Time- and weekday-based service `autoLoad`; St. Gregory Liturgy of the Faithful, Psalmody menu, and weekday/weekend Psalies (Content `8.1`–`8.6`); full-screen **Presentation Mode** with 200% scaling, locked scroll, and Left/Right arrow viewport stepping (`2018-05-24` on `master`; `ESC` fullscreen fix and `isInSeason` on `dev` `2018-05-28`). |
| 2020-04-25 | Maintenance | Removed `CNAME`, returning canonical hosting to `dbishai.github.io/orthodox-presenter` (two unmerged Dependabot branches pushed in Jan/Apr 2023). |

## Features (current version)

- **Liturgical service coverage (335 JSON documents under `docs/`)**
  - **Divine Liturgies:** St. Basil, St. Gregory, and St. Cyril (initial stub) — Offering of the Lamb, Liturgy of the Word, Liturgy of the Faithful, and Distribution, plus Vespers and Matins Raising of Incense.
  - **Book of Hours (*Agpeya*):** 1st (Prime), 3rd (Terce), 6th (Sext), 9th (None), 11th (Vespers), 12th (Compline), and Veil hours (81 Psalms plus UKJV-derived hourly Gospels, litanies, and absolutions), plus Selected Prayers (Confession, Communion, Guidance, Meals, Priests, Deacons).
  - **Psalmody (*Tasbeha*):** Vesper Praises, Midnight Praises, and Morning Praises, including seasonal/weekday Theotokias and Psalies.
  - **Special services:** Pascha (General Funeral Prayer after Bright Sunday 9th Hour, Palm Sunday 9th and 11th Hours; full Monday–Friday Holy Week tree scaffolded in `SectionStore.js`).
- **Calendar & automatic service compilation**
  - Automatic initial loading (`autoLoad`) of the expected liturgy or Agpeya hour from the device's current weekday and clock hour.
  - Interactive Gregorian date picker (`SingleDatePicker`) displaying the converted Coptic month, day, and Martyrdom year (*Anno Martyrum*, `year - 284`) alongside a live bullet list of active fasts and feasts.
  - Automatic selection of weekday tune (*Adam* Sun–Tue vs. *Watos* Wed–Sat), fasting vs. festal hymns, Saturday vs. weekday Matins litanies, and Coptic agricultural-season litanies and concluding hymns (Waters, Seeds & Herbs, Air & Fruit).
- **Multilingual layout & typography**
  - Independent toggles for **English**, **Coptic**, and **Arabic** (defaulting to English + Coptic).
  - Responsive side-by-side columns (`100%`, `50%`, or `33%`) aligned verse-by-verse, with right-to-left text alignment for Arabic and embedded Unicode Coptic (`FreeSerifAthanasius.ttf`).
  - Role-specific heading colors differentiating **Priest**, **Deacon**, **People**, and **Reader** in both dark and light themes.
- **Navigation & Presentation Mode**
  - Collapsible off-canvas sidebar (`simple-sidebar`) with drill-down service tree (`Back` node stack) and a clickable **Table of Contents** jumping to any visible prayer in the active service.
  - Individual prayers collapse or expand on title click; optional or silent prayers load pre-collapsed.
  - **Presentation Mode** switch enters browser fullscreen, disables scrollbar overflow, scales text to `200%` (restoring prior scale on exit), and maps `ArrowLeft` / `ArrowRight` to page-up/page-down viewport jumps.
  - Manual **Text Scale** slider (`50%`–`250%` in `25%` steps) and **Light Theme** toggle (`#f8f8f8` / `#ffffe6` vs. `#333333` dark sanctuary default).

## Innovative ideas

1. **Algorithmic Coptic liturgical calendar and dynamic rite compiler.** Rather than storing static slide decks or asking a volunteer to assemble seasonal variations by hand, `CopticCalendar.js` computes the 13-month Coptic calendar (including *Pi Kogi Enavot* and Gregorian/Coptic leap-year shifts), Julian Pascha via the Meeus algorithm, Paramoun fast adjustments when Nativity or Epiphany falls on Sunday or Monday, and 31 fast/feast states—even suppressing the Feast of the Annunciation when it overlaps Holy Week per Coptic rite rubrics. Service builders in `js/lib/document_builder/` (`Liturgy.js`, `Agpeya.js`, `Psalmody.js`, `Pascha.js`) evaluate those rules and a circular 13-month `CopticDateComparator` to return the exact ordered array of JSON prayers, tunes (*Adam*/*Watos*), censer hymns, and agricultural-season litanies for any date. Evidence: `js/lib/CopticCalendar.js` and `js/lib/document_builder/Liturgy.js`.

2. **Clock- and weekday-aware zero-click startup (`autoLoad`).** Opening the app in church immediately loads the service matching the wall clock: Saturday evenings (18:00–20:00) open Vespers, Sunday mornings progress automatically from Matins (<09:00) to Liturgy of the Word (09:00–10:00) and St. Basil Liturgy of the Faithful (10:00–11:00), and all other hours resolve to the matching canonical hour of the Agpeya. Changing the date in the sidebar `SingleDatePicker` recomputes the Coptic calendar and calls `SectionActions.refresh` to recompile the active service in place so operators can preview upcoming feast days. Evidence: `js/lib/DocumentBuilder.js` (`autoLoad`, `getAgpeyaHour`) and `js/components/NavSubMenuItem.react.js`.

3. **Per-block missing-language elision in parallel trilingual columns.** Liturgical corpora rarely have 100% translation parity across every rubric, hymn, and silent prayer (tracked openly with `🅰️` markers in the repo's Wiki `Content.md`). Instead of leaving blank columns when Arabic or Coptic is absent from a specific block, `DocumentItem.react.js` runs `buildBlackList()` separately on each title and response item, divides `100%` width evenly across only the languages that are both enabled and populated for that block, and transposes the verse arrays (`swapArray`) so paragraphs stay horizontally aligned across languages. Evidence: `js/components/DocumentItem.react.js` (`buildBlackList`, `createDocumentElement`, `swapArray`) and Wiki `Content.md`.

4. **First-class modeling of inaudible, papal, and alternate rites via pre-collapsed sections.** Coptic services interleave audible congregational parts with silent priest prayers (`inaudible/epiclesis.json`, `prayer_absolution_son.json`), conditional papal hymns (`papal/nisavev_tero.json`), and alternate responses (`gospel_alt.json`). Marking these JSON files `"visible": "false"` renders their titles dimmed and collapsed inline while excluding them from the sidebar Table of Contents, keeping the default projection stream uncluttered while letting the operator expand an optional rite with one click if chanted. Evidence: `docs/prayers/inaudible/epiclesis.json`, `js/components/DocumentItem.react.js`, and `js/components/TableOfContents.react.js`.

5. **Viewport-striding Presentation Mode over continuous responsive text.** Instead of paginating prayers into rigid 16:9 slides that break when a third language or larger font is toggled on, Presentation Mode locks scrollbar overflow (`body.no-scroll`), boosts font scale to `200%`, requests fullscreen, and steps `window.scrollTo` on `ArrowLeft` / `ArrowRight` by `window.innerHeight - 50` pixels (exact viewport height minus the 50 px top navbar). Any combination of screen aspect ratio, font scale, and 1–3 language columns becomes slide-steppable on the fly. Evidence: `js/components/NavSubMenuItem.react.js` (`handlePresentationModeCheckbox`, `scrollPage`).

6. **Role-colored responses, macro substitution, and deduplicated JSON fetching.** Response items reference shared keys in `docs/helpers/users.json` and `docs/helpers/common.json` (expanded via `macroReplace()`), coloring `Priest`, `Deacon`, `People`, and `Reader` headers distinctly in dark and light palettes so the congregation can spot its responses immediately. Because prayers like `prayers/our_father` recur several times in one liturgy, `DocumentStore.downloadAsync()` deduplicates the path list with `$.unique` before firing parallel jQuery Deferred requests and re-expands the sequence in memory. Evidence: `js/stores/DocumentStore.js`, `docs/helpers/`, and `css/style.css`.

7. **Scripted legacy ASCII-to-Unicode Coptic conversion pipeline.** Legacy Coptic digital libraries (such as Tasbeha.org) encode Bohairic text in non-standard ASCII font layouts where diacritics precede base letters. Bishai wrote `scripts/coptic_unicode_converter.py` to batch-convert all `docs/**/*.json` files from the 68-character Coptic Fonts Standard into Unicode Coptic (`U+2C80–U+2CB1`) and Greek (`U+03E2–U+03EF`) blocks—reordering combining *jinkim* (`U+0300`) and overline (`U+0305`) marks after their base letters—paired with bundled `FreeSerifAthanasius.ttf` for zero-install rendering. Evidence: `scripts/coptic_unicode_converter.py` and `css/style.css`.

8. **Priority-tiered, link-verified liturgical content curation workflow.** Rather than maintaining an opaque binary database, the project structures its corpus as 335 human-readable JSON files governed by a documented schema (`title`, `visible`, `enumerate`, `tag`, `items[].user`, `items[].text`) and narrow-to-broad naming rules (`anaphora_stbasil.json`, `litany_clergy.json`). Its GitHub Wiki (`Content.md`) tracks every prayer, litany, and hymn against canonical Tasbeha.org reference links using priority markers (`🔻` core, `🔸` medium, `🔹` supplemental) and `🅰️` missing-language badges, enabling non-programmer parish contributors to submit numbered content pull requests (`#1`–`#34`). Evidence: Wiki `Content.md`, `Document-Schema.md`, `Contributing.md`, and `.github/pull_request_template.md`.

## Tech stack

**Confirmed** (`package.json`, `index.html`, Wiki, and source tree):
- **Language:** JavaScript (ES5 + JSX via `create-react-class`), plus a Python 3 corpus-conversion script (`scripts/coptic_unicode_converter.py`).
- **Frontend UI & state:** **React 15** (`react`, `react-dom`) and **Facebook Flux** (`flux` `Dispatcher` + Node `EventEmitter` stores: `DocumentStore`, `SectionStore`, `NavStore`, `NavMenuStore`, `NavSubMenuStore`).
- **UI components:** Bootstrap 3 (`bootstrap.min.css` / `bootstrap.min.js`), `startbootstrap-simple-sidebar`, Airbnb `react-dates` (`SingleDatePicker`), `rc-slider`, and `react-toggle`.
- **Runtime utilities:** jQuery 2.1.4 (`$.getJSON`, `$.when`, `$.unique`), `moment` (calendar and leap-year math), `classnames`, `keymirror`, `object-assign`, and `js-cookie`.
- **Fonts & styling:** Custom CSS (`css/style.css`) with locally bundled TTF/WOFF fonts: `FreeSerifAthanasius.ttf` (Unicode Coptic), `ArialCoptic.ttf`, `CrimsonText-Roman.ttf`, `OpenSans-Regular.ttf`, `Oswald` (Light/Regular/Bold), `NoticiaText-Regular.ttf`, and Bootstrap Glyphicons.
- **Data & analytics:** 335 modular static JSON files under `docs/` (UKJV public-domain English scripture text acknowledged in `README.md`, Tasbeha.org hymn sources in Wiki `Content.md`); Google Analytics (`gtag.js`) in `index.html`.
- **Build & hosting:** Browserify + `reactify` + `envify` + `uglify-js` (`js/bundle.min.js` committed directly to repo), `watchify` + `local-web-server` (`ws`) for local dev, hosted statically on **GitHub Pages** (`.nojekyll`).

**Inferred:**
- **Offline `file://` caveat:** Although the README notes running offline by opening `index.html` directly, `DocumentStore.js` fetches `docs/*.json` via `$.getJSON` (XHR), which modern Chromium/Firefox `file://` CORS policies block unless served via a local HTTP server (such as the documented `ws` command) or browser cache.
- **Single-window projection:** No `BroadcastChannel`, WebSocket, remote control, or dual-window stage/projector split exists; the operator configures service, date, and languages in the collapsible sidebar and projects the same browser window fullscreen via Presentation Mode.
- **No media or freeform slide editor:** The architecture renders structured liturgical text exclusively, with no audio/video playback, chord charts, or ad-hoc announcement slides.

## Sources

- https://github.com/dbishai/orthodox-presenter
- https://dbishai.github.io/orthodox-presenter
- https://github.com/dbishai/orthodox-presenter/blob/master/README.md
- https://github.com/dbishai/orthodox-presenter/wiki (Home, Features, Document-Schema, Content, Contributing, Installation-and-Setup)
- https://github.com/dbishai/orthodox-presenter/commits/master
- https://github.com/dbishai/orthodox-presenter/commits/dev
- `/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md` (row 73, Orthodox Presenter)
