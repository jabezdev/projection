# Group 18: Audio (`group-18-audio`)

## Goal

Extend PALTO's existing music layer and mixer with three capabilities tailored for volunteer church operators on modest hardware (Ryzen 3 2200G, 8 GB RAM, GTX 1050 Ti, Windows 10/11):

1. Walk-in audio playlists with loop, shuffle, Up Next queue, and sample-accurate crossfade.
2. Separate audio output devices and per-channel routing for the video/program bus and the music/walk-in bus, with live level meters, fallback on device unplug, and test chimes.
3. Crash-safe sermon and service audio recording (input device or program audio) with live metering, pause/resume, and automatic plus manual timestamp markers.

## Features covered

- [research/features/audio-playlists.md](research/features/audio-playlists.md): **built** (named walk-in playlists, loop, non-repeating shuffle across cycles, crossfade 0s to 10s, Up Next queue with click-to-crossfade, previous/next track, live shuffle/loop/crossfade toggles, failure-skipping, volume preservation across tracks, modal playlist editor with library search and direct audio import).
- [research/features/audio-routing.md](research/features/audio-routing.md): **built** (separate output device selection for video and music buses, shared stream when both use the same device, per-bus channel routing for stereo pairs 1-2/3-4/..., mono sum, or single mono channels, automatic fallback to system default with visible status notice when a configured device disconnects, per-bus test chimes, live peak meters on the Video/Music/Master faders).
- [research/features/audio-recording.md](research/features/audio-recording.md): **built** (crash-safe 16-bit PCM WAV recording with 2-second header checkpoints, input device or PALTO program mix source, live level meter even while paused, pause/resume, automatic service-item markers and manual marker notes saved to `.markers.txt` and `.markers.json` sidecars, configurable folder, recent recordings list with duration/size/markers and delete, clean finalization on app exit).

## What was built

### Protocol (`desktop/crates/protocol/`)
- `src/audio.rs`: types for `AudioBus`, `ChannelRoute`, `BusRoute`, `AudioRouting`, `AudioDeviceInfo`, `BusStatus`, `AudioRoutingStatus`, `AudioLevels`, `AudioPlaylist`, `AudioPlaylistTrack`, `PlaylistPlaybackState`, `RecordingSource`, `RecordingMarker`, `RecordingConfig`, `RecordingStatus`, and `RecordingEntry`.
- `src/playback.rs`, `src/commands.rs`, `src/program.rs`, `src/events.rs`: optional `music_playlist` on `EngineSnapshot` and `EngineEvent::MusicChanged`, `MediaDirective::OpenFade` / `CloseFade`, and playlist engine commands (`PlayMusicPlaylist`, `NextMusicTrack`, `PrevMusicTrack`, `JumpMusicTrack`, `UpdateMusicPlaylist`).
- `tests/typescript.rs` and `desktop/crates/app/frontend/src/api/protocol.fixtures.ts`: wire-format fixtures covering all new audio types.

### Media Engine (`desktop/crates/media_engine/`)
- `src/audio/route.rs`: lock-free packed `AudioChannelRoute`, multichannel `route_frame` mapper with graceful fallback when hardware has fewer channels, and synthesized two-tone `test_chime_samples`.
- `src/audio/router.rs`: `AudioRouter` coordinating separate or shared `AudioOutput` streams for Video and Music buses, live device migration, master gain, program tap, status reporting, and test chimes.
- `src/audio/session.rs` & `src/audio/mix.rs`: per-input bus/route atomics, timed fade-in (`set_fade_in`) and fade-out (`leave_with_fade`) for sample-accurate overlapping crossfades, auto-leave for one-shot chimes, 8-input mixer capacity, live per-bus/master peak metering, and stereo program-tap hook.
- `src/audio/output.rs` & `src/audio/convert.rs`: named output device opening with fallback status, canonical 48 kHz stereo internal bus format with on-the-fly rate conversion only when hardware rate differs, and `list_output_devices` / `list_input_devices`.
- `src/audio/wav.rs` & `src/audio/recorder.rs`: `CrashSafeWavWriter` (periodic RIFF/data header checkpoints and fast header duration reader) and `AudioRecorder` (cpal input stream or program ring tap, bounded 2-second ring buffer, dedicated writer thread, pause/resume, live meter).
- `src/lib.rs`: `MediaEngine` wired to `AudioRouter`, fading-music reaper (`reap_fading`, bounded to 2 concurrent fading sessions), `open_music_with_fade`, `close_with_fade`, routing, metering, test chimes, and program tap.

### Core Engine (`desktop/crates/core_engine/`)
- `src/engine/playlist.rs`: engine-owned walk-in playlist playback, deterministic Fisher-Yates shuffle avoiding immediate repeat on loop wrap, automatic crossfade trigger before track end, failed-track skipping with loop guard, live shuffle/loop/crossfade toggling without interrupting current playback, and volume/mute preservation across tracks.
- `src/engine/mod.rs`, `src/engine/commands.rs`, `src/engine/music.rs`, `src/engine/tests/music.rs`: integration and unit tests.

### Desktop App (`desktop/crates/app/`)
- `src/commands/audio.rs`: Tauri commands for device discovery, routing get/set, test chimes, and live level polling.
- `src/commands/playlists.rs`: atomic JSON persistence (`audio-playlists.json` with corrupted-file set-aside and inclusion in backups) and CRUD commands.
- `src/recording/mod.rs` & `src/recording/files.rs`: `RecorderState`, auto-marker listener on `ProgramChanged`, manual marker commands, crash-safe `.markers.txt` / `.markers.json` sidecars, recordings list/delete/folder commands, and clean stop/finalization in `src/shutdown.rs`.
- `src/settings.rs`, `src/output/media.rs`, `src/startup/outputs.rs`, `src/startup/settings_files.rs`, `src/system/backup.rs`: startup wiring and persistence.

### Operator UI (`desktop/crates/app/frontend/src/`)
- `api/audio.ts`, `api/recording.ts`, `api/playback.ts`, `api/musicContext.ts`: TypeScript clients and contexts.
- `columns/outputs/audio/`: live flush meter bars in `Fader.tsx` (`useAudioLevels.ts`, polled at 100 ms only while playing), Playlists group in `MusicPicker.tsx`, compact playlist strip and `PlaylistQueue.tsx` sheet in `AudioPanel.tsx`, `RecordSheet.tsx` and header `Rec` indicator (`useRecording.ts`), and Settings shortcut button.
- `modals/playlist/PlaylistEditorModal.tsx` & `playlist-modal.css`: modal editor via `ui/modal/Modal` for creating/editing playlists, reordering tracks, importing audio, and setting crossfade/loop/shuffle.
- `screens/settings/audio/AudioSettings.tsx`, `RecordingSettings.tsx`, `audio-settings.css`: new `Audio` tab in `SettingsScreen.tsx` for device/channel routing, test chimes, playlists, and recording settings/history.
- `demo/music.ts`, `demo/programCommands.ts`, `demo/engine.ts`, `demo/types.ts`: UI-only browser sandbox support.

## Decisions and assumptions

- **Canonical 48 kHz stereo internal bus format**: All `SessionAudio` streams decode at 48 kHz stereo and `Mixer` maps stereo frames into each device's hardware channel count. Resampling runs only when hardware rate differs from 48 kHz. This lets live playback migrate seamlessly across devices with different sample rates or channel counts (for example 48 kHz 8-channel USB mixer to 44.1 kHz HDMI) with zero pitch shift or decoder restart, and guarantees a stable sample rate for program-audio recording. Alternative not taken: running decoders at each device's native rate and channel count, which wastes ring memory on 8-channel devices and forces decoder restarts on device switch.
- **Share one `AudioOutput` stream when both buses use the same device**: When Video and Music both point to System default or the same named device, `AudioRouter` reuses a single `Arc<AudioOutput>`. A second `cpal` stream is opened only when two distinct devices are chosen. Alternative not taken: always opening two separate streams, which causes exclusive-mode conflicts on some Windows audio drivers and doubles audio thread work on default setups.
- **Fallback to system default on unplug with explicit status**: If a configured output device is absent or disconnects, PALTO falls back to the system default device and marks `fallback: true` in `Settings -> Audio` rather than going silent mid-service. Alternative not taken: refusing to play until the device returns, which risks silence during a live service.
- **Engine-owned playlists with audio-thread crossfades**: `core_engine` owns playlist order, shuffle state, and track transitions, emitting `CloseFade` + `OpenFade` directives that `media_engine` executes sample-accurately on the audio callback thread. Alternative not taken: driving crossfades with JavaScript timers in React, which violates Decision 3 and jitters under UI load.
- **Playlists stored in local `audio-playlists.json`**: Stored alongside `output-settings.json` and `input-bindings.json` using atomic writes and included in backups, avoiding SQLite schema version churn and Convex sync changes (audio file paths are local device paths under Decision 9). Alternative not taken: adding new SQLite tables or syncing local audio paths through Convex.
- **Crash-safe 16-bit PCM WAV recording with marker sidecars**: Pure-Rust WAV writing with 2-second RIFF/data header checkpoints takes negligible CPU on a Ryzen 3 2200G, adds zero external codec dependencies, and survives sudden power loss with at most 2 seconds lost. Markers write to both human-readable `.markers.txt` and structured `.markers.json`. Alternative not taken: real-time MP3/AAC encoding via FFmpeg muxers, which increases CPU load during live video rendering and risks unplayable containers on power loss.
- **UI additions stay inside existing surfaces**: Playlist controls, queue, recording sheet, and meters live inside the existing right-column `Audio` panel and a new `Audio` tab in `Settings`, leaving the three-column layout unchanged.

## Not done and follow-ups

- Real-time DSP effects chain (EQ, compressor, sidechain ducking, noise suppression) and ASIO multichannel driver support were intentionally left out to keep CPU overhead minimal and avoid driver licensing complexity on Windows.
- Optional post-recording MP3/M4A export or trim/normalize tool can be added later as an offline step without risking live-service CPU spikes.
- Linking a walk-in playlist directly as a scheduled service item (or auto-starting a playlist on a section cue) is a natural follow-up once Group 6 (Actions/Macros) lands.
- `AudioSettings` and `AudioPanel` do not yet offer an input-only live level preview before pressing Record; live level activates as soon as recording starts (including while paused).

## How to test by hand on the church PC

1. **Separate devices and channels**: Connect a second audio device (for example USB audio interface or headphones alongside HDMI projector audio). Open `Settings -> Audio`, assign Video to HDMI and Music to the USB interface (or assign Video to Stereo Ch 1-2 and Music to Stereo Ch 3-4 on a 4+ channel mixer). Click **Test chime** on each bus and confirm each chime comes out of the expected speakers/channels. Unplug the USB interface while music plays and confirm audio falls back cleanly and shows the fallback notice.
2. **Walk-in playlists with crossfade**: Click the source picker in the `Audio` panel, create a new playlist with 3+ audio tracks, set crossfade to `4s`, enable Loop and Shuffle, and click **Save and play**. Lower the Music fader to ~40%, click Next track (and also let a track play near its end), and confirm smooth overlapping crossfades with volume preserved at 40% and live meter activity on the Music and Master faders.
3. **Crash-safe WAV recording**: In `Settings -> Audio`, choose your soundboard USB input (or `PALTO program audio` if no mic is connected) and verify `Automatically mark service item changes` is checked. Click `Rec` in the `Audio` panel header, press **Record**, verify the orange live clock stays visible in the `Audio` header when you click **Done** to return to the mixer, advance through 2-3 service items, drop a manual marker note, pause and resume, then click **Stop**. Open the recordings folder from `Settings -> Audio` and confirm the `.wav` plays cleanly and `.markers.txt` lists the timestamps. To test crash safety, start a 10-second recording and force-kill the process; confirm the `.wav` file still opens and plays cleanly.

## Merge notes

- **Base branch**: `main` (`874aa06`).
- **Files likely to conflict with other groups**:
  - `desktop/crates/protocol/src/commands.rs`, `events.rs`, `program.rs`, `playback.rs`, `lib.rs`, `tests/typescript.rs`, and `desktop/crates/app/frontend/src/api/protocol.fixtures.ts` (all changes are additive optional fields or new enum variants; regenerate fixtures with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`).
  - `desktop/crates/app/src/commands/mod.rs`, `settings.rs`, `startup/mod.rs`, `startup/settings_files.rs`, `shutdown.rs`, `system/backup.rs`.
  - `desktop/crates/app/frontend/src/screens/settings/SettingsScreen.tsx`, `styles/index.css`, `ui/Icons.tsx`, `app/App.tsx`, `columns/outputs/OutputsColumn.tsx`, `demo/programCommands.ts`.
  - `ROADMAP.md` and `ARCHITECTURE.md` (single-line additions at Group 18 and Decision 17).
