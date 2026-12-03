# EmetPro (formerly Selah)

EmetPro is free, open-source church projection and live-streaming software (Bible, lyrics, media, service plans, phone remote, OBS) by José Chávez (GitHub `joseMChavez`). It is a **Tauri 2 (Rust) + SvelteKit desktop app, not Electron**; Electron was only the fallback plan (decision D-010). It runs on Windows, macOS (10.15+) and Linux, in English, Spanish and Italian, under GPL-3.0, with no account and no paid tier. The latest published release is **v0.12.3 (2026-11-27)**; `main` is at 0.13.4 (HEAD 2026-12-01), which has no tag or release yet. It is pre-1.0, developed mostly on Linux, with unsigned installers, and the repository had 1 star when checked (2026-12-03).

## Development history

The first commit is dated 2026-10-31, and there were 187 commits by 2026-12-01.

| When | Version | What landed |
|---|---|---|
| 2026-10-31 | pre-0.2 | Project brief; Tauri + Svelte spike for second-monitor output, media, PDF, Bible, OBS; CI installers |
| 2026-11-02 | 0.3.0 | Lyrics, dual-version Bible, clock and timer, SQLite, PowerPoint/Impress, logo watermark |
| early Nov | 0.4–0.5 | Private LibreOffice download; code split into per-feature plugins; own song format and Holyrics import |
| Nov 4–10 | 0.6–0.8.1 | Phone remote, service plans, presenter view on phone, phone whiteboard |
| Nov 14 | 0.9.0 | Renamed Selah → EmetPro, with data migration |
| Nov 15–17 | 0.10.x | Word highlighting, animations, MP4 conversion, local video server, rich text, `.emetplan` |
| Nov 21 | 0.11.x | Media Studio (songs with synced tracks), live key change |
| Nov 25–26 | 0.12.x | Whisper lyrics, auto-sync, vocal removal, console ↔ phone messages |
| Nov 30 – Dec 1 | 0.13.x (untagged) | Four-stem mixer, band remote, who-sings cues, compact console, OBS camera grid, chord detection |

## Features (current version)

0.13.x items are on `main` only.

- **Screen:** console plus fullscreen output on a chosen monitor; preview before send; black and clear; autofit, alignment, background, logo watermark.
- **Bible:** import Beblia XML (none bundled in releases); reference and word search; two versions side by side; copyright always shown.
- **Lyrics and text:** library, image, GIF or video backgrounds, fonts, `**` slide breaks; rich-text slides with headings, lists and colours.
- **Media:** images, video, PDF, PowerPoint/Impress/Keynote (converted to PDF); countdown and clock.
- **Plans:** sections, songs, verses (paste a list), media, text, pauses; "Next"; media copied into app storage.
- **Media Studio:** sections and order, track sync, SVG backgrounds, transpose, key detection, lyric transcription, stems, chords.
- **Remote:** QR-paired browser page for the operator; whiteboard, highlighting, messaging; a separate band QR.
- **Streaming:** OBS setup over obs-websocket, lower thirds, start and stop; camera grid (0.13.3).
- **Interchange:** `.emetpro` songs, `.emetplan` plans, Holyrics `.hpls` import.

## Innovative ideas

### Accompaniment for churches without musicians (Media Studio)
- **The track follows the operator.** A song is a set of sections written once plus an order that repeats them, and only start times are stored. Clicking any slide seeks the audio, a custom order rearranges the recording by jumping at section ends, and "End" fades over 4 s. The same song can also be run live without the track (D-029).
- **Music is never cut by accident.** If something else is sent to screen while a track plays, the console asks whether to finish the song or keep it at 30 % volume behind the reading. A top-bar transport stays visible from every tab (D-029).
- **One-button preparation.** "Prepare with the track" transcribes lyrics with built-in whisper.cpp, aligns each slide to the sung words (entering 0.3 s early, snapping to vocal onsets), marks doubtful slides "review" and separates the audio. Manual marks are never overwritten (D-029).
- **Sync without knowing the song.** The operator taps only section starts and the app distributes the slides by word count. Waveform view and 75 %/50 % marking speed help, and slower playback is pitch-corrected (D-029).
- **Replace only what you can play.** Local htdemucs separation gives vocals, drums, bass and "rest", each normal, −9 dB or off, with loudness matched to the original. Mixes are rendered and cached in Rust to avoid holding 400 MB of decoded stems in Web Audio (D-031).
- **Live transposition and key detection.** Each song can shift ±6 semitones without changing speed (Signalsmith Stretch), from console or phone. The app proposes the track's key and offers the second candidate as a one-click correction; the author reports 53/62 correct first guesses on classical recordings (D-029).
- **Own chord detector feeding ChordPro.** Chroma plus bass and Viterbi smoothing places chords on the sung words, edited inline as `[G]`. The docs state about one chord in five needs fixing on real recordings, and chords never reach the church screen (D-036, 0.13.4).

### The band and singers
- **Declare your instrument, and the track gives way.** A musician scans the band QR and picks an instrument, and that stem is removed or softened in every song. Drums, piano and bass are exclusive, and a conflicting claim is decided by the console; on disconnect the console asks whether to restore the part (D-032).
- **Entry countdowns from stem activity.** The app measures when each stem actually sounds, and the phone shows "You rest until 1:23", "Entering in 5…" or "You play now" (D-032).
- **Who sings, with vocals ducked only there.** Rehearsal marks each section occurrence with lead, choir, solo or named parts. The recorded vocal is removed only where a present singer sings, with 150 ms ramps (D-033).
- **Two QR codes, two permission levels.** The band key can only change the mix, declare an instrument and send messages, enforced by the server from the key that opened the socket. A leaked photo of that QR cannot change what the congregation sees (D-032).

### Phone and operator communication
- **Console ↔ preacher messaging.** The console asks a phone (or all) a question with one-tap replies (OK, Yes/No or up to four options), sees delivered, seen and answered, and the first answer closes it elsewhere. It is deliberately silent because console audio feeds the PA; an OS notification is optional (D-030).
- **Whiteboard over live content.** Finger drawing on the phone appears on the projector, over verses, slides or PDF pages, or on blank sheets, with strokes remembered per layer. The output window measures word rectangles so the phone can redraw text exactly where it is projected (D-021).
- **Undo instead of confirm.** Jumping within the current content never asks; a "Back to page 5" chip stays for a few seconds and returns to the origin even after several jumps (D-020).

### Text, plans and data
- **Word-level highlighting as content.** Marker, underline or colour is applied by tapping words on console or phone, anchored by word index plus the word itself so it survives resizing and is dropped if the lyric changes. Marks on plan items can be prepared before the service (D-023).
- **Cascading animation settings.** General → plan → section → song, so a "Sermon" section can switch animations off while worship fades (D-024).
- **Preacher-to-booth plan files.** `.emetplan` carries a plan or one section with media, songs, tracks and per-file SHA-256, omits videos unless ticked (email limits) and sends Bible references, not copyrighted text. Import accepts only bundled `@n` file references, blocking crafted paths (D-028).

### Operating robustness
- **Videos over a localhost server.** After crashes with Tauri's asset protocol on macOS, video is served from 127.0.0.1 with a per-launch key and range support (D-026). Unplayable HEVC gets an offer to convert with `avconvert` or `ffmpeg`, leaving the original untouched (D-025).
- **Heavy dependencies on demand.** LibreOffice, the Whisper model, htdemucs and ONNX Runtime download only when requested, pinned by size or SHA-256, and are removable (D-015, D-029).
- **Short-screen compact mode.** Under 800 px height the console switches density, keeps Black and Clear in the top bar, and folds panels that show their state when closed (D-034).
- **Church screen on the stream.** One OBS source per camera with a live grid and keys 1–9; projected images and PDF pages can be pushed full screen to OBS, optionally following the church screen (D-035).

## Tech stack

### Confirmed (from `Cargo.toml`, `package.json`, docs)
- Tauri 2, Rust (edition 2024), SvelteKit with Svelte 5, TypeScript, Vite, Vitest.
- SQLite (`rusqlite`, bundled); `axum` HTTP/WebSocket for the remote; `tower-http` for local video; `obws` for OBS.
- pdf.js; LibreOffice, PowerPoint or Keynote for presentation conversion.
- `whisper-rs`/whisper.cpp, htdemucs on ONNX Runtime (`ort`), `symphonia`, `rubato`, `flacenc`, `rustfft`, Signalsmith Stretch (WASM).
- Linux uses `gtk` for fullscreen on a chosen monitor (Wayland).
- One backend and one frontend folder per feature, each backend feature an internal Tauri plugin; frontend reaches Tauri only through `lib/platform`.
- Installers built by GitHub Actions: msi, NSIS exe, universal dmg, deb, rpm, AppImage.

### Inferred / limits
- Third-party plugins (sandboxed iframe panels) are described as a next step and are not built.
- NDI output is not a feature; NDI appears only as an OBS camera source type.
- Vocal separation is unavailable on Intel Macs, and the docs say Windows and macOS are tested less than Linux.
- Performance and accuracy figures above are the author's own and were not reproduced; the app was not built or run for this research.

## Sources

- https://github.com/joseMChavez/emetpro (README, source tree)
- https://github.com/joseMChavez/emetpro/releases
- https://github.com/joseMChavez/emetpro/blob/main/docs/DECISIONS.md
- https://github.com/joseMChavez/emetpro/blob/main/docs/RELEASES.md
- https://github.com/joseMChavez/emetpro/blob/main/docs/ARQUITECTURA.md
- https://github.com/joseMChavez/emetpro/blob/main/docs/PENDIENTES.md
