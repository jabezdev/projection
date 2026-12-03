# LuxPresenter

LuxPresenter is a free worship presentation program by a solo developer (GitHub / itch.io handle Luxbane; country not stated). It exists in two editions: the main one in C# and WPF on .NET 10, and a C++20 / Qt 6 port. Both are GPL-3.0 and ship as Windows x64 installer, portable zip and patch zip; itch.io is "name your own price". No Linux build was found for either edition (the Qt CMake file stops unless the compiler is MSVC). Current versions: WPF 1.2.1 (2026-11-23), Qt 1.0.2 (2026-11-23), each with a few later untagged commits. The developer states it was built with AI models (Gemini and GPT for WPF; Claude and Gemini for Qt).

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-11-16 | Qt (first commit) | Qt source, then alert ticker, GPL license, video and scaling fixes |
| 2026-11-17 | Qt, untagged | Constrained autocomplete search with Enter-to-live |
| 2026-11-18 | WPF 1.0.0 (release published 11-17 UTC) | Songs, scripture, PPTX/PDF, libmpv video, web browser, alerts, themes |
| 2026-11-19 | WPF 1.0.1 | Dark menus, handling of unplugged projector |
| 2026-11-20 | WPF stage display; Qt 1.0.0 | Native confidence window and Wi-Fi web stage page |
| 2026-11-21 | WPF 1.1.x | Splash screen, update checker |
| 2026-11-22 | WPF 1.1.3; Qt 1.0.1 | GPU and glyph pre-warming, on-demand WebView2, stage display in Qt; web stage then made off by default |
| 2026-11-23 | WPF 1.2.0 | Main window split into services, `.lps` schedule format, LibreOffice deadlock fix |
| 2026-11-23 | WPF 1.2.1; Qt 1.0.2 | First-frame video cueing, low-end hardware video profile, headless tests (WPF) |
| 2026-11-24 to 27 | untagged | Async thumbnails, video poster frames, website text |

The whole public history spans under two weeks, so versions say little about field maturity.

## Features (current version)

**Songs and scripture**
- Song library with title search, lyrics search, favourites, editor, JSON backup / import / export.
- Slide labels (verse, chorus, bridge and so on); font, outline, shadow and alignment settings.
- Auto-capitalisation options, including a user list of words to capitalise.
- Bundled KJV; the Qt edition documents importing further versions (such as Indonesian TB) from JSON.

**Output and live control**
- Operator window plus full-screen projector output with crossfades.
- Black, clear and logo toggles; presenter-remote keys (PageUp / PageDown, period for black).
- Motion video and image backgrounds, with a per-slide background override in the data model.
- Alert ticker with saved preset messages and a queue.
- Service schedule saved as `.lps` (legacy `.fws` and `.json` still open).

**Media, documents, web**
- libmpv video and audio player; media shown as grid or list.
- PDF via PDFium; PPT / PPTX / ODP converted by a bundled LibreOffice (static pages, so presume no PowerPoint animations).
- Embedded WebView2 browser in InPrivate mode with uBlock Origin.

**Stage and system**
- Third-screen stage window and a browser stage page at `http://<ip>:8080/stage` showing clock, current slide, next slide and alerts.
- Dark and light themes, splash screen, GitHub-release update checker.

Not seen in the source or docs: NDI, MIDI / OSC, remote control from a phone, cloud sync, translations on screen, chords, timers or countdowns, import from other presenters.

## Innovative ideas

**Search box that refuses typos.** In the title and lyric-line search fields, a keystroke, space or paste is discarded if no title (or lyric line) starts with the resulting text (`HasTitleMatch` / `HasLyricMatch` in `SongsTab.xaml.cs`). The box also fills in the rest of the first match as selected text, so the operator sees the full title after a few keys. The trade-off is that matching is prefix-only while typing, and a half-remembered word from mid-line cannot be typed this way.

**Lyric-line completion that lands on the line, then Enter goes live.** Completion works on individual lyric lines as well as titles, passes the completed line on as a preview target (`ApplySearch(..., targetSlideQuery)`), and Enter acts as a double-click on the selected song. The path from "someone started singing a line" to projected slide is a few keys with no mouse.

**Spelling-variant synonyms in search.** The search treats Indonesian contracted and full forms as equal, such as "karna" and "karena" or "tlah" and "telah", which are common in hymn lyrics. It is a small hand-written table, ported to the Qt edition's `SongSearch`.

**Alerts counted in passes.** Each ticker message is queued with a number of times to scroll (default 3). When a pass finishes the count drops, and at zero the message is removed and the next one starts (`AlertService.NotifyPassCompleted`), so a nursery call does not stay up because the operator forgot it. The operator can also hide the ticker without losing the queue.

**Crossfade waits for the first decoded frame.** Video backgrounds use two decks, and the incoming one stays invisible until libmpv reports its first frame is ready; only then does the fade timer run. This removes the black flash or mid-fade pop on slow disks. Muted backgrounds also set `aid=no` so no audio is decoded, and bilinear scalers are forced for weak integrated GPUs (release notes claim testing on a 5th-gen Core i3).

**Covered output changes silently.** Per the Qt 1.0.1 notes, while Black or Logo is up, slide and background changes are instant cuts behind the cover and video is paused. Lifting the cover fades onto a scene that is already prepared.

**Unplugged projector cannot trap the operator.** On a display-change event with no second screen left, the output window drops its topmost flag and falls behind the control window; plugging the cable back restores it (`ProjectionService.OnDisplaySettingsChanged`).

**Everything bundled for an offline church laptop.** The installer carries .NET, libmpv, LibreOffice, WebView2 and an ad blocker, so PowerPoint files and web video work without other installs. The cost is size: about 992 MB installer and 891 MB portable zip, against a patch zip of about 539 kB that updates only the program.

**Network stage view is opt-in.** The web stage server is off by default and switched on from a menu, with the developer citing port 8080 security. It is read-only: a status JSON polled every 500 ms and a fixed HTML page.

**Side-by-side native port.** The same author maintains a C++/Qt rewrite that mirrors the C# design file by file and has a much larger test suite. It is notable as an AI-assisted porting exercise more than as a product feature.

## Tech stack

**Confirmed**
- WPF edition: C#, .NET 10 (`net10.0-windows`), WPF with view models; packages `Microsoft.Web.WebView2` and `PDFtoImage` (PDFium, SkiaSharp).
- libmpv through P/Invoke with the Direct3D 11 context; a WPF `MediaElement` path also remains; bundled Vulkan loader and D3D shader compiler.
- Presentations: LibreOffice headless conversion to PDF. A Python UNO bridge for live Impress control (`impress_bridge.py`) is in the tree, but nothing outside its own class calls it apart from cleanup on exit.
- Stage server: hand-written HTTP over `TcpListener`.
- Data: JSON files (songs, settings, media, schedules; `bibles.json` about 8 MB). Setup built with Inno Setup (`setup.iss`).
- Qt edition: C++20, Qt 6.12 (Widgets, Network, Svg, OpenGL), CMake, MSVC only, own libmpv wrapper, PDFium, WebView2, own ad-block code, Qt Test suites.

**Inferred**
- Windows only in practice: both editions rely on Win32 window positioning, WebView2 and D3D11. The "Linux" label in the candidate list appears wrong.
- Very early project: both GitHub repositories showed 0 stars and 0 forks, and no user reports were found.
- Performance figures in release notes (up to 70% or 80% savings, 8x text rendering) are the developer's claims and were not measured here.

## Sources

- https://github.com/Luxbane/LuxPresenter
- https://github.com/Luxbane/LuxPresenter/releases
- https://github.com/Luxbane/LuxPresenter-Qt6
- https://github.com/Luxbane/LuxPresenter-Qt6/releases
- https://luxbane.itch.io/luxpresenter
