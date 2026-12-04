# 7. Styling, templates, lower thirds and transitions

## 7.1 Where styling lives

### Option A: global settings only
- **Who:** Worship.net (font, colour, shadow, one background), SDB2 (fonts per screen A/B, margins), EpicWorship (colour, shadow dimness, size in a 1000-unit virtual canvas), OpenWorship-inno8 (Appearance page; Center or Lower Third), ProjectOn (global song and Bible fonts + per-song override), PraiseBase (master formatting + per-song override), Lyricue (global; songs restyle at once because they are text), SongPro (per song only).
- Easy to learn; the room always looks the same; no variety.

### Option B: themes per content type with levels
- **OpenLP:** Theme Manager + wizard; theme level **Song, Service or Global**; per-item override; footer template with placeholders.
- **Quelea:** global Song and Bible themes + per-item; option whether item themes override.
- **EasyWorship:** themes for songs, scripture, presentations; default per content type and per output (Main vs Alternate).
- **SoftProjector:** themes for Bible, songs, announcements and "passive", each with settings for display 2; `.spt` export; downloadable.
- **Holyrics:** every content type uses a Theme (not per-slide formatting); theme per song/slide/paragraph; tags; rules.
- **WorshipTools:** templates for Song, Scripture, Slides, Stage, Alerts, Countdowns; presets Default, Lower Third, Trendy Line.
- **Crater:** theme kinds Song, Scripture, Presentation, Strong's; precedence item → screen default → kind default; defaults per output ("Primary HDMI", "NDI Broadcast").

### Option C: cascading style hierarchy
- **VideoPsalm:** verse → song → songbook → Base; badges explain where each attribute comes from; three frames per slide (body, header, footer).
- **OpenSong:** global, per song, per set item, "style" set items (change/revert, nestable), one-time override.
- **SongShow Plus:** properties per display type and media type, property groups with "Override None".

### Option D: slide documents with linked templates
- **ProPresenter:** themes + alternate themes; text attributes (bold, builds) preserved across theme changes; apply theme to all.
- **FreeShow:** live-linked show templates, per-slide templates, first-slide templates; **Style Overwrites** with regex (e.g. emphasise `/\(.*?\)/`).
- **G-Presenter:** song templates linked (edit template → every song changes), unlink, usage counts, travel with exports.
- **Praisenter:** a template is a slide with placeholder components (title, primary, secondary).
- **Datasoul:** templates with content sources (Title, Slide, Next Slide, Clock, Timer, Alert) and filters per output.

### Option E: per-output looks
- **SoftPresenter:** a theme has templates for two-language songs, one-language songs, Bible; a theme per screen; a screen shows only boxes its template has; **theme versions** (e.g. "Offering") switch each screen's version at once.
- **theopenpresenter Looks:** Main, Confidence, Overlay presets per plugin.
- **LyricDisplay:** per-output typography with 14 built-in output templates (Transparent Lower Third, Kinetic LED Wall, Livestream Subtitle Band, Bilingual Two-Line…); fullscreen vs overlay mode remembers separate settings.
- **Church Presenter:** profile per output with per-language/per-translation looks.
- **SongBeamer:** separate formatting for NDI.

## 7.2 Text properties offered
- **Universal:** font, size, colour, bold/italic/underline, alignment (9-zone grid in Quelea), margins, outline, shadow.
- **Common:** line and letter spacing, case transforms, per-line background bands ("fit each line, widest line, full width" in G-Presenter; WorshipTools "background on text lines only"), glow, gradient fills, translucent box behind text (ProjectOn shade, Quelea highlight colour).
- **Rich:** media/video fills in text (ProPresenter), pattern fills with blend modes (Proclaim), 3D tilt (FreeShow), reflection (EasyWorship, SongShow), small caps proportion (Holyrics), per-word colour (VideoPsalm, Proclaim emphasis colour), Gaussian blur (SongShow), raw CSS (FreeShow, OpenWorship stages).
- **Legibility helpers:** EpicWorship "ShadowBloom" (radius-150 shadow underlay), Quelea low-contrast warning, OpenWorship computes 4.5:1 contrast for dark/light presets.
- **Inline markup:** OpenLP formatting tags `{r} {b} {su} {st} {it}` + user tags; SongBeamer HTML subset; Holyrics styled tags and variables (`@hora_minuto`, `@js{…}`).
- **Dynamic text / variables:** FreeShow `{key|fallback}` and Item Conditions, ProPresenter data-driven text boxes (Current/Next, timers), SoftPresenter Linked Text, theopenpresenter `{{next.notes}}`, Praisenter date/countdown patterns.

## 7.3 Fitting text
| Approach | Products |
|---|---|
| Shrink to fit box | Crater, ZionWorx (reflow when size changes), SoftProjector (renders text to image), EpicWorship, Praisenter (Reduce only / Best fit), FreeShow (shrinkToFit, growToFit) |
| Uniform size across item vs per slide | Quelea option |
| Max lines + minimum size | LyricDisplay (default 3 lines, 24 px floor; shrinks without changing slide breaks), SongBeamer (separate for NDI), FreeShow output styles |
| Binary search fit | CEF Lyrics (7 steps, `em` = min(w, h·16/9)/100), OpenLP textFit.js, theopenpresenter column fit |
| Resolution independent | VideoPsalm (prepare 4:3, show 16:9), ZionWorx (scales with display height), Crater (positions in %), EpicWorship 1000-unit canvas |

## 7.4 Theme editors
- **Layered canvas editors:** Crater (Text + Container layers, rotate/skew, 50-step undo, zoom 10–400%, **Card/Group auto-layout** so lower thirds grow with text, mesh/conic animated gradients, per-node entry/exit/verse-change motion), ZionWorx (layers with "Visible When" e.g. title only on first slide), Datasoul, Proclaim (smart guides, rule-of-thirds), theopenpresenter (JSON layout document, AI chat edits it via tool calls).
- **Wizard/form editors:** OpenLP Theme Wizard, WorshipTools Manage Templates, EasiSlides.
- **AI-assisted:** Crater "Design with AI" (builds a prompt for an external assistant, validates the pasted reply; makes no AI calls itself), theopenpresenter AI chat.
- **Sharing:** `.craterheme` zip (manifest, content-addressed media, optional fonts with licence warning), SoftProjector `.spt`, OpenLP add-ons repository, ZionWorx export, Holyrics batch export.

## 7.5 Fonts
- Bundled fonts for consistency: SoftPresenter Sans (Latin, Cyrillic, Greek), FreeShow CMG Sans, LyricDisplay 11 OFL families, Church Presenter Noto scripts (for Lottie), CEF Lyrics 8 Fontsource families, Big Screen Fixel.
- Uploadable/synced fonts: Proclaim (synced to team), theopenpresenter, Crater (bundled in theme packages).
- Problems seen: fonts don't travel with song packs (SoftPresenter), custom fonts invisible on Linux (WorshipTools forum), Google Fonts need internet (OpenWorship-inno8).

## 7.6 Lower thirds (stream and in-room)
| Approach | Products |
|---|---|
| Lower-third theme/template | WorshipTools Lower Third preset, EasyWorship lower-third themes on Alternate Output, Crater stream lower third and "straps", SoftPresenter screen theme, Proclaim Smart Media lower thirds, Worship Him green-screen templates |
| Per-output line limit | FreeShow 2-line style with `[_VB]` virtual breaks skipped, SongBeamer NDI max lines, LyricDisplay Max Lines |
| Dedicated strip output | OpenWorship-inno8 1920×360 NDI frame + auto-cropped lower-third background images |
| Designed animated graphics | G-Presenter 16 styles with In/Out animations, separate looks for lyrics and scripture; Church Presenter Lottie lower thirds (60 template styles, Detail line, complex script shaping, ATEM media pool upload); Crater per-node motion |
| Kinetic typography | LyricDisplay (8 entry presets, 4 exits, intensity profiles, deterministic seeded so preview/NDI/MP4 export match) |
| Overlay over video | SongShow Lower Third output window, ProPresenter Props/alpha, every NDI-with-alpha app |
| Chroma key templates | Worship Him "Bott Third_Green", PraiseBase chroma mode, EasyWorship chroma/alpha theme article |

## 7.7 Transitions

| Depth | Products |
|---|---|
| None (cut) | Worship.net, OpenWorship-inno8, ProjectOn |
| Fade only | OpenSong, Datasoul, PraiseBase (separate text and background fade), SDB2 (300 ms + 1.2 s scroll inside one tall song document), Quelea (fade in 750/out 400 ms; logo/black/clear fades 1 s), SongPro, ZionWorx, MediaShout (Cut, Dissolve), WorshipTools, theopenpresenter own content |
| Small set | Crater (Cut, Crossfade, Fade through black; Fast 150 ms → Very slow 1 s; per output, per content type; **Reduce motion** makes all cuts), SoftProjector (fade, fade out-in, move ×4), Lyricue (fade, slide, rotate, random), OpenLP (Fade, Slide, Convex, Concave, Zoom via reveal.js), LyricDisplay (Fade, Scale, Slide, Blur) |
| Large catalogue | SoftPresenter (19: Push, Door, Flip, Iris, Clock, Checkerboard…), FreeShow (fade, blur, spin, scale, slide ×4 with 7 easings; matching text boxes crossfade across slides), Praisenter (8 functions × directions × 11 easings), EasiSlides v4 (57), SongShow (collections by tier: Pro transitions, Ultra cinematic effects, 3D) |
| Text animations | ProPresenter 22 (by character/word/line), G-Presenter (fade, zoom, word rise, type on, cascade), VideoPsalm (8 added in 1.22), Proclaim Lyric Scrolling (upcoming lines animate in), LyricDisplay kinetic |

- **Where set:** global, per item type, per slide (most); per output (Crater, Proclaim per virtual screen, OpenWorship per screen); per layer (ProPresenter); Look transitions (ProPresenter).
- **Details that matter:** don't animate identical slides (Holyrics), outgoing slide kept whole (Church Presenter), true crossfade on transparent outputs (SoftPresenter), old deck stays until new one loads (theopenpresenter), audio fades with transitions (Big Screen), ease name shown (EasyWorship 8.1 slider), cancel vs wait when a new show arrives mid-transition (Praisenter setting).
- **Celebration animations:** Proclaim floating hearts/Amen!/Hallelujah quick screens; SongShow Christmas Goodies.

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Style scope | global · themes by type · cascade · slide templates · per-output looks | Themes by type with per-output looks is where the market is going |
| Editor | settings form · wizard · layered canvas | Canvas editor with auto-layout for lower thirds |
| Fitting | fixed size · shrink-to-fit · max lines per output | Shrink-to-fit + per-output max lines |
| Lower thirds | none · template · dedicated output · animated graphics | Template per stream output, with alpha |
| Transitions | cut · fade · catalogue · text animation | Crossfade done well beats a large catalogue; reduce-motion option |
