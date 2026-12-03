# ProyecThor

ProyecThor is a desktop projection and playback application for churches, theatres and live events, written in C++ with a Slint UI and libmpv playback. It was started by `TheVixcho` and is now published under the Eitr Software GitHub organisation (`Eitr-Software/ProyecThor`). Releases cover Windows x64 and ARM64, macOS Apple Silicon (`.dmg`) and Linux x86_64 (AppImage). It is free, funded by donations (Ko-fi), and currently MIT-licensed, although third-party parts (Slint, libmpv, FFmpeg) carry their own terms. The newest stable release is **v1.2.0 (2026-11-25)** and the newest build is **v1.2.0-beta.10 (2026-12-02)**. The interface and release notes are mainly Spanish, with translations.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-04-18 | v0.1.0 | First early release (the git history visible today starts 2026-07-02) |
| 2026-06 | v0.2.9, v0.3.0 | LAN mode; the "Hub" |
| 2026-07 | v0.3.x–v0.5.0 | Stage display, OSC panel ("Yggdrasil"), RTMP streaming, LAN chat, overlays |
| 2026-08-08 | v0.6.0 | Selectable workspace layouts, quick notes, lyrics from a video URL via yt-dlp |
| 2026-08-28 | v0.7.0 | Linked and watched folders, relocatable data folder, embedded web AI assistants |
| 2026-09-26 | v1.0.0 | First stable: editing lyrics while live, new stage display, single Windows installer |
| 2026-10-10 | v1.0.4 | Split-screen "Tiles" with continuity modes |
| 2026-10-24 | v1.1.0 | Preloading splash screen, live shader filters over video, de-duplicating media import |
| 2026-10-25 | (commits) | Switched to closed source with a paid "ProyecThor for Professionals" tier and AI tools |
| 2026-11-04 | v1.1.3 | External folder branches, 8 scene pads, performance mode |
| 2026-11-22 | (commits) | Back to open source; new Slint + libmpv interface |
| 2026-11-25 | v1.2.0 | Slint/libmpv stable; Windows ARM64 and macOS builds |
| 2026-11-27 to 12-02 | v1.2.0-beta.2–10 | Legacy ImGui target removed, translations, overlay editor, custom scan folders, multi-screen control, sticky notes and Bible changes |

## Features (current version)

The list below comes from the current Slint UI source and build file.

**Content**
- Songs as text files with blank-line stanza breaks, built-in editor, playlists, favourites.
- Bibles from XML files, reference or word search, history of projected verses.
- Video, images, backgrounds, PNG/text overlays with a canvas editor, PDF documents, a music player with equaliser.
- Linked and scanned folders for lyrics, media and backgrounds.

**Output and screens**
- Audience projector window, stage display window with alerts, LAN output, and named extra "rooms".
- Per-screen layers (background, text, clock, alert) and per-screen style override.
- Saved text styles; auto-shrink or auto-split for text that does not fit; separate Bible reference box.
- Transitions (cut, fades, slides), live shaders and colour controls, upscaler choices (FSR 1, NIS, Lanczos), video FPS limit.
- Audience freeze, clear and blackout.

**Operator tools**
- 8 scene pads, service queue, active-layers panel, Tiles split screen, clock and countdowns, themes.
- Floating "dynamic island" for slide transport and music.

**Network and control**
- LAN browser output (MJPEG, polled JPEG or fixed-rate mode), OBS alpha transparency.
- Casting to smart TVs over DLNA/UPnP.
- Team chat on the LAN, phone remote with QR and PIN, OSC sending for lights and consoles.
- Windows installer, macOS and Linux packages, update check against GitHub Releases.

## Innovative ideas

**Eight scene pads saved from what is live.** A launchpad-style 2×4 grid stores the current text, reference, background, text size, alignment and colour with one "save here" action (`SaveToPad` / `TriggerPad` in `SlintApp.cpp`). Triggering a pad restores the whole look on the audience screen and pushes the text to the third (stage) screen. It gives instant recall of recurring moments without building a playlist.

**A screen matrix with per-screen layers and routing.** Public, LAN, Stage and any user-named extra room (the placeholder example is a children's room) each get a card showing their background, text, clock and alert layers, each removable on its own. A card offers "send selection", "clone public" and "clear". Each non-primary screen either follows the public style or keeps its own, which the source comments liken to ProPresenter Looks.

**Cast straight to a smart TV, no receiver hardware.** The app discovers UPnP MediaRenderer devices by SSDP, or probes a typed IP, then tells the TV to play the app's own MJPEG stream through DLNA AVTransport (`SmartTvCaster`). If the TV rejects MJPEG it retries with a single JPEG, and if that fails it tells the operator to open the URL in the TV's browser. For small side rooms this replaces cabling or a second PC.

**Selectable latency versus smoothness for LAN output.** The stream server offers low-latency polled JPEG, continuous MJPEG at about 30 fps, and an "ultra stable" mode with fixed 30/60 fps pacing that accepts extra delay (`NetworkStreamServer.h`). Layers (background, text, overlay) can be switched individually, with an alpha mode for OBS. The LAN output can also use its own lyric style.

**Chat and video as independent services.** The current UI runs team chat on its own port (8082) with no video, advertised as near-zero cost, separate from LAN video on 8080. An older design shared one port to avoid extra firewall prompts, and the header comments still describe that. The app also has a firewall helper to open its ports.

**Tiles with automatic continuity.** The audience output can split into two columns or rows, with an optional divider. The second pane fills itself with the next or previous slide, so a congregation can see what is coming without the operator managing a second layer (`SyncTilesState`).

**Audience freeze.** A snowflake button holds the projector window while the operator keeps working, then resynchronises it to the live state on release (`ToggleFreeze`, `ResyncProjectorFromLive`). This is separate from clear and blackout.

**One context-aware floating island.** A single bar changes between slide transport and a music player depending on the active tab and whether audio is playing, and can expand, collapse to a small tab or be hidden. It keeps the audio player from taking a permanent panel.

**Operator-oriented live video processing.** Shaders, colour grading, a background blur to make lyrics stand out, and FSR/NIS upscaling apply to the real output. v1.1.0 introduced this on the older libVLC engine, and the Slint UI keeps it through libmpv.

**Phone discovery and remote on the LAN.** The mobile server answers UDP discovery on 47990, pairs by PIN or QR on port 8090, and exposes next, previous, clear, audience toggle and live state, plus a `/sync` manifest of files (`SlintMobileServer.cpp`). The mobile app itself is in closed beta according to the website.

**Bringing outside content in without copying.** Watched and linked folders play files in place, ask before adding newly detected downloads, and appear as separate branches beside the app's own library (v1.1.0, v1.1.3). v0.6.0 also fetched a song's lyrics from a video URL through yt-dlp.

**Present in the repository but not in the current Slint build.** The older ImGui code includes a voice assistant that matches spoken words to song stanzas and Bible verses, with search scopes, a confidence threshold, confirm or auto-project, and desktop-audio input (`VoiceAssistant.h`). It also includes a frame-time governor that lowers background video resolution on weak hardware (`PerformanceGovernor.h`) and a memory trimmer for 2–4 GB machines. None of these is in the `ProyecThorSlint` source list in `CMakeLists.txt`, so treat them as past or dormant ideas.

## Tech stack

**Confirmed**
- C++17 core and C++20 Slint UI layer; Slint (release notes cite 1.19).
- libmpv for playback; FFmpeg and yt-dlp command-line tools; PDFium; TagLib; `nlohmann/json`; GLM; stb; qrcodegen; cpp-httplib (seen in source).
- CMake with Ninja or MSVC; GitHub Releases builds; NSIS Windows installer; AppImage and `.dmg`; Arch, Debian, RPM and Flatpak-style packaging files.
- Own HTTP, UDP discovery, OSC and SSDP/DLNA code.
- The generated Slint C++ is split into 12 compilation units to keep MSVC builds practical.
- An AI-use policy (`docs/AI_POLICY.md`) requires human-designed, hardware-tested pull requests.

**Inferred**
- Essentially a very small team: one named copyright holder and terse commit messages.
- The project is in a fast transition. `docs/ARCHITECTURE.md` still describes Dear ImGui and libVLC, and old links still point to `TheVixcho/ProyecThor`.
- Maturity risk: many releases in a few days and a large single-file UI (`main_window.slint` about 9,500 lines, `SlintApp.cpp` about 9,000).
- Features were not run or tested for this profile; they are read from source and release notes.

## Sources

- https://github.com/Eitr-Software/ProyecThor (README, LICENSE, LICENCIA.md, CMakeLists.txt, `src/`, `docs/`, git log)
- https://github.com/Eitr-Software/ProyecThor/releases
- https://eitr-software.github.io/ProyecThor/
