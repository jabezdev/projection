# eucaly

eucaly is a native macOS presentation app for churches and teams, focused on reliable projection of lyrics and media. It is written by "suku" (`sukujgrg`), a developer in Sydney, who also has a separate two-translation Bible projector, ViewTheWord. It requires an Apple Silicon Mac on macOS 26 or later. It is **proprietary, source-visible** software: official releases are free for personal, church and other non-commercial use, while commercial use, redistribution and modification need written permission. The current version is **1.48** (released 2026-11-07), notarized and self-updating. The repository has 171 commits and 2 stars.

## Development history

| When | Version | What landed |
| --- | --- | --- |
| 2026-02-03 | (first commit) | Initial code |
| 2026-03 | 1.0–1.2 | First releases, sidebar work, command palette, navigable web pages in Current |
| 2026-05 | 1.3–1.29 | Library grouping and audio library, SQLite library index, lyrics authoring guide (`SKILLS.md`), PDF crash fixes, self-update |
| 2026-08/09 | 1.30–1.35 | Lyrics editor lifecycle, native AppKit sidebar outline, Sparkle updates, side-by-side lyric columns |
| 2026-10-04 to 10-18 | 1.36–1.41 | "AltView" semantic text output, then AltView media over SRT; configurable multiple destinations; lyric cleanup |
| 2026-10-22 | 1.42 | Independent workspaces and NDI outputs; macOS 26+ only; AltView and SRT removed |
| 2026-10-25 | 1.44 | OMT outputs beside NDI, shared network layer |
| 2026-10-31 | 1.46 | Confidence (stage) monitor made coherent |
| 2026-11-07 | 1.48 | Reusable Profiles only, per-workspace Profile Target, multi-select Preview, AV1 network video, toolbar and performance work |

Dates are from GitHub releases (UTC) and commit history.

## Features (current version)

**Workflow**
- Sidebar → Preview → **Current** → output. Nothing changes Current without an explicit Load, Switch or Clear.
- Library folder on disk, playlist, multi-select into one Preview, keyboard navigation throughout.
- Up to four named workspaces, each with its own Current, as tabs or separate windows.

**Content**
- Lyrics from plain `.txt`: section headings, `---` breaks, `#title:`, CCLI/SongSelect footers.
- Meaning, Translation and Transliteration components, stacked or in columns.
- PDF pages, images, video, and live capture of another app's window (native outputs only).
- Background visual layer and independent background audio layer.
- No built-in Bible and no slide designer.

**Outputs**
- Several native monitors, each assigned explicitly; Identify and custom monitor names.
- NDI (separately installed runtime) and OMT (bundled) sources at 1080p30 with audio and alpha or chroma key.
- Reusable appearance Profiles; built-ins are Audience, Confidence and Lower Third.
- Confidence monitor: Current above Next with a 24-hour clock behind.

**Library and editing**
- Full-text search (filenames and `.txt` content) in a `Cmd+F` palette.
- Built-in lyrics editor with Clean Up Lyrics review.
- Signed Sparkle self-updates.

## Innovative ideas

**1. Preview/Current as a hard contract.** Browsing, search results, tab switches and window focus can never alter what is live. The rule is written as a "Media Flow Contract" that every media type, including window capture, must satisfy; a type that cannot is treated as a design bug (`AGENTS.md`). Search and Preview activation stay private even while output is running.

**2. Workspaces as independent programs.** Each workspace has its own Current, Preview, action clock and media player, so different rooms or feeds run different content at once from one app. An output belongs to exactly one workspace, and Show never takes another workspace's output; moving one is an explicit, preflighted action. A live NDI/OMT source can move between workspaces without restarting the sender, so receivers keep the same connection.

**3. Fail closed on displays.** There is no automatic monitor choice or fallback, even with a single monitor. Assignments follow the macOS display UUID, and a disconnected, mirrored or ambiguous monitor stops projection rather than moving it elsewhere; reconnecting needs an explicit Show (`docs/projection-monitors.md`). Monitors keep remembered numbers and operator-given names such as "Front Left TV", with a three-second Identify overlay.

**4. Readability warnings on operator cards.** Preview and Current lyric cards show "Small projected text" when a component cannot fit at 32 projection points on the selected display, or its requested size is smaller. The probe uses the same layout geometry and SwiftUI font metrics as projection, and the hint differs by cause (raise font size, or shorten or add space). It never truncates text and never appears on the audience screen.

**5. Reviewed, deterministic lyrics cleanup.** Clean Up Lyrics fixes pasted characters and encoding artifacts, joins PDF line wraps, labels unheaded stanzas (suggesting Chorus for repeats), applies natural casing and optionally strips chords, links and performance notes. It produces a categorised before/after draft that writes nothing until applied, and it protects title and licence lines by reusing the projection parser (`LyricsCleanupEngine.swift`, `LyricsParser.swift`). It uses Apple's NaturalLanguage for language detection, not a cloud model.

**6. Multilingual lyrics as typed components.** `Meaning`, `Translation` and `Transliteration` markers inside a slide become separate roles with their own typography, always ordered the same way. In column layout widths follow relative font size, so Meaning takes half the width of a full-size column. The parser also tolerates hidden Unicode characters in pasted headings (`docs/sample-hidden-marker-lyrics.txt`).

**7. Plain files as the source of truth.** Songs are editable `.txt` files and the playlist is a JSON file under the library root with relative paths and stable IDs. SQLite FTS5 holds only derived metadata, is reconciled incrementally, and a corrupt index is quarantined and rebuilt (`SEARCH.md`). Cached listings appear at launch before the scan finishes.

**8. Network output isolated in helper processes.** Each NDI or OMT destination runs in its own `eucalyNetworkHelper` process, talking over authenticated Mach IPC; the UI process loads neither SDK. A crash or failure retires one output only. Ownership fences and content epochs stop a previous workspace's frames or audio leaking after a transfer (`docs/network-output-architecture.md`).

**9. Rendered feeds without screen capture.** Network outputs are composed directly from the accepted content with Metal into packed UYVY (opaque) or UYVA (with alpha) buffers, so lyrics are keyable and no display or dummy window is needed. One workspace player is shared by all its outputs. Background music goes to exactly one chosen destination and is never silently rerouted.

**10. Window capture as an ordinary slide.** A window picked with the system ScreenCaptureKit picker goes through Preview and Current like any other item, and permission is requested only on that action. This is also how it coexists with other tools: the developer's Bible app keeps its own projection and styling.

**11. Agent-ready repository.** `SKILLS.md` is a lyrics-authoring guide meant for AI agents, including a rule never to invent copyright or CCLI data. `.codex/agents/` defines specialist roles (presentation core, media engine, NDI transport and others) plus an independent reviewer, with a validator in `scripts/test-codex-agents.py`. This concerns how the app is built and how content is authored; the app itself has no AI feature.

**Limits worth noting.** The developer states that NDI and OMT still need physical receiver and long-session qualification before production use (`README.md`, `TODO.md`). There is no phone or web remote, cloud sync or collaboration in the current docs.

## Tech stack

**Confirmed** (source, README, docs)
- Swift, SwiftUI with substantial AppKit (windows, sidebar outline, settings, toolbar, search palette).
- AVFoundation/AVKit, PDFKit, ScreenCaptureKit, Metal, NaturalLanguage.
- SQLite FTS5 through the system `SQLite3` library.
- Sparkle 2.9.6 (the one Swift package pinned), Ed25519-signed feed on GitHub releases.
- Helper executable with C bridges to NDI 6.3 (not bundled) and OMT SDK 1.0.0.19 (bundled `libomt`, `libvmx`).
- Xcode project, Makefile, Python release scripts; GitHub Actions validates only, signing and notarization are local.
- Large XCTest suite covering outputs, network transports, search, parser and UI behaviour.
- Includes `scripts/extract_pro6_lyrics.py` to pull lyrics from ProPresenter 6 files.

**Inferred**
- Single-developer project with heavy AI coding-agent use (Codex agent definitions, `codex/` branch names).
- State is stored as local JSON documents and macOS preferences with no server component.

## Sources

- https://github.com/sukujgrg/eucaly (README, LICENSE, COMMERCIAL.md, AGENTS.md, SKILLS.md, SEARCH.md, TODO.md, source tree)
- https://github.com/sukujgrg/eucaly/releases
- https://sukujgrg.github.io/eucaly/
- https://github.com/sukujgrg/eucaly/tree/main/docs (projection-monitors, network-output-architecture, ndi-runtime, omt-runtime, self-updates, output-profiles-implementation)
- https://github.com/sukujgrg/ViewTheWord
