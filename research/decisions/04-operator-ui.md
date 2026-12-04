# 4. Operator window and live workflow

## 4.1 The core live model

### Option A: click a slide and it is live
- **Who:** ProPresenter (slides grid is the live control; Look and clears govern what shows), Proclaim (On Air mode: F5 from start, Shift+F5 from current), VideoPsalm, G-Presenter for songs/decks ("go live slide by slide"), SongBeamer, SDB2, PraiseBase, God's Assembly Songbook (iPad tap = live).
- **Pros:** fastest; one place to look. **Cons:** no staging; mistakes go straight to the room.
- **Safety additions:** G-Presenter starts black until first Go Live and previews media/web/camera silently first; Anthem's **On Air** switch freezes every output so the operator can stage changes unseen; ProPresenter Looks and Output lock.

### Option B: Preview panel then Live panel
- **Who:** EasyWorship (Schedule, Preview, Live, Resources), MediaShout (Edit View vs Presenter View with current and next), OpenLP (Library, Service Manager, Preview, Live), Quelea (Schedule + Library left, Preview centre, Live right; Space = go live), Crater (Schedule left, Preview middle, Live right, library tabs underneath), EasiSlides (Source, Preview, Output panes), SoftProjector (prepare area, live area), Datasoul (8 regions including Output Windows copy and Preview Item), ProjectOn (Order of Service, Media Storage, Preview, Live), OpenWorship-inno8 (Preview + Live panels, GO LIVE turns green "● STOP"), FreeWorship (separate preview and live windows, Ctrl+Down), CEF Lyrics (*Vista previa* → *Al aire*).
- **Variants:** Datasoul "Present Automatically" skips preview; LyricDisplay **Preview Lines** safety mode (click previews, Enter sends); Crater Ctrl+Up/Down lines up a slide in Live and shows it when Ctrl is released (gold = lined up, red = on screen, cyan = selected).
- **Cons:** two places to watch; more clicks. EasyWorship added a combined Preview+Live "Contiguous" view (7.3, subscription).

### Option C: broadcast desk (Selected / Program)
- **Anthem:** Selected and Program side by side with live minis of other outputs under Program; On Air freeze; Cmd+C text toggle.
- **Gottesdienst-Regie:** separate editor / preview / live state with ON AIR displays (0.4.0).
- LyricDisplay: red **Live** tally when on air, outlined **Cued** when master output is off; live/next status bar with wall clock.

### Option D: sequential "next" only
- **FreeShow Focus Mode** (Ctrl+Shift+F): one next/previous through the whole project, marks items played.
- **FreeWorship / ProjectOn / Quelea / OpenWorship-inno8:** PgDn at the end of an item continues into the next service item, so a clicker runs the whole service.
- **OpenWorship (indie):** pressing a key three times within 1.5 s hands control back to the presented content (clicker-friendly).

## 4.2 Window layouts seen

| Product | Layout |
|---|---|
| EasyWorship | Schedule (left top), Preview, Live, Resources (bottom: songs, scripture, media, presentations); dark theme since 7 |
| ProPresenter | Library/playlists left, slide grid centre, preview + clear/layer controls right, Media/Audio bins bottom; Action Palette Ctrl/Alt+C |
| OpenLP | Library (plugin tabs) left, Service Manager right, Preview and Live in the middle |
| Quelea / Crater | Schedule | Preview | Live, library tabs under or beside |
| FreeShow | Projects/shows drawer left, slides centre, output preview + clear buttons right, collapsible drawer bottom (media, audio, overlays, templates, scripture, calendar, functions); Ctrl+T toggles panels |
| SoftPresenter | Three columns: playlists/libraries, slides, preview + layer keys; views Service/Bible/Edit (Cmd-1/2/3); no scroll bars anywhere; "Next:" line under preview |
| G-Presenter | Service order, slides (Grid/List/Group, 2–10 per row), preview with Up Next; media drawer (M); Ctrl+B hides service panel |
| MediaShout | Script pane, cue/page editor, Presenter View with current and next |
| Proclaim | Order of Service left, slides centre, preview with up to five screens; Grid Preview vs timeline |
| SongShow Plus | Program Panel with tabs per named output; five named Presenter Window layouts |
| VideoPsalm / ZionWorx | Office-style ribbon; ZionWorx floating ribbon and persisted splitters |
| Datasoul | Toolbar, Service Plan, Song Library, Display Controls, Output Controls, Alerts, Output Windows copy, Preview |
| Bible Song Pro Studio | Dockable, stackable, lockable panels (dockview), saved/exportable layouts, panels pop out to windows |
| Church Presenter | Live preview panel with designable layout (templates, splits, named layouts), tabs lockable per screen |
| Holyrics | Separate main window and Bible window; layout options; favourites bar on top |
| Arabic Church Assistant | Top unified search + left rail (3.4.4 redesign) |
| bibletime-presenter | Four-column console |
| Worship.net | Schedule → "Output Rack" (slides of the loaded item, padded with blank rows top and bottom) |

Common panel set: **service list**, **library/resources** (tabs per content type), **slide grid of current item**, **preview**, **live/program**, **output thumbnails**, **clear/layer buttons**, **media bin**.

## 4.3 Slide views inside an item
- Grid / List / Group-by-section: G-Presenter, FreeShow (Grid, Simple, List with inline typo edit, Lyrics), Big Screen (grid with max columns, list), SoftPresenter (grid, words-only, table with size slider), Proclaim (Grid Preview, timeline), Cantara (text or grid view, thumbnail width).
- One continuous scroll of the whole service: SoftPresenter playlist, WorshipTools Full Service Scroll, EasyWorship Contiguous Schedule.
- Colour by section label (see content model).
- Auto-scroll to live: MediaShout Auto-Scroll Top/Middle/Bottom/Off; ZionWorx scroll playlist on select; G-Presenter jump button.

## 4.4 Keyboard model
- **Function-key clears** (see outputs) and **section-letter jumps** (see content model) are the core.
- **Focus-aware keys:** Crater arrows/Home/End/PgUp/PgDn act on the last clicked area; Ctrl+PgUp/PgDn steps Live even with a dialog open; a live-controls dock stays beside dialogs.
- **Number + Enter** jumps to slide N: Datasoul.
- **Clicker mapping:** PageUp/PageDown universal; LyricDisplay maps clicker `B`/`.` to blank; SoftPresenter lets each key be rebound and ships a "Like SoftProjector" preset.
- **Global search palette:** Crater Ctrl+K (per-type default action; Ctrl+Enter live, Shift+Enter add to schedule), Quelea Ctrl+K, FreeShow Ctrl+G/F8.
- **Rebindable shortcuts:** Church Presenter, Holyrics, ZionWorx, Quelea, OpenLP, SoftPresenter, LyricDisplay (11 contexts).
- **Starred quick-access in the title bar:** CEF Lyrics Ctrl+1–9.

## 4.5 Feedback and safety in the UI
- **State colours:** Crater (gold lined up / red on screen / cyan selected), LyricDisplay tally, Church Presenter red LIVE badge + "Left off" bar, Sermon three marks.
- **Pre-service checks:** LyricDisplay Production Readiness (10 areas: backend, sockets, lyrics, setlist, outputs, displays, NDI health, version, media reachability, Live Safety); Himnova first-run checklist that ticks itself; Anthem/SoftPresenter screen tests.
- **Live Safety Mode:** LyricDisplay blocks closing, destructive remote edits and update restarts during service; G-Presenter refuses to quit while output is open; Worship Deck sync refuses while presenting (409).
- **Action log:** LyricDisplay keeps 750 live-control events.
- **Notices:** SoftPresenter single status button (grey info, amber trouble with count), refusals shown as a 2.4 s chip ("That is the last slide of the playlist"); Undo instead of confirmation dialogs.
- **Settings lock:** SDB2 global settings need "Unlock" and relock on tab change.
- **Compact mode:** EmetPro under 800 px height keeps Black/Clear in the top bar and folds panels.
- **Audio of alerts to operator headphones:** LyricDisplay toast sound output device.
- **Stay awake:** OpenWorship cup (30 min – 4 h).

## 4.6 Appearance
- **Dark theme default** is now standard: EasyWorship 7, LyricDisplay "Graphite", Crater (15 themes incl. High Contrast, Nord, Dracula, Ecclesial Blue; font S/M/L; Reduce motion), Praisenter (AtlantaFX Primer Dark + 6 accents), OpenWorship-inno8, Holyrics, SongBeamer, Quelea, OpenLP (restart), Cantara (follows system).
- **Office ribbon:** VideoPsalm (touch mode, hide less-used buttons), ZionWorx, SongBeamer (Office 2021 style, big icons, customisable toolbars).
- **Interface zoom:** Church Presenter 80–200%, SoftPresenter 80–175%, Praisenter (for touch screens).
- **Touch:** VideoPsalm touch mode, SongBeamer two-finger scroll and tablet detection, OpenWorship `⋮` menus mirroring right-click, Cecylia numeric keypad / touch screen for organists.
- **Custom title bars:** Crater (frameless QML), CEF Lyrics.

## 4.7 Onboarding and help
- First-run wizards: OpenLP First Time Wizard (downloads Bibles/themes), Church Presenter (Bibles, VLC, displays), Lyricue, SoftPresenter (says what the OS will ask permission for), Himnova self-ticking checklist, LyricDisplay tour.
- Contextual help: SoftPresenter `?` explains anything pointed at; Holyrics settings search; LyricDisplay 3 s tooltips; EpicWorship relies on 33 tooltips.
- Practice mode: Crater browser "Practice" simulator with drills; G-Presenter rehearsal mode (Shift+R); Holyrics Simulate Projection (3 virtual screens).
- In-app assistants: Church Presenter "Wick" (local MiniLM), OpenWorship AI assistant that can press controls, Anthem MCP server.

## 4.8 Interface languages
| Count | Products |
|---|---|
| 1 (English) | LyricDisplay, ProjectOn, Worship.net, SongPro, Worship Him, SongShow, ZionWorx, OpenWorship-inno8 |
| 2–6 | PraiseBase (DE/EN), SongBeamer (DE/EN), Datasoul (4), SoftPresenter (5), SoftProjector (6), MediaShout (6), Proclaim (3) |
| 8–15 | WorshipTools (9), ProPresenter (~10, follows OS), Lyricue (~15 via Launchpad) |
| 20+ | Crater (21, live switch, `.qm` drop-ins), OpenSong (20), Quelea (25), Holyrics (27, some AI), VideoPsalm (28+, many machine-translated), FreeShow (31, Transifex), OpenLP (35 files), Church Presenter (35, RTL layout) |
| Plugin languages | OpenWorship: English built in, 87 language plugins with dictionary, assistant and Bible names |
| Dialects | Gottesdienst-Regie: 31 regional German variants |

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Live model | click = live · preview → live · program desk · sequential next | Commercial US: click = live with clears; open-source/EU: preview → live; newer: line-up + tally |
| Layout | fixed 3–4 panes · dockable panels · ribbon | Fixed panes with resizable splitters; dockable is rare |
| Navigation | mouse · section letters · clicker continuous | All three, with rebindable keys |
| Safety | none · tally colours · live-safety lock · readiness checks | Indies innovating here |
| Theme | OS look · dark default · many themes | Dark default |
