# Anthem (Euthus)

Anthem (originally launched as **Euthus**, from the New Testament Greek *εὐθύς*, "immediately") is a speech-driven worship presentation desktop application that listens to a live sermon, detects spoken Bible references and read-along cues, and projects verses onto sanctuary and livestream screens within roughly a second alongside songs, chord charts, slides, media, and dated service plans. It is built by solo developer **Ratnakar Boddu** (GitHub `Rtnkr`), whose work reflects an Indian and global church context (including dedicated on-device Telugu sermon recognition and multi-accent speech testing). Platforms are **macOS 14 Sonoma or later** (Apple Silicon and Intel, `Anthem-1.1.2.dmg`) and **Windows 10/11 64-bit** (`Anthem-Setup-1.1.0-x64.exe`). The software is closed-source (distributed via a releases-and-docs GitHub repository; `Rtnkr/euthus` redirects to `Rtnkr/anthem`) and **free ($0)** for churches, charities, schools, and personal use under the **PolyForm Strict License 1.0.0**, which permits noncommercial use while forbidding modification, redistribution, or commercial sale. Zero accounts, analytics, or telemetry are collected. The current release is **v1.1.2** (macOS Sparkle build 22), published **2026-11-28** (with the latest Windows installer at **v1.1.0**, published **2026-11-25**).

## Development history

Pre-rebrand Euthus milestones (`0.6`–`1.3`) are preserved in the repository's `telugu-model-1` tag commit history (`f576608`) prior to the 2026-11-23 rename to Anthem.

| When | Version | What landed |
|---|---|---|
| 2026-11-07 | Euthus 0.6–0.7 | Initial public macOS releases: spoken references, quotes and read-along, Preview/Program, 4 outputs + NDI, pre-built KJV meaning-search index, low-power-core indexing |
| 2026-11-07 | Euthus 0.8 | Switched primary STT to on-device NVIDIA Parakeet (Apple Speech fallback); phonetic mishearing recovery for commands/books; sentence-end gating; paraphrases restricted to Suggestions |
| 2026-11-18 | Euthus 1.0–1.1 | Full service presenter: dated service plans, Ultimate Guitar & ChordPro songs with stage chords, PDF/PPT/Keynote import, looping sections (5–60s), drag-resizable Stage Screen Designer |
| 2026-11-21 | Euthus 1.3 | Local MCP AI assistant connector (`euthus-mcp`) allowing Claude or other MCP clients to build plans, import songs, render 1080p slides, and drive screens |
| 2026-11-23 | `telugu-model-1` & Anthem 1.0 / 1.0.1 | On-device Telugu speech model (`AI4Bharat IndicConformer`, 706 MB); rebrand to **Anthem**; macOS support broadened to 14 Sonoma+; first **Windows x64** release; **PolyForm Strict 1.0.0** licence |
| 2026-11-25 | v1.1.0 | macOS 26 Liquid Glass UI, off-main-thread NDI, preloaded media backgrounds; major Windows parity update (Ultimate Guitar search, Telugu STT, cross-OS Sync folder, Linked PCs, phone remote, Stream Deck) |
| 2026-11-26 | v1.1.1 | Per-slide lower-third variants for picture slides (Stream/ATEM outputs composite the lower-third graphic over the key colour while room projectors show the full image) |
| 2026-11-28 | v1.1.2 | Strict Manual mode (mic detections and voice commands stay in Suggestions without moving Selected verse or screen); multi-clause book/verse tracking; fewer stray paraphrase cards |

## Features (current version)

- **On-device sermon listening & verse detection**
  - Recognizes spoken references (*"Romans eight twenty-eight"*), multi-part citations (*"Colossians chapter one… verse 9 to 10"*), unreferenced quotes, and read-along voice commands (*"verse 9"*, *"verses 10 to 13"*, *"next verse"*).
  - Voice-triggered translation switching (*"read it in the NIV"*, *"put this in Telugu"*).
  - Runs 100% locally using NVIDIA Parakeet (~450 MB English model) and an optional AI4Bharat IndicConformer model (~706 MB) for Telugu sermons on Mac and Windows (`v1.1.0+`).
  - Auto vs. Manual listening modes, built-in microphone level/gain tester, and diagnostic logging.
- **Scripture & study tools**
  - Bundled public-domain KJV; imports user-supplied **Zefania XML**, **OpenSong XML**, and **MyBible (`.SQLite3`)** modules (with unreadable files explicitly listed in Settings).
  - Instant run-together type-ahead (`joh3`, `ps23`, `song of sol 2`), semantic topic/phrase search (*"do not worry about tomorrow"*), persistent verse chip queue, one-click Suggestions panel, and built-in word-study **Lexicon**.
- **Songs, slides & media**
  - Direct **Ultimate Guitar** search and one-click import, plus **ChordPro** and plain chords-over-lyrics paste conversion.
  - Key transposition, CCLI metadata, custom song order, 1–4 lines per slide with automatic balanced line splitting, and single-key section jumps (`V`, `C`, `P`, `B`, `I`, `E`, plus `V`+`2` for Verse 2).
  - Custom text/image/video slide decks (copied into app storage so moved source files never break a deck), Finder-style watched Media folders, per-item motion backgrounds, and **Studio** sermon notes/slides exportable to PDF or Markdown (Mac; PDF/PowerPoint/Keynote import also Mac-only in `v1.1.x`).
- **Service plans & operator console**
  - Per-date service plans with sections, thumbnails, countdowns, **stage-timer cues**, copy-from-previous-week, and 5–60s pre-/post-service looping sections.
  - Side-by-side **Selected** and **Program** monitors with live sub-thumbnails of secondary outputs, **On Air / Preview** hold toggle (`⌘L`), toggleable **Clear Text** (`⌘C`), **Blank Screen** (`⌘B`), and one-click **Quick Screens** (`Logo`, `Blank`, custom).
- **Outputs, sync, remote & AI**
  - Up to four simultaneous outputs (physical displays, floating windows, or Mac **NDI**) typed by role: **Audience**, **Stage** (customizable drag-and-resize confidence layout with chords over lyrics, full next slide, clock, and countdown), and **Stream / ATEM** (chroma-key lower thirds for text and dual-variant pictures, full-screen for regular media).
  - Targeted nursery/parking **Alerts** (routed per screen, defaulting to Stage, positioned never to cover lyrics/scripture).
  - Cross-platform **Sync** folder, LAN **Linked** Macs/PCs mirroring live verses, live-picture **phone remote**, **Stream Deck / Companion / OSC** control, and Mac **MCP AI connector** (`anthem-mcp`).

## Innovative ideas

### 1. Local dual-model ASR (English + Telugu) with phonetic mishearing recovery
Rather than streaming church audio to paid cloud APIs, Anthem runs NVIDIA Parakeet (~450 MB) and an optional AI4Bharat IndicConformer Telugu model (~706 MB) entirely on the local machine, keeping Apple's speech engine as an automatic fallback (`PRIVACY.md`, `telugu-model-1`). On top of raw transcription, a domain-specific parser rescues room-acoustics mishearings using structural context—resolving *"Travers 29 verse 13"* to Proverbs 29:13, *"next to us"* or *"next, please"* to next verse, *"put this in LLD"* to NLT, and *"put this intelligent"* to Telugu. It also waits for sentence boundaries so conversational remarks like *"Next week we will meet…"* never accidentally advance a verse (Euthus `0.8` changelog).

### 2. Confidence-tiered automation and a quarantine-grade Manual mode
Anthem separates explicit spoken references from looser unreferenced quotes or paraphrases: fuzzy resemblances are routed strictly to right-hand **Suggestions** cards (`operator-dark.png`) and never auto-projected on their own (Euthus `0.8`). When the operator switches to **Manual** mode (hardened in `v1.1.2`), incoming speech detections and voice commands are completely isolated inside Suggestions—they cannot overwrite the operator's Selected preview, jump the chapter list, or alter the live Program output until clicked.

### 3. In-bundle MCP server (`anthem-mcp`) with automatic pre-AI backups
The macOS app embeds a local Model Context Protocol binary (`/Applications/Anthem.app/Contents/MacOS/anthem-mcp`) that connects desktop AI assistants such as Claude directly to the running presenter over its local remote-control socket (`docs/AI-ASSISTANT.md`). Pastors or volunteers can ask the assistant to assemble a dated service order, pull songs with chords from Ultimate Guitar (avoiding LLM-hallucinated or pasted copyrighted lyrics), draw custom 1920×1080 announcement graphics with iterative visual previews, or inspect live output via screenshots. Before applying any AI-initiated mutation, Anthem automatically backs up songs, decks, and plans into `Application Support/Anthem/Backups` (at most once every 10 minutes).

### 4. Role-typed outputs with dual-asset picture lower-thirds
Assigning each of the four outputs as **Audience**, **Stage**, or **Stream / ATEM** lets a single plan cue render three tailored views simultaneously (`README.md`, `confidence.png`). Stage screens show chord-over-lyric lines and a user-designed next-slide/timer canvas, Audience screens get full-bleed slides, and Stream/ATEM outputs place text over a chroma-key colour while keeping regular photos and videos full frame. In `v1.1.1`, picture slides gained an optional companion lower-third image variant so broadcast switchers key a lower-third banner while room projectors display the full-screen poster from the same cue.

### 5. Broadcast-style Selected/Program desk with On Air freeze and non-occluding alerts
The single-window operator console (`operator-dark.png`, `windows.png`) places **Selected** and **Program** side by side, embedding live miniature previews of secondary outputs (`Output 2`, green-key `atem mini`, `Output 4`) directly beneath Program. Turning off the **On Air** switch (`⌘L`) freezes all physical and NDI screens on their current frame so the operator can stage changes on Program unseen, while `⌘C` toggles text off and back on non-destructively (Euthus `1.1`, `1.3`). Alerts default to the Stage screen only and lay out around active text so urgent callouts never obscure scripture or lyrics (`v1.0` notes).

### 6. Ultimate Guitar & ChordPro pipeline with stage-exclusive chords
Instead of maintaining separate musician PDFs and congregation lyric decks, Anthem searches Ultimate Guitar directly from the Songs `+` menu, converts raw chords-over-lyrics sheets into ChordPro on paste, supports key transposition, and splits long lines into balanced halves so projected words stay large (Euthus `1.0`–`1.1`, Windows `1.1.0`). Chords render above the words exclusively on Stage outputs while Audience and Stream screens receive clean lyrics from the same song item.

### 7. Core-pinned background indexing, resilient media storage, and zero-cloud sync
To maintain ~1-second verse latency without first-launch stalls or audio dropouts, Anthem bundles a pre-built semantic search index for the KJV, pins any background index builds to Apple Silicon low-power efficiency cores away from live speech recognition, and moves NDI transmission off the main thread (Euthus `0.7`, Anthem `v1.1.0`). Imported slide media is copied into managed storage so moved source files never break a service, damaged library files are quarantined rather than overwritten, and looping sections wait for embedded videos to finish before advancing (`0.7`, `1.1`). Across booths, **Linked** Macs and Windows PCs mirror live verses over LAN, while a shared **Sync** folder synchronizes libraries across operating systems without cloud accounts (`v1.1.0`).

## Tech stack

- **Confirmed**
  - **macOS client (`Anthem-1.1.2.dmg`, ~78 MB):** Native **Swift** and **SwiftUI** (`Rtnkr/Rtnkr` profile README; `swiftui` repo topic) targeting macOS 14.0+ (Universal Apple Silicon & Intel), adopting macOS 26 Liquid Glass APIs (`v1.1.0`), Apple Speech fallback, **Sparkle** (`appcast.xml` with EdDSA `sparkle:edSignature`), and a bundled CLI MCP server (`Anthem.app/Contents/MacOS/anthem-mcp`). Local storage in `~/Library/Application Support/Anthem`.
  - **Windows client (`Anthem-Setup-1.1.0-x64.exe`, ~110 MB):** **TypeScript** and **Electron** (`Rtnkr/Rtnkr` profile README) for 64-bit Windows 10/11, storing data in `%APPDATA%\Anthem`. Both macOS and Windows installers are unsigned.
  - **Speech & search models:** On-device **NVIDIA Parakeet** (~450 MB) for English ASR and **AI4Bharat IndicConformer** (MIT, ~706 MB `anthem-te-1.zip`) for Telugu ASR, plus a bundled KJV semantic/meaning-search index.
  - **Protocols & formats:** NDI output, OSC, Stream Deck / Companion, local HTTP/WebSocket remote protocol; SQLite (`MyBible .SQLite3`), Zefania XML, OpenSong XML, ChordPro, and Ultimate Guitar HTML `js-store` scraping (evidenced in companion repo `Rtnkr/chords-pro-convertor`).
- **Inferred**
  - Cross-platform local execution of NVIDIA Parakeet and AI4Bharat IndicConformer (~450 MB and ~706 MB archives across macOS arm64/x86_64 and Windows x64) strongly points to an embedded **ONNX Runtime** (`sherpa-onnx` or direct ONNX/Core ML bindings) inference pipeline.
  - Windows packaging (`Anthem-Setup-1.1.0-x64.exe`) follows the `electron-builder` NSIS x64 installer convention.

## Sources

- https://github.com/Rtnkr/anthem (and redirected https://github.com/Rtnkr/euthus)
- https://github.com/Rtnkr/anthem/releases (tags `telugu-model-1`, `v1.0`, `v1.0.1`, `v1.1.0`, `v1.1.1`, `v1.1.2`, plus `appcast.xml`)
- https://github.com/Rtnkr/anthem/blob/main/README.md
- https://github.com/Rtnkr/anthem/blob/main/CHANGELOG.md
- https://github.com/Rtnkr/anthem/blob/main/PRIVACY.md
- https://github.com/Rtnkr/anthem/blob/main/LICENSE.md
- https://github.com/Rtnkr/anthem/blob/main/docs/AI-ASSISTANT.md
- https://github.com/Rtnkr/anthem/blob/f57660852e2f6dd26a05afcd475f1dc0ac5c7077/CHANGELOG.md (pre-rebrand Euthus `0.6`–`1.3` history)
- https://github.com/Rtnkr/Rtnkr and https://github.com/Rtnkr/chords-pro-convertor
