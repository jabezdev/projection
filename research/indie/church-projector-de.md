# Church-Projector

Church-Projector is a free, open-source (MIT) church projection program from Germany, pitched in its README as an alternative to SongBeamer (the website also names ProPresenter and SoftProjector). It projects songs, Bible passages, images, PDFs, PowerPoint, video and audio. The commits are by "helmut" / Helmut Bezolt, and the website imprint names Helmut Bezolt (Molbergen) as site operator. It ships for Windows x64, Linux x64/arm64 and macOS x64/arm64. The current version is **1.1.11, released 2026-08-15**. The UI has German and English resources. Adoption is small (2 stars, 2 forks at the time of research).

## Development history

| When | Version | What landed |
|---|---|---|
| 2024-10-12 | 1.0.13–1.0.15 | Initial commit; multilingual UI; first Windows and Linux zips |
| 2024-10-18 | 1.0.16 | Linux build dropped for a while |
| 2024-12-21 | 1.0.18 | Init dialog, Bible position picker, clear history, live refresh after song edit, Enter for next slide |
| 2025-02-02 | 1.0.19 | Clock on output; slower default banner |
| 2025-11-18 | 1.1.0 | .NET 10; Linux builds return (.deb) |
| 2026-03-14/16 | 1.1.1–1.1.2 | Book-name detection fix; claimed 3–4x faster song loading; better previews |
| 2026-03-18 | 1.1.3 | PowerPoint moved to its own process; AOT compilation; Avalonia 12 rolled back to 11 (PowerPoint broken on Windows in 1.1.3/1.1.4) |
| 2026-04-02 | 1.1.5 | PowerPoint fix |
| 2026-04-06 | 1.1.6 | Toast error notifications |
| 2026-06-29 | 1.1.7 | macOS beta; first line of the next verse; line-layout engine rewritten |
| 2026-07-28 | 1.1.8–1.1.9 | macOS fixes; countdown timer; window placement restore; song-end marker |
| 2026-08-09 | 1.1.10 | UI rewrite; deb, rpm, pacman, Snap, Flatpak, AppImage |
| 2026-08-15 | 1.1.11 | Video and audio playback |

## Features (current version)

**Songs**
- SongBeamer-style `.sng` files (`#Key=Value` tags, `---` separators), read and written in place
- Folder scanned recursively and watched for changes
- Search over title and lyrics with highlighting; quick search by `#QuickFind` code
- Built-in editor; `#VerseOrder`, `#LangCount`, `#ChurchSongID` (shown as slide header)

**Bible**
- Zefania-style XML and SoftProjector `.spb` files from a watched folder
- Up to three translations side by side on one slide
- Typed reference or picker; full-text search when the input is not a reference
- Automatic split of long ranges into slides; previous/next verse
- Book names can follow the Bible file or be German, English or Russian

**Other media**
- Images, PDF (rasterised per page), PowerPoint `.pptx` (Windows with PowerPoint)
- Video and audio through LibVLC: preview, play/pause, seek, volume, mute, restart

**Operation and output**
- Slide thumbnail grid, history tab, persistent schedule of files
- One full-screen output window on a chosen monitor, black background, optional always-on-top
- Clear instantly or fade out
- Scrolling banner message, clock, countdown timer
- Shortcuts: Ctrl+Q/S/F/N/E (quick song, song search, Bible search, new, edit), Ctrl+M (banner), Ctrl+T (timer), B and F (hide)
- Per-type (song, Bible) font size ranges, alignment and colours; light and dark theme
- In-app update notice, changelog, and error report / feature request form

**Not there (open issues)**
- Mobile app (#1), multiple output windows (#6), better output configuration (#7), self-updater (#9), camera background (#14), slide transitions (#15). Backgrounds behind text are plain black in the renderer.

## Innovative ideas

Most of the app is deliberately conventional and small. These are the choices worth noting; "new" here means unusual in design, not necessarily first.

1. **Slides are pre-rendered bitmaps.** Songs and Bible passages are drawn with SkiaSharp to 1920x1080 images, and the same bitmap is used for the thumbnail grid and the output (`DrawingHelper.cs`, `MainViewModel.cs`). The preview is therefore exactly what gets projected. History entries keep those bitmaps, so recalling one needs no re-render.

2. **Text size is searched within a min/max range per zone.** Header, body and footer each have their own bounds; the renderer grows sizes a point at a time, re-wrapping words, until height or width fails. Multilingual songs (`LangCount` > 1) disable wrapping so that line pairs stay aligned.

3. **Overflow is flagged to the operator.** If text still does not fit at the minimum size, the thumbnail gets an error icon with the tooltip "Der Text überschreitet die Höhe" (the text exceeds the height). The problem is visible before the slide goes live.

4. **Bible pagination by trial layout.** For a verse range, verses are added to a slide while `MayRenderImage` says they still fit, then a new slide starts. Each slide's header shows its own sub-range, for each translation. Verse numbers are drawn as small superscripts and the wrapper avoids leaving a number stranded at a line end.

5. **Cross-translation verse mapping.** Each verse carries both a local number (what that translation prints) and a global number (alignment key) taken from the `.spb` identifiers, including an offset for verse-zero chapters. Parallel translations are matched on the global key, while headers show each translation's own numbering. This handles Psalm-style numbering differences; XML Bibles have no separate mapping, so both numbers are equal there.

6. **Dim "next line" cue on the congregation screen.** Optionally, the first line of the next verse is appended at half opacity to the current slide, marked so it never wraps. It only appears when `#VerseOrder` is complete and consistent (every entry matches a verse and every verse is listed), so a guessed order never produces a wrong cue.

7. **Automatic song-end marker.** A configurable string (default `-----`) is added to the last slide so singers know the song is over. It is skipped if the lyrics already end with it, and also requires a valid verse order. The song file is not modified.

8. **Bilingual styling from line position.** With `#LangCount=2` or more, lines alternate languages by row index; odd languages are italic and each language index has its own colour. Missing colours are generated randomly. The same colour list styles parallel Bible translations.

9. **PowerPoint in a sidecar process.** A separate Windows-only executable owns the COM automation and talks over two named pipes (commands and events) with JSON lines. This lets the main app be AOT-compiled and isolates it from Office failures. The worker exports every slide to PNG for the grid, then runs the real slideshow (so animations work) positioned on the output monitor while the app's own window hides; slide changes sync back to the selection.

10. **Cue-then-play media.** Selecting a video or audio file loads it into a muted preview player paused near the first frame; the audience sees nothing until the operator presses play. Preview and output players are then driven together, with repeated seek attempts to cope with LibVLC rejecting seeks during state changes.

11. **Countdown that keeps counting.** The timer turns amber under one minute, shows `00:00`, then counts negative in red, so overruns stay visible. It sits in the output's bottom-right corner, independent of the clock and banner at bottom-left.

12. **Files as the whole data model.** There is no database or import step: songs and Bibles are folders of existing formats with file watchers, and the schedule is just a list of file paths in `Configuration.json`. This makes switching from SongBeamer or SoftProjector data cheap. The trade-off is that nothing but the path is stored per schedule entry.

## Tech stack

**Confirmed** (csproj, source, workflow)
- C# on .NET 10; Avalonia UI (12.0.1 in the current csproj, despite the 1.1.3 downgrade note); CommunityToolkit.Mvvm
- SkiaSharp for slide rendering; MuPDFCore for PDF; LibVLCSharp.Avalonia 3.8.2 for media
- Serilog file logging; System.Text.Json source generation
- `PublishAot`, trimmed, self-contained main app
- PowerPoint worker: `net10.0-windows`, Office interop, named pipes; shared message project
- GitHub Actions builds five targets; Linux scripts produce six package formats; macOS `.app` zips
- Website API for the newest release, error reports and feature requests
- About 7,500 lines of C#; no test project in the tree

**Inferred**
- Linux packages depend on system VLC (declared in deb, rpm and pacman scripts).
- The csproj references no native LibVLC package, so video on Windows and macOS may need LibVLC supplied separately. Not tested.
- Software video/PDF/PowerPoint behaviour and performance claims were not verified by running the app.
- Windows binaries are reported by the website as unsigned.

## Sources

- https://church-projector.de/
- https://church-projector.de/Changelog/
- https://church-projector.de/Impressum/
- https://github.com/Church-Projector/Church-Projector (README, source, commit log, workflow, build scripts)
- https://github.com/Church-Projector/Church-Projector/releases
- https://github.com/Church-Projector/Church-Projector/issues
