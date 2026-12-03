# VideoPsalm GPUI (Perez / perez-rs)

A clean-room Rust reimplementation of the Windows presenter VideoPsalm 1.29, by Jeremy Nwachukwu (`Jemo69`). The app calls itself **Perez** (binary `perez-rs`, renamed in v0.1.15 from `videopsalm-gpui`). It is a desktop app for Linux x64, Windows x64 and macOS (DMG, unsigned), free under the MIT licence, with control, projector and stage views. The latest stable release is **v0.1.28** (2026-11-12); `main` was last pushed 2026-11-28, and a prerelease `pr-18-preview` carries newer UI work. It is very young: the repo dates from 2026-10-27 (history goes back to 2026-10-08), with 2 stars and no forks.

Everything below comes from the repo, release notes and PR text. Nothing was built or run. The project is evidently developed largely by AI agents (agent briefs, "jury" review scores, "hillclimb" logs), so its self-reported quality claims are unverified.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-10-08 | pre-release | Twin ports (Rust/GPUI and Electron/TS): data model, style cascade, geometry, style explorer, drag-resize frames, projector window |
| 2026-10-12 | pre-release | OSIS/Zefania Bible XML import, 12-scope search, selection split from live projection |
| 2026-10-27 | v0.1.0 | First binaries: agenda, songbooks, Bibles, native `.json`/`.vpc`/`.vpagd` interop, stage view, `--smoke` |
| 2026-10-28 | v0.1.1 to v0.1.17 | Seventeen same-day-scale iterations: editor word ops, Go-live, backgrounds, borderless fullscreen, rename to Perez |
| 2026-10-30/31 | v0.1.18, v0.1.19 | VideoPsalm look, Windows auto-import of an existing install, truthful freeze, working transitions |
| 2026-11-02/03 | v0.1.20 to v0.1.27 | Projector sync fixes (clock, alert, styles), Linux monitor placement, "dogfood" fix rounds |
| 2026-11-08 | v0.1.27-alpha | Public alpha: native H.264 loop player, restored agenda, bundled KJV/ASV, macOS build |
| 2026-11-12 | v0.1.28 | "Signal Room" redesign, five skins, web overlay for stage-server pages |
| 2026-11-28 | main / preview | Control-window polish, loopback stage pages render without the Live toggle |

## Features (current version)

**Library and content**
- SQLite song library with instant find (title, lyrics, author, composer, CCLI, id), diacritics-insensitive
- One-document lyrics editor: blank line = slide break, live slide count, formatting toolbar, song file attachments
- ChordPro chords, transpose, A-B-C or Do-Re-Mi notation
- Bibles: reference entry or keyword search, favourites, bilingual stacking, range extend/shrink keys; KJV and ASV bundled, OSIS/Zefania/local XML import
- VideoPsalm interop: `.json`/`.vpc` songbooks, `.vpagd` plans, document-folder scan

**Agenda and operation**
- Mixed-item agenda (songs, Bible, image, video, audio, PDF, PowerPoint, web, clock, alert), portable JSON, recents
- Selection separate from live, Shift+arrow peek, slide and verse-letter shortcuts, per-verse include checkboxes
- Go live, freeze, blackout, hide text, shield, alerts, clock/countdown/stopwatch
- Print booklet as HTML, with or without chords

**Output and styling**
- Projector window (borderless fullscreen, chosen monitor), stage view (current, next, whole song, clock)
- Style cascade with an explorer showing each attribute's source level
- Drag-resizable body/header/footer frames, aspect presets, header/footer templates
- Image and looping H.264 video backgrounds with brightness; none/fade/slide/zoom entrance transitions
- Opt-in web view for website slides
- English and French UI, five themes (light, dark, gray, blue, onyx)

**Limits**
- `.pptx` gives placeholder pages only
- Non-H.264 video is a captioned tile unless ffmpeg is present; in-app resume restarts from zero
- No WiFi remote, online song store, webcam background or full-text index
- NDI is not real NDI yet (see below)
- The README lags the code in places (for example, it says there is no monitor switcher and no video decoding)

## Innovative ideas

**1. Write-back into a competitor's native files.** Perez reads VideoPsalm's non-standard JSON (unquoted keys, raw newlines, 0/1 booleans) into an order-preserving tree and saves lyric edits back in place, keeping unknown fields, BOM and a `.bak`. A church can try it on its live library and go back. Evidence: `vp-core/src/native_songbook.rs`, `native_folder.rs`.

**2. Container-level compatibility, including encryption.** `.vpc` songbooks (WinZip AES-256 with VideoPsalm's fixed container password) and `.vpagd` plans are implemented in Rust and cross-checked against a fixture written by the TypeScript port. On Windows it also auto-finds the vendor's shared folder at boot. Evidence: `native_archive.rs`, PR #5. The hard-coded vendor password sits awkwardly with the "clean-room, behaviour only" claim.

**3. Style explorer with provenance.** There are five separate inheritance chains from Base (songs, Bibles, images, videos, PowerPoint), with no cross-kind inheritance, and each attribute resolves on its own. A tree shows the effective value, which level set it, and offers reset per level or per attribute. The idea is VideoPsalm's, rebuilt here; the cascade is currently session-only and not saved. Evidence: `cascade.rs`, `app/src/style_explorer.rs`.

**4. Resolution-independent frames edited on the preview.** Body, header and footer rectangles live in a 0..10000 space and are resized with eight handles directly on the preview slide. Preview and projector divide by the same number, so a layout made on 4:3 keeps its proportions on 16:9. Evidence: `geometry.rs`, `preview_resize.rs`.

**5. The lyrics document is the slide structure.** A whole song is one text document: Enter breaks a line, a blank line starts a new slide, and the slide count updates as you type. The splitter also enforces max lines and characters with no orphan slide or orphan word. Bible verses are deliberately never split unless asked. Evidence: README, `verse_splitter.rs`.

**6. "Truthful" holds.** Freeze refuses to engage when nothing is projected (it would otherwise store a frozen black frame), holds the projected snapshot rather than the editor selection, and one Go-live press clears freeze, hidden text and blank together. Live, projected and frozen positions are re-resolved by item id when the agenda is reordered. Evidence: `toggle_freeze`/`go_live` in `app/src/main.rs`, PR #8.

**7. Offline posture with a consent gate for web slides.** Web items are offline link tiles by default. Remote hosts need a per-session Allow plus a TCP reachability check; loopback pages are exempt because nothing leaves the machine. The page then opens in an installed Chromium as a chromeless, throwaway-profile window over the projector and is killed when the slide leaves. Evidence: `app/src/live_web.rs`.

**8. Overlaying another app's browser-source page.** A local stage server's transparent page (the kind meant for OBS) can be shown over Perez's own image or video background, using compositor transparency. Without a compositor, a generated wrapper page paints the presentation's colour or image behind it. Evidence: v0.1.28 notes, PR #17, `tools/stage-fixture-server.py`.

**9. Self-contained motion backgrounds.** H.264-in-MP4 loops are demuxed with the pure-Rust `mp4` crate and decoded with OpenH264 built from source, with wall-clock frame picking so slow frames drop. ffmpeg is tried first when installed; anything unplayable gets an honest captioned tile. Evidence: `loop_video.rs`, v0.1.27-alpha notes.

**10. Headless smoke test shipped in the binary.** `--smoke <VideoPsalm-folder>` runs folder scan, plan round-trip and songbook write-back without a window and prints JSON. A user or CI can check a real library before trusting the app with it. Evidence: `app/src/smoke.rs`.

**Not as advertised: NDI.** `vp-ndi` detects an installed NDI runtime, but the SDK send function is an empty stub. Frames only go to a custom TCP server on `127.0.0.1:5959` (raw BGRA, own `VPNDI1` header), and lyrics in them are drawn as bars, not glyphs. It is not usable as an NDI source as it stands. Evidence: `vp-ndi/src/lib.rs`, `app/src/ndi_out.rs`.

## Tech stack

**Confirmed**
- Rust workspace: `vp-core` (pure logic), `vp-ndi`, `app` (edition 2024)
- UI: `gpui` 0.2.2 from crates.io; Linux uses X11 (XWayland), with `xrandr` for monitor geometry
- Data: `rusqlite` (bundled SQLite), serde JSON, `quick-xml`, AES/HMAC/PBKDF2/flate2 for VideoPsalm containers
- Media: `mp4` + `openh264`, optional `ffmpeg` subprocess for posters and motion, OS handler for other playback
- Other: `rfd` file dialogs (XDG portal on Linux), `ureq` for a manual update check (F9), Inno Setup script for Windows, `winres`
- CI: GitHub Actions builds and attaches Linux, Windows and macOS binaries on tags
- A vendored, patched `xattr` 0.2.3 is needed for GPUI to build on Linux
- `app/src/main.rs` is about 15,000 lines; versions disagree (`Cargo.toml` seen at 0.1.27 beside the v0.1.28 release)

**Inferred**
- Development is multi-agent and AI-driven, with automated review scoring and headless Xvfb screenshots
- The Electron/TypeScript twin lives in a private or local monorepo; this repo is a subtree split of the Rust half (PR #6 says so)
- Windows and macOS behaviour is thinly hand-tested (several paths are proven by unit tests only)

## Sources

- https://github.com/Jemo69/videopsalm-gpui
- https://github.com/Jemo69/videopsalm-gpui/releases
- https://github.com/Jemo69/videopsalm-gpui/releases/tag/v0.1.28
- https://github.com/Jemo69/videopsalm-gpui/releases/tag/v0.1.27-alpha
- https://github.com/Jemo69/videopsalm-gpui/pulls?q=is%3Apr (PRs #5, #6, #8, #9, #17, #19)
- Source files at `main` under `gpui-app/` (`vp-core/src`, `app/src`, `vp-ndi/src`), plus `README.md`, `AGENTS.md`, `LICENSE`, `.github/workflows/build.yml`
