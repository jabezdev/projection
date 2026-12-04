# 1. Tech stack

The first decision and the hardest to undo. It sets which OSes you reach, how output is drawn, how video plays, and how heavy the app is.

## 1.1 App runtime and language

### Option A: Electron (Chromium + Node)
The most common choice by far, especially for new indie apps (about 45 products).
- **Who:** FreeShow (Electron 45 + Svelte 3), G-Presenter (Vue 3), WorshipTools Presenter (inferred), VerseView 10/11, OpenWorship (React 19), Crater v1 (Astro + SolidJS, later abandoned for Qt), LyricDisplay, Himnova Live, Bible Song Pro, Gottesdienst-Regie, Lumen Presenter, ClearStage, ZionCast, CEF Lyrics, Ramedia, Worship Presentation Assistant, VezyWorship (Quasar/Vue), AnchorCast, Anthem (Windows build only), EpicWorship Neo, bibletime-presenter, Big Screen (indie).
- **How:** each output is a `BrowserWindow` rendering HTML/CSS. Operator UI frameworks: React (most), Svelte, Vue, Solid, or none (ClearStage, ZionCast, AnchorCast use vanilla JS). State lives in Zustand / Svelte stores / Pinia; windows talk by IPC. Packaging by `electron-builder`, updates by `electron-updater` against GitHub Releases.
- **Pros seen:** one codebase for Win/Mac/Linux, web remotes reuse the same components, CSS gives rich text, OBS browser sources come free.
- **Costs seen:** 100–280 MB installers; FreeShow drops OS versions each time Chromium does (Win 7/8 after 1.2.4, macOS 10.15 after 1.4.9, macOS 11–12 after 1.6.7); capture for NDI needs offscreen rendering plus GPU readback (FreeShow wrote a native `osr-capture` addon); G-Presenter moved the stage display into its own process to stop video stalls; FreeShow FAQ tells weak PCs to turn off NDI/stage mirror.

### Option B: Tauri (Rust + system web view)
- **Who:** Worship Q, Cloud of Worship (with a pinned Electron helper only for offscreen NDI), EmetPro (SvelteKit), Scripture Pod, Voxxa, TajiCast, Lentera Worship, Projecult, live-church-captions, SmartVerses (inferred), Cantara 3 tried Tauri+Leptos first, then Dioxus.
- **How:** Rust backend (rusqlite, axum WebSockets, mdns-sd), web front end in the OS web view (WebView2 / WebKitGTK / WKWebView).
- **Pros:** small installers, Rust core for servers and media, signed updater built in.
- **Costs:** web view differs per OS (video codecs on WebKitGTK depend on GStreamer; Cantara works around it); no offscreen capture, so NDI needs a helper (Cloud of Worship ships Electron just for that).

### Option C: Native per-platform UI over a shared core
The big commercial apps.
- **ProPresenter:** Swift/AppKit/SwiftUI on Mac, C#/WPF (moving to WinUI) on Windows, job posts for a C++/Rust "core"; 7.0 rewrote both platforms "for parity". Metal on Mac, DirectX/OpenGL on Windows; needs .NET Desktop Runtime.
- **EasyWorship:** Embarcadero Delphi, moving to FireMonkey (FMX) for one Win+Mac codebase; own render engine on DirectX/Metal/OpenGL; Mac port 2019 "migrated" from Windows code.
- **Proclaim:** C++ installer stub, probably C++/.NET core; slides rendered as images.
- **Eucaly, Top Presenter, Anthem (Mac):** Swift/SwiftUI + AppKit; AVFoundation, PDFKit, Metal, Sparkle updates.
- **Slovo:** AppKit on Mac, separate C#/Avalonia app on Windows.

### Option D: .NET on Windows (WinForms / WPF / WinUI / Avalonia)
- **WinForms:** EasiSlides, VideoPsalm (inferred), Worship.net (VB.NET), PraiseBase Presenter, MediaShout (WinForms or WPF + Telerik, .NET 4.8.1).
- **WPF:** FreeWorship (.NET 9, CefSharp, FFME video, Squirrel updates), Open Adoration, MessageFlow Media, LuxPresenter (libmpv over D3D11), Worship Him, SalmosPro.
- **WinUI 3:** Open Sacred Music.
- **Avalonia (cross-platform .NET):** church-projector-de (SkiaSharp slides, LibVLCSharp, AOT), Slovo Windows.
- Windows-only in practice except Avalonia.

### Option E: Delphi / Pascal
- **Delphi VCL:** SongBeamer (Inno Setup), ZionWorx (Direct2D output), VisioBible, EasyWorship.
- **Lazarus/Free Pascal:** Cantara 2, Show Slid, Diatar (legacy).
- Long-lived, fast native Windows apps; hard to hire for; cross-platform needs FMX or Lazarus widget sets.

### Option F: Java / JVM
- **JavaFX:** Quelea (OpenJFX 25, bundled Azul JRE), Praisenter (JavaFX 26 + AtlantaFX), EpicWorship 1.x, Holyrics (Java 8 + VLC; ES5.1 scripting via Nashorn).
- **Swing:** Datasoul, SDB2 (one 3,593-line main window), Cecylia.
- **Kotlin + Compose Multiplatform:** Church Presenter (Skia canvas for UI and output; ~80 Gradle modules; JCEF for web; vlcj for video; same code on Android/iOS).
- Bundled JRE makes 175–250 MB downloads; Holyrics says "Java 9 does not work".

### Option G: Qt (C++ or Python)
- **C++/QML:** Crater v2 (Qt 6.11, Qt Quick on RHI = D3D11/Metal/Vulkan, budgets: cold start < 1.5 s, < 150 MB RAM), Lumen (orisabinone), SoftProjector (Qt Widgets), Sermon (Qt Widgets).
- **Python:** OpenLP (PySide6; audience display is a `QWebEngineView` running reveal.js + textFit.js), ProjectOn (PyQt5), Vista Presenter (PySide6), Prompt Live (PyQt6), Lyrical (PySide 1 / Qt4).
- Crater's rewrite from Electron to Qt is the clearest case of an indie leaving Electron for speed and size.

### Option H: Rust native GPU
- **egui + wgpu:** SoftPresenter (vello + parley text, ~227k lines, winit), Omni Presenter, Worship Presenter KR (egui operator, wry web view for the output in a separate process).
- **iced:** SolideoWorship.
- **gpui:** VideoPsalm-GPUI.
- **Dioxus:** Cantara 3 (web view on desktop, SSR for phone stream).
- **Slint (C++):** ProyecThor.
- Smallest footprint and own GPU output, but text layout, video and IME must be built or wired by hand.

### Option I: Pure web app (browser is the runtime)
- **Who:** Big Screen (SaaS, GWT history, OPFS caching, PWA), WorshipScreen (Vue SPA), GospelSlides (ASP.NET), CueWorship Slides, acts2-phyto (TanStack Start + Supabase + Cloudflare Durable Objects), Gospel Presenter (Hono on Node or Cloudflare, wa-sqlite on OPFS), Worship Studio (one `index.html`), Serif, Worship Deck (Go API + React), Royman, theopenpresenter.
- **How:** operator page and output page are two browser windows synced by BroadcastChannel / localStorage events / a WebSocket relay; Big Screen ships a Chrome extension to restore fullscreen windows.
- **Costs:** fullscreen placement on the right monitor is manual or extension-assisted; offline needs service workers/OPFS.

### Option J: Other
- Xojo (OpenSong), Perl + GTK + C output (Lyricue), Vala + GTK (Floodlight), Flutter (Diatar, VerseCast mobile, ZionWorx remote inferred), Tkinter (Kinak), Go (Worship Deck), Chrome extension (chrome-bible-utilities), native Android (WorshipFlow Presenter).

## 1.2 Output renderer

| Approach | Products |
|---|---|
| HTML/CSS in Chromium/web view | All Electron/Tauri/web apps; OpenLP (QtWebEngine + reveal.js); Worship Presenter KR (wry) |
| Own GPU engine (DirectX/Metal/OpenGL) | ProPresenter, EasyWorship, Proclaim (pre-rendered slide images), MediaShout (inferred), SongShow Plus (DirectX 9, broken on new Intel iGPUs without D3D9On12) |
| Direct2D | ZionWorx |
| Skia | Church Presenter (Skiko; Metal/OpenGL/D3D picked at runtime with software fallback), church-projector-de, LuxPresenter |
| Qt Quick scene graph (RHI) | Crater v2 (same `ProjectionScene.qml` for every window and the headless NDI renderer), Lumen |
| wgpu / vello | SoftPresenter, SolideoWorship, Omni Presenter |
| JavaFX scene graph | Quelea, Praisenter, EpicWorship 1.x |
| Java2D / GDI+ / Cairo | Datasoul, Worship.net, Floodlight |

Patterns:
- **One render path for all outputs** is the common goal: Crater, Church Presenter and FreeShow all reuse the window renderer offscreen for NDI/SDI/browser source.
- **Graphics backend ladders** appear in apps that met driver bugs: Church Presenter switched Windows from D3D to OpenGL and back, then added software; Crater has a `GraphicsLadder` (D3D11 → OpenGL → WARP → software).

## 1.3 Video engine

| Engine | Products |
|---|---|
| Chromium `<video>` | Electron/web apps (FreeShow syncs audio as master clock; G-Presenter shared clock) |
| FFmpeg libraries | EasyWorship (default since 7.2.1), ZionWorx, FreeWorship (FFME), SongBeamer, SoftPresenter, SolideoWorship (ac-ffmpeg), ProPresenter (inferred) |
| libVLC | Holyrics, Quelea (also GStreamer historically), Church Presenter (user must install VLC), church-projector-de, Datasoul 2.1, Cecylia, OpenLP (VLC + Qt Multimedia) |
| libmpv | Himnova Live, LuxPresenter, ProyecThor |
| GStreamer | Floodlight, Lyricue, Datasoul 2.0, Cantara (via WebKitGTK) |
| OS media | AVFoundation (Mac natives), DirectShow (older Windows apps), JavaFX Media, Qt Multimedia (Crater) |

Old apps that depended on QuickTime/DirectShow codec packs (EasyWorship, K-Lite) moved to bundled FFmpeg to stop codec support calls.

## 1.4 Local storage

| Approach | Products |
|---|---|
| SQLite | MediaShout (7.4+), VideoPsalm, FreeWorship (EF6), Crater (FTS5, versioned SQL migrations, separate Bible DBs), Himnova (Drizzle, FTS5), CEF Lyrics (FTS5, `BBCCCVVV` verse ids), G-Presenter (sql.js in memory), Sermon, Show Slid, MessageFlow, OpenPresenter, Worship Q, EmetPro, Top Presenter, most Rust apps |
| JSON files | FreeShow (`electron-store`, one `.show` JSON per song, `projects.json`, history capped at 30 MB), VideoPsalm settings, Cantara 3, ClearStage, AnchorCast, Eucaly |
| Song-per-file text/XML | OpenLyrics XML (OpenLP export), OpenSong XML files, SongBeamer `.sng`, Datasoul `.song`, Church Presenter `.song`, Cantara plain text |
| Embedded DB engines | EasyWorship (unnamed, per-record locking, shareable on a network drive), Quelea (HSQLDB), EpicWorship (Derby + Hibernate), Proclaim (unnamed), ZionWorx (unnamed) |
| Browser storage | IndexedDB/Dexie (acts2-phyto, Cloud of Worship, Royman), OPFS (Big Screen, Gospel Presenter wa-sqlite) |
| Cloud-first | WorshipTools, Proclaim, Big Screen, WorshipScreen, CueWorship: the local copy is a cache |

## 1.5 Packaging, updates, signing

- **Windows installers:** NSIS (≈37 products, mostly Electron), Inno Setup (SongBeamer, Crater, OpenLP-era, Quelea, Cantara 2), MSI (VideoPsalm, Proclaim, EasiSlides), Squirrel (FreeWorship), MSIX / Microsoft Store (Church Presenter, Praisenter, LyricDisplay, OpenWorship).
- **Linux:** AppImage most common; also deb/rpm, Snap (FreeShow, Quelea, Cantara), Flatpak/Flathub (Cantara ~6.9k installs, OpenLP, Floodlight, Diatar), AUR. FreeShow ships preinstalled on Ubuntu Studio.
- **Mac:** DMG notarised (FreeShow, Church Presenter), ad-hoc/unsigned (Crater, Anthem, EpicWorship 2026, Cantara) which triggers "app is damaged" reports.
- **Auto-update:** electron-updater, Sparkle (Mac natives), Tauri updater, custom GitHub-release + SHA-256 checkers (Crater, ClearStage), vendor scripts (Proclaim stub downloads the MSI), manual download (EasiSlides, VideoPsalm, OpenSong). ProPresenter has Release/Beta channels.
- **Signing cost** is a real indie concern: EasiSlides skips it (£120/year); FreeShow uses Azure Trusted Signing under its nonprofit.

## 1.6 Hardware targets stated

- EasyWorship: GTX 1050 minimum, Intel UHD unsupported, no VMs.
- ProPresenter: Apple Silicon recommended, i7 + dedicated GPU for several outputs.
- SongShow Plus: DirectX 9, 32-bit.
- Crater: D3D11 on Intel HD 4000 class, 4 GB RAM.
- Church Presenter: 2 GB RAM, JVM heap up to 3 GB.
- Datasoul: `-Xmx512m`. Light apps (Kinak, Worship Studio) run on anything with a browser or Python.

## 1.7 AI and speech in the stack (2024–2026 trend)
- **Local STT:** FreeShow (sherpa-onnx + Nemotron), Church Presenter (Python Faster-Whisper server), Anthem (Parakeet, IndicConformer for Telugu), EmetPro (whisper.cpp), Voxxa, live-church-captions, Diatar (sherpa-onnx), Bible Song Pro (Whisper ONNX, MLX).
- **Cloud STT:** Deepgram (Bible Song Pro, AnchorCast, TajiCast, Cloud of Worship, PewBeam), Soniox (Arabic Church Assistant).
- **Used for:** auto-detecting spoken Bible references and live captions/translation.
- Many 2025–2026 indie apps are openly AI-assisted (CLAUDE.md/AGENTS.md checked in: Church Presenter, Crater, Cantara 3, Diatar, Gospel Presenter, acts2-phyto, CEF Lyrics, Arabic Church Assistant).

## Decision summary

| Decision | Main options | Leaning of the market |
|---|---|---|
| Runtime | Electron · Tauri · native per OS · .NET · JVM · Qt · Rust GPU · web | Indies: Electron; commercial: native + shared core; newest indies moving to Tauri/Rust/Qt for size |
| Renderer | HTML/CSS · own GPU engine · Skia/Qt Quick/wgpu | HTML for flexibility; GPU engines where 4K, many outputs and NDI matter |
| Video | Chromium · FFmpeg · VLC · mpv · OS media | Bundled FFmpeg or mpv replacing codec-pack dependence |
| Storage | SQLite · JSON files · per-song files · cloud | SQLite + FTS5 for libraries; JSON for settings |
| Updates | electron-updater · Sparkle · Tauri · custom | Signed auto-update with beta channel |
