# Floodlight Presenter

Floodlight Presenter is a free, libre, open-source presentation and lyrics program for churches, written in Vala with GTK and built with Meson. It is developed by James Westman (GitLab group `floodlight`, repo created 2018-07-16; AppStream developer id `net.jwestman`). It runs on Linux (Flatpak and an AUR package `floodlight-presenter`, first submitted July 2020, currently unmaintained), Windows (NSIS installer) and macOS (zip bundle). The licence is GPL-3.0-or-later and it is free of charge. The latest tagged release is **0.10.2 (2022-03-10)**. `_candidates.md` lists AUR v0.10.1, which is the older version; the repo has since moved on to 0.10.2. The last commit is 2025-12-12 ("Fix missing icons by bundling with application"), preceded by a Flatpak runtime bump in Aug 2025, so it is in maintenance mode. GitLab shows 4 stars. The site tagline is "Free church presentation software that puts worship first". The pitch is volunteer-friendly and mistake-minimising operation.

## Development history

| When | Version | What landed |
|---|---|---|
| 2019-01 to 2019-05 | test-1..4, alpha-1..4 | Early test tags; first alphas (alpha-1 on 2019-05-15) |
| 2019-07-01 | 0.9.0 (alpha-9) | Song import by copy/paste; slide text wraps instead of shrinking |
| 2019-12-02 | 0.10.0 (beta-10) | In-app update prompt, slideshow-or-individual image import, drag-and-drop playlist manager, delete from Library, pause/seek video, per-image durations (announcement loops); **arrangements removed** |
| 2020-01-23 | 0.10.1 | Lyrics import auto-detects titles and some metadata |
| 2022-03-10 | 0.10.2 | Displays start disabled; user enables the "Output" toggle when ready to present |
| 2024-11 | (master) | macOS build moved to libsoup 3 |
| 2025-08 / 2025-12 | (master) | Flatpak runtime update; icons bundled with the app |

## Features (current version)

- **Playlists and library**
  - A Library pane holds songs and slideshows, and playlists are built from it.
  - Playlists are managed in a Playlist Manager with drag-and-drop ordering.
  - Songs and slideshows are the same data type; the only difference is the icon.
  - Items can be deleted from the Library.
- **Songs**
  - Songs are created from scratch or by pasting lyrics. Import detects the title and some metadata.
  - Sections are colour-coded (verse, chorus, bridge).
  - A song is edited in its own tab, and slide text wraps rather than shrinking.
- **Media**
  - Images, slideshows, audio and video play through GStreamer/FFmpeg ("the vast majority of formats").
  - Video can be paused and seeked, and has thumbnails.
  - Segments can loop, and slides can "Continue automatically" (for example when a video ends).
  - Images have a duration, which gives announcement loops.
- **Displays**
  - Any number of monitors can be used. The default is Presenter Console on screen 1, Primary on screen 2 and Stage View on screen 3.
  - Each display is assigned a role in Preferences, then Displays.
  - Output is gated behind an explicit "Output" toggle.
- **Stage View**
  - A built-in screen for musicians and speakers.
  - It shows the most relevant information with no configuration. Per-segment notes appear there too.
- **Other**
  - Per-segment notes in the Presenter Console.
  - Backgrounds for songs.
  - In-app online help linked to the user manual.
  - Update notifications.
  - Translations (a `po/` directory).

## Innovative ideas

1. **A first-class "Stage View" output that needs no configuration.** The stage view is a built-in display kind. Layouts declare a `stageview` page with a `stage-view-mode`, and there is a dedicated `stage-view-feed.vala` and a `stage-media.json` layout. The site claims it "always shows the most relevant information, no configuration needed". Notes written in the console are routed to it automatically. The idea is that musicians get a useful confidence monitor by default, with no stage-layout designer to learn.

2. **Safety-first output: displays start disabled.** Since 0.10.2, output windows stay dark until the operator flips the "Output" toggle. This follows the stated principle of "minimise mistakes and distractions" and "avoid doing unexpected things". Nothing leaks onto the projector while the volunteer is still setting up. It is a small but deliberate operator-safety pattern.

3. **Declarative JSON layouts with typed fields and named pages.** `data/layouts/lyrics.json`, `media.json` and `stage-media.json` describe each content type. Each has `fields` (for example `content` of type `multiline`) and `pages` (`primary`, `stageview`), and each page has `widgets` positioned by fractional x/y/width/height bound to a field. The Halogen layout classes (`layout.vala`, `layout-page.vala`, `layout-widget.vala`, `layout-renderer.vala`) render these. This gives a data-driven way to separate content, per-output pages and widgets. The evidence is the shipped JSON and the source file split. Whether users can author layouts is unverified.

4. **Output rendering split into a "feed" model with double buffering.** The rendering module, Halogen, has `feed.vala`, `feed-manager.vala`, `display-manager.vala`, `display-window.vala` and `double-buffer.vala`. The double buffer is documented as a Cairo `ImageSurface` pair swapped on a thread with a `swapped()` signal. `stage-view-feed.vala` is a separate feed, which suggests each output consumes its own feed of rendered state. A `resource-player-pool.vala` pools media players. This is a clean separation of what to show (state), how to render it (layout renderer) and where to show it (display windows).

5. **Layered, named architecture with a thematic module naming scheme.** The modules are Photon (core and config), Cellar (storage: library, playlists, thumbnails, import), Glitter (the Presenter Console UI) and Halogen (output rendering). Each has its own README, and Cellar's README quotes Luke 11:33. The layering is explicit ("Photon is at the bottom of the stack"). Cellar has its own tests for lyrics import and for the store (`test-cellar-lyrics-import.vala`, `test-cellar.vala`). The data model is small: Library, Playlist, Segment, Slide, Resource and Slideshow. In Cellar, a song is simply a slideshow of text slides.

6. **Removing arrangements to keep the model simple.** 0.10.0 explicitly deleted "Arrangements" (a per-song reorderable section order), although `arrangement.vala` is still in the tree. Per-song ordering is instead done by working directly with slides in a segment. This is a conscious complexity trade-off that favours a smaller mental model for volunteers over a feature many peers treat as essential.

7. **Docs and release process designed for machine and human reuse.** `NEWS` is formatted so it can be parsed by the app (`src/photon/updates.vala`), which powers the in-app update prompt. CI then publishes downloads and the user manual. `MAINTENANCE.md` has a release checklist that includes checking screenshots in the docs and updating the Flathub manifest. The in-app "Online Help" opens the user manual. This is an unusually tidy loop for an indie app.

8. **One codebase, three desktops.** `meson.build` has `packaged` install scripts for macOS (`finish-macos-bundle.sh`), Windows (`finish-windows-bundle.sh`, including a cross-build with mingw) and Flatpak (`io.gitlab.floodlight.Presenter.json`). The code has platform shims (`ccode.c`, `objccode.m`). Most Vala/GTK apps are Linux-only, and shipping a polished multi-OS church tool this way is notable.

## Tech stack

**Confirmed**
- Language: Vala plus C and Objective-C shims (`meson.build` lists `vala` and `c`; `src/photon/objccode.m`).
- UI: GTK, with UI definitions in `data/ui` and a gresource bundle.
- Build: Meson (>= 0.50), with `meson_options.txt` including a `packaged` option.
- Rendering: Cairo `ImageSurface` double buffering in Halogen.
- Media: GStreamer and FFmpeg (per the website).
- Packaging: Flatpak (`io.gitlab.floodlight.Presenter.json`, Flathub), a Windows NSIS installer, a macOS zip, and AUR `floodlight-presenter`.
- Networking: libsoup 3 on macOS (commit 2024-11-03), used for the update check.
- Config: a config file read by Photon.
- Layouts: JSON.
- Tests: Vala tests (`test/`, covering Cellar and Photon).
- CI: GitLab CI (`.gitlab-ci.yml`).
- Licence: GPL-3.0-or-later (AppStream metadata, `COPYING`).

**Inferred**
- Likely GTK3 rather than GTK4, given the project's 2018 origin and the libsoup 3 mention. This was not checked in the source.
- Storage is probably file-based JSON or similar (`library-shelf.vala`, `user-shelf.vala`, `playlist-index.vala`). The exact format was not inspected.
- There is no network remote control or web output, no CCLI or licensing integration, and no Bible or scripture module. None of these appear in the file tree, docs or feature list.
- No song-database integration. Songs are text pasted or imported from files.
- The project is effectively single-maintainer.

## Sources

- https://gitlab.com/floodlight/presenter (repo, tree, NEWS, MAINTENANCE.md, `meson.build`, `data/layouts/*.json`, `src/*/README.md`)
- https://gitlab.com/floodlight/presenter/-/raw/master/NEWS
- https://gitlab.com/floodlight/presenter/-/raw/master/data/io.gitlab.floodlight.Presenter.appdata.xml.in
- GitLab API: `https://gitlab.com/api/v4/projects/floodlight%2Fpresenter` (metadata) and `/repository/tags` and `/repository/commits` (dates)
- https://floodlight.gitlab.io (website)
- https://floodlight.gitlab.io/presenter/usermanual (user manual: display settings, adding notes, announcement loops, editing songs)
- https://aur.archlinux.org/packages/floodlight-presenter (AUR package; RPC `v5/search`)
- `/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md` (starting row)
