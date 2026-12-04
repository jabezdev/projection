# 5. Scripture

## 5.1 Where Bible text comes from

### Option A: bundled public-domain texts only, import more from open formats
- **Who:** Crater (10 PD English in a 57 MB SQLite; imports Zefania, OpenSong, OSIS, USFM, USX incl. zipped), Quelea (ASV, KJV, NET, RSV; imports Zefania, OpenSong XMM, OSIS, Beblia), PraiseBase (Zefania only; ships KJV, Elberfelder 1905, Luther 1912, Luther 1545), ProjectOn (KJV + Zefania), OpenSong (KJV + downloads), G-Presenter (KJV, ASV, Ang Dating Biblia 1905 + Zefania), EasiSlides (MyBible SQLite, Zefania), Worship.net (KJV/NIV/NKJV XML bundled, UI locked to NIV), Praisenter (Unbound, Zefania, OpenSong; in-app Bible editor).
- **Sources used by indies:** Zefania XML (SourceForge), Beblia XML repo, eBible.org USFX, Unbound Bible (discontinued, archived), CrossWire SWORD (Datasoul via JSword, Lyricue via `diatheke`, OpenLP via pysword), MyBible (ph4.org), HelloAO, bible-api.com, API.Bible, YouVersion/bible.com.

### Option B: curated downloadable catalogue inside the app
- **Church Presenter:** 1,500+ translations in 1,000+ languages from eBible, Zefania, Beblia, Holy Bible XML; converted to `.spb`, copyright shown before install, resumable downloads.
- **SoftPresenter:** 4 bundled + 77 downloadable in 29 languages, each file's SHA-256 pinned in the app; recommends Bibles of the user's languages first.
- **VideoPsalm:** Online Library, claims 2,000–3,000 Bibles in 1,300–2,000 languages; stored encrypted (not usable outside the app); only canonical-book Bibles importable.
- **theopenpresenter:** 2,300+ translations (HelloAO + Beblia) + upload.
- **SoftProjector:** 270–300+ from Unbound, churchsw.org, CrossWire.
- **OpenWorship (indie):** KJV bundled, others from its own Bible server into IndexedDB.

### Option C: licensed modern translations sold per translation
| Product | Free | Paid |
|---|---|---|
| ProPresenter | ~15 English PD + LSG, Elberfelder, Korean RV, RVA | US$15 each, per computer, tied to account |
| EasyWorship | ~40 incl. KJV, BSB, HCSB | $14–$39, mostly $29 (ESV, NIV, NKJV, NLT, CSB, TPT); no refunds |
| SongShow Plus | ASV, KJV, WEB | $25 per plug-in per machine |
| WorshipTools | 32 free in 17 languages | 24 paid, per computer, then uploaded to cloud |
| Big Screen | ASV, BSB, KJV, LEB, WEB… | A$10 one-time each (ESV, NIV, NKJV, TPT…) |
| SongPro | ESV-UK, KJV, NASB + many languages | £15 each per computer |
| ZionWorx | BibleGateway + Zefania | £20 each (CSB, NIV 2011) |
| SongBeamer | Elberfelder 1905 | €19–€69.95 German translations |

### Option D: licensed Bibles included in the subscription
- **Proclaim:** 50+ free incl. ESV, CSB, NIV 2011, NLT, NKJV, NASB95, NRSVUE, LSB; Bibles owned in Logos appear automatically and are visible to the team; new references need internet (Biblia), cached ones work offline.
- **MediaShout:** 70+ "at no extra cost" (royalties paid), 5 at install, rest downloaded.
- **Holyrics:** publisher partnerships (NIV, NVI, NTLH, NAA, ARA, NLT, MSG…).
- **Worship Him:** NIV, NKJV, Message, NAS included in current editions.

### Option E: web service at run time
- **ZionWorx** wraps BibleGateway (230+ Bibles; needs internet; v5 rebuilt it).
- **OpenLP** web download from Crosswalk, BibleServer, BibleGateway.
- **FreeShow** API.Bible (200+ versions; bundled key, custom key option).
- **Worship Him** XML Bible Web API (80+).
- **chrome-bible-utilities:** bible.com *is* the console; extension adds "go live" buttons to verse numbers (180 KiB, no library at all).
- Cost: needs connection; licence terms of the web source.

### Option F: none
- LyricDisplay (declined a contributed Bible mode to keep focus), SDB2, OpenWorship-inno8 (type into a custom slide).

## 5.2 Finding a passage

- **Reference parser** is universal. Quality differs:
  - Crater: "jn 3 16", "first corinthians 13:4", misspellings, Space completes a book name, an **"Interpreted:" line** shows how the input was read, "jn 3:16 web" switches translation.
  - SoftPresenter: German (`Joh 3,16ff`, `1. Mose 1,1`), Russian, Ukrainian, Spanish forms; diacritics optional; reading language menu.
  - OpenSong: partial books, `Ge 1:4b`, `2. Pet`, any dash, verses over 100.
  - Big Screen: "John 3v16", "John 3.16", Thai and Japanese book names.
  - Quelea: `3:16-` = rest of chapter; `3:16-17;3:21` multi-passages.
  - FreeShow: `Genesis 1:1-2+5`.
  - OpenWorship: `John 1:50-6:3`, `John 1-3`.
  - SongPro: press `\` then type.
- **Grid picker** (book keypad → chapter → verse): SoftPresenter (keypad of all 66 books), Holyrics (configurable grids), OpenWorship, Quelea 2027.
- **Full-text search:** Lucene (Quelea, Praisenter: Phrase/All/Any, Exact/Fuzzy, max 100), FTS5 (Crater: quotes, `-`, `OR`, one or all translations), SoftProjector (Begins/Contains, scope Bible/book/chapter), VideoPsalm (Chinese works).
- **History** of shown passages: Church Presenter, Holyrics, SoftProjector, SoftPresenter, Lyricue.

## 5.3 Showing a passage

### Slide splitting
- Verse per slide / several verses per slide / continuous / continuous whole verses (OpenLP).
- Max characters per slide: OpenSong, Quelea (default 80), VideoPsalm.
- Max verses per slide: Quelea (5), FreeShow.
- Measure-and-fit: ProjectOn (by rendered height), G-Presenter ("Part 1 of 3"), Crater split-screen breaks verses over ~180 chars with ellipses.
- **Highlight current verse:** Crater steps through a passage with the others dimmed.

### Stepping while live
- Next/previous verse: almost all; Quelea `+` appends the next verse live; FreeShow Ctrl+Arrow; OpenWorship Ctrl+→ steps by as many verses as shown; EasiSlides next key runs past the end into following verses; Holyrics continues into next chapter; Proclaim changes reference while On Air.
- **Quick scripture over anything:** Holyrics (during any presentation, even PowerPoint), Proclaim On-Screen Bible (Ctrl+Shift+O, animated), WorshipTools Quick Scripture, EpicWorship Insta-Project, MediaShout "Fire" mode, OpenSong `S` key during presentation.
- **Embedded references in slides:** Proclaim `[[John 3:16 ESV]]` in any content item.

### Multiple translations
| Max shown | Products |
|---|---|
| 2 | EasiSlides (swap regions), MediaShout Dual Bible, OpenLP, SongBeamer, OpenSong, Praisenter, Crater split-screen |
| 3 | Holyrics (different translation per screen, map Psalm 23 EN to Psalm 22 RU), G-Presenter, SoftProjector (6 total, 3 per screen) |
| 4 | SoftPresenter (verse-aligned even when numbering differs; versification judged from chapter lengths) |
| 6 | Church Presenter (primary/secondary pair or stack of six; translations to separate screens) |
| N | FreeShow Scripture Collections (with verse offsets), OpenWorship parallel columns, Quelea 2027, VideoPsalm (versification switch EN/RU/FR) |

- **Versification mapping** (Synodal vs English) is a real problem: SoftProjector maintains three aligned Bibles; SoftPresenter and Holyrics map automatically; VideoPsalm switches schemes.

### Formatting
- Verse numbers (superscript, colour, size), reference position, translation name show/hide (Big Screen only for PD), red-letter words of Christ (FreeShow, Proclaim, G-Presenter), small caps LORD preserved (ZionWorx), section headers (Proclaim), responsive reading with leader/church labels (Holyrics), separate Bible theme from song theme (nearly all).
- Right-to-left Bibles: Big Screen auto RTL, SongBeamer (Uniscribe; long Farsi thread), SoftProjector per-version RTL flag.

## 5.4 Study and preaching extras
- **Strong's / interlinear:** Church Presenter (14,000 entries, Russian Strong's, projected dictionary card), Crater (14,700 entries, KJV reader with tagged words, Lexicon theme).
- **Cross references, names/places, maps, connection graph, notes:** OpenWorship Bible Reader.
- **Logos integration:** Proclaim (Send to Proclaim, Preaching Mode advances slides, Sermon Builder).
- **Bible Trivia and surveys:** Proclaim.
- **Verse of the Day:** FreeShow.
- **Bible audio:** OpenWorship (via OpenAI key).

## 5.5 Speech-driven scripture (2025–2026 trend)
- **Auto-detect spoken references:** Church Presenter (tiered by confidence; stages or goes live; "next verse speed" chip; logs kept 30 days), FreeShow Smart Mode (local Nemotron), Cloud of Worship (Deepgram; cooldown, de-dup, final results correct provisional ones; chapter-only references only as click targets; auto-live defaults on), Anthem (local Parakeet + Telugu model, semantic KJV search), Bible Song Pro, AnchorCast, PewBeam, SmartVerses, TajiCast, Voxxa, EmetPro.
- **Image to verses:** bible-presenter-tn (vision model reads a handwritten list, verses looked up locally).

## Decision summary

| Decision | Options | Notes |
|---|---|---|
| Text source | PD bundled + import · in-app catalogue · paid per translation · licensed in subscription · web at run time | Licensed modern translations are a revenue line for ProPresenter, EasyWorship, SongShow; indies rely on Zefania/eBible |
| Formats to import | Zefania, OSIS, OpenSong, USFM/USX, Beblia, SWORD, MyBible | Zefania is the de facto minimum |
| Input | parser · grid · search · speech | Forgiving parser with feedback line is best in class |
| Multi-translation | 2 · 3–6 · N with versification mapping | Versification matters for Slavic churches |
| Live behaviour | step verses · append · quick overlay over anything | Quick overlay without leaving current item is valued |
