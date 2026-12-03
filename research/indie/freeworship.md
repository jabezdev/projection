# FreeWorship

FreeWorship is a Windows presenter for churches and live events: songs, Bible passages, slide sets, images, video, PowerPoint, camera feeds, clocks and (in Pro) webpages and Google Slides. The vendor site's footer reads "© Fruitful Harvest 10086779" with an address in Poole, Dorset, UK; individual developers are not named. It is closed-source freeware (no licence text was found on the pages read) with a paid Pro tier: £12.99/month for one PC (2-week trial) or a £250 one-off site licence for all of an organisation's computers. The newest build in the public update feed on 2026-12-03 is **3.2608.250** (x64, .NET 9); the build number points to 25 August 2026.

## Development history

The vendor publishes no changelog. Rows from 2022 on come from the public Squirrel update feed and package contents, so they show platform changes, not user-facing features. Dates are inferred from the `3.YYMM.DDx` build number (`DD`, then a build digit), which agrees with upload timestamps on the 2025-26 packages.

| When | Version | What landed |
|---|---|---|
| unknown | 1.1, 2.2 | Old versions listed by a download site; no dates or notes. |
| by 2015-02 | 2.1.5 | Listed on Soft112: songs, Bible, video, images; slides "soon" (third-party text). |
| by 2016-03 | 3.0.1 | Date of the user guide: service list, preview/live, stage display, Bashers, slide sets, timers, video streams, importers. |
| 2022-11 | 3.2211.150 | Oldest build still in the feed: .NET 6, 32-bit VC++ runtime, CefSharp 94. |
| 2023-08 | 3.2308.170 | Embedded Chromium moved from CEF 94 to 115. |
| 2023-10 | 3.2310.90 | 64-bit VC++ runtime; CEF 117 (still the version shipped today). |
| 2024-11 | 3.2411.160 to .290 | Library refresh (SQLite, Sentry, Squirrel, NetOffice). |
| 2025-05 | 3.2505.230 | Move to .NET 9; the runtime is no longer bundled in the package (about 268 MB to 198 MB). |
| 2025-06 to 11 | 3.2506.230 to 3.2511.150 | Small maintenance builds (1.5 MB deltas). |
| 2026-05 | 3.2605.160 | Maintenance build. |
| 2026-08 | 3.2608.250 | Current; package now includes a `ShaderCompiler` component. |

## Features (current version)

Sources: vendor feature pages, the Getting Started Guide shipped inside the current package (still the 2016 3.0.1 text), and identifiers in the app's libraries.

**Content**
- Songs with multiple titles and authors, typed section headers, `Repeat Chorus` shorthand, copyright and CCLI fields.
- Bibles: KJV and ASV bundled; Zefania and OpenSong import; purchasable licensed translations.
- Slide sets (text and images, per-slide timing, loop), images, local video with start/end trim, webcam or capture-card feeds.
- PowerPoint played through the installed PowerPoint application.
- Digital and analogue clocks and timers as service items.
- Song import: SongSelect, EasyWorship 2009 and 6, DreamBeam, Mission Praise, OpenLP, OpenLyrics, OpenSong, SongPro, SongShow Plus, Words of Worship.

**Operating**
- Service list with headers, per-item notes, drag reorder and saved service files.
- Separate preview and live windows; apply with Ctrl+Down; PgUp/PgDn (presenter clickers) runs a whole service.
- Output states: black (F9), logo (F10), background only (F11), content (F12); show/hide display (F7).
- Four "Bashers" for unplanned content (Ctrl+1 to 4).
- Transitions (fade, fly, zoom), gradient/image/video/camera backgrounds, per-item style overrides, UI skins and languages.

**Outputs**
- Main output with freely positioned rectangle and margins; the vendor says it can span multiple projectors.
- Stage display with item title, clock, current slide and next slide.

**Pro**
- SongSelect integration (needs a SongSelect subscription), CCL report integration, full-text Bible search.
- QuickEdit+, verse ordering (multiple arrangements per song), drag-and-drop service items, video brightness/contrast.
- Webpage and Google Slides items, child lock, priority support; the site-licence page also lists a live Twitter feed.

## Innovative ideas

Several of these are old ideas in this product (documented in 2016) that are still well designed; "unusual" here is a judgement, not a claim of being first.

1. **Bashers: a quick-fire lane outside the plan.** Ctrl+1/2/3/4 open a one-line input for a Bible reference, a free-text slide, a scrolling alert or a stage-only message; Enter puts it on screen. Nothing has to be added to the service list or database first. The last Basher used becomes the default for the session. (Guide 2.1.2 and 4.3.)

2. **Stage messages share the alert gesture.** The Stage Basher works exactly like the Alert Basher but appears only on the stage display. One learned action covers "tell the room" and "tell the band". Alerts queue one after another, and pressing Enter repeatedly repeats a message. (Guide 4.3.)

3. **Search lands on the matching verse.** "Auto-verse" means a lyric search finds the song and also pre-selects the right verse. This turns "someone started singing a line" into one search. (Vendor features page.)

4. **Edit live text without touching the output.** Right-clicking a slide in the operator list makes it editable in place, and the audience output is unaffected while typing. Inserting a blank line splits the slide in two on the spot. A setting decides whether quick edits are written back to the song database or discarded after the session. (Guide 4.4 and 2.4.3.)

5. **Live passage resizing as a paging step.** Shift-clicking selects how many verses make one slide, and PgDn then steps through the passage in chunks of that size. Arrows above and below the passage extend or shrink it by one verse without a new search. The chunk size reverts to the default when another item is selected. (Guide 4.8.)

6. **One clicker for the whole service.** PgUp/PgDn move the preview and live highlight together, and at the end of an item they continue into the next service item. Ordinary presenter remotes need no setup. (Guide 4.2.1 and 4.2.2.)

7. **Layered output with state buttons.** Logo, black and background-only hide layers while keeping the content underneath, with a separate fade time for these layer changes and for show/hide. Timers keep running while hidden. The libraries have per-layer settings types (background gradient/image/video, text, camera, webpage, PowerPoint), which suggests the renderer is built around the same model. (Guide 2.2.3, 3.4.7, 4.2.3; type names.)

8. **Child lock for house style (Pro).** The vendor pitches it as "Lock down your house style and guarantee a consistent presentaion" (sic), aimed at volunteer operators. What exactly is locked is not documented.

9. **Arrangements inside one song (Pro).** Named verse orders let one entry serve several arrangements; the pitch is "an end to duplicate songs". The libraries have a `NamedVerseOrder` type, and QuickEdit+ can re-order verses during a service.

10. **Web content as first-class service items (Pro).** Webpages can be projected and interacted with live, and Google Slides has its own item type, both on embedded Chromium. PowerPoint stays delegated to Office for formatting fidelity.

11. **Sync by moving the database.** There is no sync service. The database manager can relocate and migrate the library to any folder, and the vendor suggests Dropbox so songs can be edited on one PC while presenting on another. Conflict behaviour is not documented.

12. **Performance dial expressed as video instances.** One slider chooses whether video plays in preview, live window and output, in live and output, or in the output only. It is a plain, predictable fallback for weak PCs. (Guide 2.8.)

13. **Several alert shapes.** Beyond the scrolling alert in the guide, the current libraries contain ticker, banner, toaster and flag alert displays. This rests on identifier names only.

**Limits worth noting:** no phone or network remote, NDI or built-in cloud sync was found in the vendor pages or guide. Claims on some aggregator sites (macOS/Linux builds, mobile remote, open source) contradict the official material and the package, and were disregarded.

## Tech stack

**Confirmed** (current update package: file list, `.nuspec`, `runtimeconfig.json`, `deps.json`)
- C#/.NET 9 desktop (WPF), x64, Visual C++ 143 runtime; CommunityToolkit.Mvvm, Autofac and Microsoft DI.
- Squirrel (Clowd.Squirrel 2.11.1) installer with full and delta updates from `storage.freeworship.co.uk`; installer about 199 MB.
- Video: FFME 4.4 with bundled FFmpeg 4.x DLLs, plus WPFMediaKit/DirectShow with EVR presenter. No VLC files are in the package, although the website still says "If VLC can play it, FreeWorship can play it".
- Web items: CefSharp 117 (WPF and off-screen). PowerPoint: NetOffice interop.
- Data: SQLite (sqlite-net and System.Data.SQLite), Entity Framework 6, protobuf-net, Newtonsoft.Json.
- Other: PDFsharp, Tweetinvi (Twitter), NLog with Sentry and LogDNA sinks, a `FreeWorship.PluginAPI` (v1 and V2) with Bible plugin interfaces.
- Own assemblies: Core, DataStructures, Managers, Libraries, Bibles, Languages, ScreenController.

**Inferred**
- Transitions use WPF pixel-shader effects (`ShaderEffect`, `ShaderCompiler`, `d3dcompiler_47`).
- Licensed Bibles are delivered and gated through the plugin interface, with accounts and activation keys checked against `freeworship.co.uk` endpoints.
- protobuf-net is probably used to serialise service files or database records.

## Sources

- https://freeworship.co.uk/
- https://freeworship.co.uk/features/
- https://freeworship.co.uk/features/pro-features/
- https://freeworship.co.uk/download/
- https://freeworship.co.uk/product/pro
- https://freeworship.co.uk/fw-shop/pro-site-licence/
- https://storage.freeworship.co.uk/releases-freeworship/RELEASES (update feed)
- https://storage.freeworship.co.uk/releases-freeworship/FreeWorship-3.2608.250-full.nupkg (read in part, not run; includes `FreeWorship_-_Getting_Started_Guide.pdf`)
- https://freeworship.soft112.com/
- https://freeworship.freedownloadscenter.com/windows/old-versions/
- https://slidedog.com/blog/church-presentation-software-list/
