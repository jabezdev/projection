# Group 17: Media (`group-17-media`)

Status: done

## Goal

Complete PALTO's media toolkit for volunteer operators on a modest church PC (Ryzen 3 2200G, 8 GB, GTX 1050 Ti, Windows 10/11): reliable offline media management, watched folders with missing-media relinking, heavy-video warnings and lighter copies, full video playback controls and in/out trimming, readable backgrounds (dim, blur, blurred side-fill, alpha video, 7 GPU shaders with palettes), folder-to-slideshow import with auto-advance and looping, built-in editing (trim, rotate, crop, extract audio), and free stock media search that downloads locally before the service.

## Features covered

- [Media library](research/features/media-library.md) — **built**: technical details (resolution, frame rate, codecs, alpha, length, file size) in the inspector, sorting by Name, Type or Most used, protected deletion, collections and smart views.
- [Watched folders](research/features/watch-folders.md) — **built**: register local folders from Library → Add → Watched folders…, auto-import new settled files on opening the library or on demand, `watched-files.json` ledger prevents re-importing deleted files, depth-2 scan capped at 500 files, unreachable folders reported cleanly.
- [Missing media relink](research/features/missing-media.md) — **built**: missing files are automatically searched in watched folders during scans and manually via "Find them in a folder…", updating the library DB, presentation slides and logo path.
- [Transcoding on import / lighter copies](research/features/media-transcode.md) — **built**: FFmpeg probe flags heavy videos (>1080p, >30 fps, >16 Mbps, ProRes) and offers one-click "Make a lighter copy" (1080p30 H.264 MP4 or VP9 WebM preserving alpha), running in a single background FFmpeg subprocess with progress and cancel while leaving the original untouched.
- [Video playback controls](research/features/video-controls.md) — **built**: per-item and default in/out trim points, playback speed (0.5× to 2×), looping, volume, confidence routing, live transport −10s / +10s jumps, live loop toggle and speed selector in Now Playing, plus interactive video/audio trim preview ("Start here" / "End here") in both the Library inspector and the service item editor.
- [Background adjustments](research/features/background-adjust.md) — **built**: dim behind words (0–80%), Gaussian blur on picture backgrounds behind words (0–100%), and blurred side-fill ("Fit with blurred sides" / "Blur fill") for non-16:9 pictures in both Settings → Backgrounds and per-item picture controls, while standalone images/videos/presentations are never dimmed or blurred.
- [Transparent video](research/features/alpha-video.md) — **built**: preserves WebM VP8/VP9 (`alpha_mode=1` via `libvpx`/`libvpx-vp9`) and ProRes 4444 alpha planes as RGBA frames blended cleanly in `render_engine`, and preserves alpha when creating lighter copies via VP9 `yuva420p`.
- [Image slideshows](research/features/image-slideshows.md) — **built**: import a whole folder of pictures into an image presentation in natural name or date order (up to 300 images), plus optional per-presentation auto-advance timer (`5 s` to `60 s`), slide countdown indicator and loop toggle in `SlidesCard` and `core_engine`.
- [Video backgrounds](research/features/video-backgrounds.md) — **built**: looping muted video backgrounds skip audio decode, stay running across slides, accept background dimming, and are selectable across songs and service items.
- [Generated motion backgrounds](research/features/generated-backgrounds.md) — **built**: expanded from 3 to 7 GPU WGSL shaders (Gradient, Aurora, Bokeh lights, Waves, Light rays, Fog, Embers) with 6 one-click colour palettes, speed and animate toggle in Settings → Backgrounds.
- [Stock media](research/features/stock-media.md) — **built**: Library → Add → Stock media… searches Openverse (free Creative Commons photos, zero API key required), Pexels (photos and HD ≤1080p videos with free API key) and Pixabay (photos and HD ≤1080p videos with free API key), downloading selected files offline into the local media folder tagged `Stock`.
- [Built-in media editing](research/features/media-editor.md) — **built**: lossless FFmpeg video/audio trim copy from "Start here" / "End here", image 90° rotate left/right, interactive image crop (`16:9`, `4:3`, `1:1`, `Free`) and video audio extraction (`.m4a` copy), always saving a new copy and leaving originals untouched.

## What was built

### Watched folders and missing-media relink
- `desktop/crates/app/src/library/watch.rs`, `watch/tests.rs` — settled-file scanner (10 s quiet window, depth 2, 500-file cap) and `watched-files.json` ledger.
- `desktop/crates/app/src/commands/watch_folders.rs`, `missing_media.rs` — Tauri commands for managing watched folders, importing new files, and auto-relinking missing media across watched folders.
- `desktop/crates/app/frontend/src/screens/library/WatchFolders.tsx`, `watchScan.ts` — modal dialog and library-open auto-scan.

### Media probing, transcoding, trimming, editing and library details
- `desktop/crates/media_engine/src/probe.rs` — FFmpeg header probe (dimensions, fps, codecs, alpha, bitrate, duration) without decoding frames.
- `desktop/crates/app/src/media_tools/` (`plan.rs`, `runner.rs`, `jobs.rs`, `names.rs`, `rotate.rs`, `convert_tests.rs`) — heavy-video detection (>1080p, >30 fps, >16 Mbps, ProRes), FFmpeg argument builders for lighter copies, lossless trim copies and audio extraction, progress-reporting cancellable runner, and EXIF-aware image rotation and cropping.
- `desktop/crates/app/src/commands/media_jobs.rs` — `media_info` (videos, audio and images with file size), `start_media_job`, `extract_audio`, `media_job_status`, `cancel_media_job`, `rotate_image`, `crop_image`.
- `desktop/crates/app/frontend/src/screens/library/` (`LibraryScreen.tsx`, `mediaJob.ts`, `inspector/MediaFacts.tsx`, `inspector/MediaPages.tsx`, `inspector/TrimPreview.tsx`, `inspector/ImageCrop.tsx`) — technical facts, heavy warning, lighter copy, extract audio, trim preview, image rotate/crop, and library sorting.
- `desktop/tools/build-windows.sh` — bundles `ffmpeg.exe` beside the Windows app binary.

### Alpha video, background adjustments and generated backgrounds
- `desktop/crates/media_engine/src/decoder/alpha.rs`, `worker.rs`, `packing.rs`, `tests/playback/alpha.rs` — VP8/VP9 alpha-mode decoder selection and RGBA alpha preservation for WebM and ProRes.
- `desktop/crates/render_engine/src/media.rs`, `main_scene/media_stage.rs`, `main_scene/renderer.rs`, `engine/scenes.rs`, `scene/mod.rs` — cached downscaled Gaussian blur for picture backgrounds, dimmed scrim behind words, and `Fit::BlurFill` blurred side-fill backdrop layer.
- `desktop/crates/render_engine/src/shader_bg.wgsl`, `shader_bg.rs` — added Waves, Light rays, Fog and Embers WGSL shaders (7 total presets).
- `desktop/crates/app/src/output/scene/` (`mod.rs`, `projection.rs`, `dim_tests.rs`) and `desktop/crates/protocol/src/output_config/mod.rs` — `backgroundDim`, `backgroundBlur`, `BackgroundFit::BlurFill`, `MediaFit::BlurFill`.
- `desktop/crates/app/frontend/src/screens/settings/output/BackgroundsTab.tsx`, `columns/lyrics/stream/ImageCard.tsx`, `song/SlidePreview.tsx` — UI controls for dim, blur, blurred side-fill and 6 animated background colour palettes.

### Video playback controls and image slideshows
- `desktop/crates/protocol/src/playback.rs`, `desktop/crates/core_engine/src/engine/commands.rs`, `tests/media.rs` — live `SetLooping` and `SetRate` engine actions.
- `desktop/crates/app/frontend/src/columns/lyrics/MediaTransport.tsx`, `now-playing.css`, `screens/item-editor/kinds/MediaItemEditor.tsx` — live −10s / +10s jumps, live loop toggle, live speed picker, and visual trim preview in service media items.
- `desktop/crates/app/src/library/slideshow.rs`, `commands/slideshow.rs`, `frontend/src/screens/presentation/PresentationEditor.tsx` — folder-to-presentation import in natural name or date order (300-image cap).
- `desktop/crates/protocol/src/model/service.rs`, `protocol/src/library.rs`, `core_engine/src/engine/selection.rs`, `core_engine/src/engine/mod.rs`, `core_engine/src/engine/tests/timing.rs`, `persistence/src/repo/resolve.rs`, `web/backend/convex/schema.ts`, `web/backend/convex/lib/records.ts`, `frontend/src/columns/lyrics/stream/SlidesCard.tsx` — optional slideshow `advance_ms` and `looping` fields synced safely with Convex and driven by `core_engine::tick`.

### Stock media search and offline import
- `desktop/crates/app/src/stock/` (`mod.rs`, `providers.rs`, `parse.rs`, `tests.rs`) and `desktop/crates/app/src/commands/stock.rs` — HTTPS-only Openverse, Pexels and Pixabay search, ≤1080p MP4 stream selection for videos, 200 MB streaming download cap, sanitized filenames, local library import tagged `Stock`, and API key storage in `app-config.json`.
- `desktop/crates/app/frontend/src/screens/library/StockMediaDialog.tsx` — modal stock browser with quick church topics, provider/kind toggles, optional API keys bar and one-click offline import.

## Decisions and assumptions

- **Copy-in managed storage for watched folders (with ledger) rather than live-linked external paths:**
  - *Why:* Unplugging a USB stick or dropping a network share mid-service must never kill an on-air slide, and a church PC should not run a background filesystem watcher during projection. Copying settled files (10 s quiet window) on Library open / manual check and recording them in `watched-files.json` prevents re-importing deleted files and keeps zero idle CPU cost.
  - *Alternative not taken:* Zero-copy external folder linking with continuous OS file watchers.
- **On-demand "Make a lighter copy" instead of mandatory transcode on import:**
  - *Why:* Most church media (1080p H.264, PNG/JPG) plays immediately without waiting minutes for FFmpeg; warning clearly when a file is heavy (>1080p, >30 fps, >16 Mbps, ProRes) and saving a separate copy preserves originals and avoids blocking Sunday-morning imports.
  - *Alternative not taken:* Mandatory background transcoding of every imported video.
- **Cached CPU-downscaled Gaussian blur for picture backgrounds and blurred side-fill instead of per-frame GPU blur passes:**
  - *Why:* Downscaling to 480 px wide and blurring once on image load keeps zero per-frame GPU shader cost on a GTX 1050 Ti / integrated Vega 8, and avoids adding a multi-pass render-target pipeline. Videos and animated backgrounds still get the zero-cost dim scrim.
  - *Alternative not taken:* Live multi-pass Kawase/Gaussian blur render pass on video frames.
- **Openverse (no API key) plus Pexels and Pixabay (user's free API key), always downloaded locally:**
  - *Why:* Every volunteer can try free Creative Commons photo search immediately without signing up, while churches wanting HD worship video loops can paste a free Pexels or Pixabay key. Streaming downloads into local `media/` with ≤1080p video preference ensures no network dependency during a live service and avoids 4K stutter.
  - *Alternative not taken:* Shipping a hard-coded shared API key (rate-limit and security risk) or streaming stock videos directly over the network.
- **Optional fields only on `ItemContent::Presentation` (`advance_ms`, `looping`) and additive `MediaFit::BlurFill`:**
  - *Why:* Preserves backwards compatibility with released Convex schemas and existing service files while syncing slideshow auto-advance and blur-fill cleanly.
  - *Alternative not taken:* Storing slideshow timing only in local device state.
- **Non-destructive editing (trim, rotate, crop, lighter copy, extract audio):**
  - *Why:* Volunteers make mistakes on Sunday morning; always writing a suffixed copy guarantees an original in another service is never broken.
  - *Alternative not taken:* In-place overwriting of library media files.

## Not done and follow-ups

- **Live GPU blur on video backgrounds:** Currently picture backgrounds and blurred side-fill are blurred; video backgrounds use dim scrim only to stay light on weak GPUs. Can be added later as an optional low-res render target if needed.
- **Per-video playback markers and seamless crossfade loop maker:** In/out trim, speed, loop and lossless trim copies cover standard church workflows; arbitrary timeline markers and crossfade-loop re-encoding can be added later if requested.
- **Video brightness/contrast/hue colour grading:** Dim and blur cover readability; full colour grading was left out to keep the render pipeline simple and light.
- **Clipboard image paste into the library:** Deferred; drag/drop and file/folder/watched-folder import cover current flows.

## How to test by hand on the church PC

1. **Watched folders and missing relink:** Open Library → Add → Watched folders…, add a test folder, drop a PNG and MP4 into it, wait 10 seconds, click Check now, and verify both appear in the library. Delete one from the library and click Check now again to verify it does not return. Move a library file out into the watched folder, open Missing files, and verify Check now relinks it.
2. **Transcoding, trimming and editing:** Import a 4K 60 fps or ProRes clip; open Library → Info and confirm the heavy-video warning and file size appear. Click "Make a lighter copy" and verify progress updates, cancel works, and a 1080p30 copy is added without changing the original. Click "Extract audio copy" and play the resulting `.m4a` in the music layer. Open Playback, use "Start here" / "End here" and save a trimmed copy. On an image, test Turn left, Turn right, and Crop (16:9 and Free).
3. **Live video controls:** Add a video to a service, edit it to verify the TrimPreview player sets Start/End, cue it live, and test −10s, +10s, Loop toggle, and Speed (0.5×–2×) in Now Playing while watching both projection and confidence screens.
4. **Alpha video:** Import a WebM VP9 video with alpha (`alpha_mode=1`) or ProRes 4444 clip and confirm Info reports "transparent" and transparency renders cleanly on the native output.
5. **Background adjustments and shaders:** In Settings → Backgrounds, test Dim behind words (0–80%), Blur picture backgrounds (0–100%), Fit with blurred sides on a tall/square flyer image (verify standalone images are never dimmed or blurred), and try the 6 colour palettes across all 7 animated shaders (Gradient, Aurora, Bokeh lights, Waves, Light rays, Fog, Embers).
6. **Image slideshows:** Open an Image presentation → Import folder… (test Name vs Date ordering), then in the service stream set Auto-advance to Every 5 s and toggle Loop on; cue slide 1 and confirm slides advance on the countdown and wrap back to slide 1.
7. **Stock media:** Open Library → Add → Stock media…, click "Sky" on Openverse (no key needed), import a photo, confirm it lands in the local library tagged `Stock`, disconnect Wi-Fi, and cue it on air to confirm offline playback. Optionally add a free Pexels or Pixabay key and import an HD video.

## Merge notes

- **Base:** `main` (`874aa06`), resumed from `origin/group-17-media` (`6998d01`). Checked `origin/group-17-media-wip-a` (`bbff5ba`); all of its watched-folder and dim work was already superseded on `origin/group-17-media`.
- **Files likely to conflict with other groups:**
  - `ROADMAP.md` and `ARCHITECTURE.md` (other groups tick their own lines and add decision numbers; renumber decision #17 if earlier groups merged first).
  - `desktop/crates/app/src/commands/mod.rs` and `desktop/crates/app/src/settings.rs` (command handler list and `AppConfig` fields).
  - `desktop/crates/protocol/src/library.rs`, `protocol/src/model/service.rs`, `protocol/src/output_config/mod.rs`, `protocol/src/playback.rs`, `protocol/tests/typescript.rs`, `desktop/crates/app/frontend/src/api/protocol.fixtures.ts` (additive optional fields/variants; regenerate `protocol.fixtures.ts` with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript` after merge).
  - `desktop/crates/core_engine/src/engine/mod.rs`, `selection.rs`, `commands.rs` (Group 15 auto-advance and Group 6 actions touch nearby code).
  - `web/backend/convex/schema.ts` and `web/backend/convex/lib/records.ts` (optional fields on `presentation` and `blur_fill` on `videoOptions.fit`).
  - `desktop/crates/app/frontend/src/screens/library/LibraryScreen.tsx` and `library.css`.
