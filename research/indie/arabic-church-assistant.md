# Arabic Church Assistant

**Arabic Church Assistant** (formerly *Verse Finder*; repo `SamehFaragallah/arabic-church-assistant`) is a bilingual Arabic/English live-listening church projection app that listens continuously to a sermon or worship leader and automatically projects mentioned or quoted Bible verses, follows multi-verse Scripture readings, and cues hymn lyrics or YouTube accompaniment videos onto a sanctuary projector and livestream overlay. Developer: **Sameh Welson Faragallah** (solo developer building for Arabic-speaking congregations, particularly Egyptian colloquial + Van Dyke Arabic services). Platforms: **Windows 10/11 x64** (portable Electron desktop folder, plus a 7.3 GB air-gapped offline edition) and **macOS** (signed and Apple-notarized `.app` builds for Apple Silicon macOS 14+ and Intel macOS 13.4+), plus a standalone local Node.js web-server mode (`node server.js --open`) with browser display URLs and a LAN HTTPS mobile remote. Price and licence: **100% free**; source code is public on GitHub with no `LICENSE` file (`license: null` and `"private": true` in `package.json`, meaning default copyright applies to app code while bundled Bibles, Silero VAD, Cohere ASR, and the Tasbe7na song database carry their respective public-domain, MIT, Apache-2.0, or granted permissions). Current version: **v3.4.15** for Windows (**2026-12-03**) and **v3.4.11-mac** for macOS (**2026-11-30**), across 35 commits since the repository opened on 2026-11-19.

## Development history

| When | Version | What landed |
|---|---|---|
| Pre-repo | v1–v2 (*Verse Finder*) | Browser-based Chrome Web Speech + offline Whisper prototype; suffered Chrome silence cut-offs and high Egyptian-dialect WER |
| 2026-11-19 | v3.4.0 | Initial public repo as *Arabic Church Assistant*: Windows Electron desktop app, Python speech engine (`CohereLabs/cohere-transcribe-arabic-07-2026` + headless Chrome Google STT), bundled Van Dyke & 4 English Bibles, ESV/API.Bible keys |
| 2026-11-19 | v3.4.1 | 4-part 7.3 GB air-gapped Windows offline edition; dual-language Google STT timing fixes (~0.5 s latency), live interpreter detection, NKJV-under-Arabic default |
| 2026-11-20 | v3.4.1-mac | First signed and Apple-notarized macOS builds (Apple Silicon and Intel) using Core Audio and `~/Library/Application Support` |
| 2026-11-29 | v3.4.2–v3.4.3 | Intel Arc GPU (`xpu` float16) local ASR support; API.Bible chapter-level caching & FUMS v3 reporting; fuzzy contiguous quote auto-projection; Lord's Prayer / set-prayer suppression |
| 2026-11-29 | v3.4.4–v3.4.5 | Redesigned console (top unified search + left rail); bundled Tasbe7na SQLite database (trimmed to 11,535 Arabic songs) with slide-by-slide lyric following; Images pan/zoom tool; scripture priority over identical song lyrics |
| 2026-11-29 | v3.4.6–v3.4.9 | Compiled `launcher.cs` relative-path `.exe`; card "why not auto-shown" diagnostics; 20 s cross-pause sung-line matching; 2-minute silence auto-pause on paid STT streams; bundled Boles Basely & Word & Melody channel indexes (~2,240 videos); non-destructive image crop |
| 2026-11-30 | v3.4.10–v3.4.11 (+ `-mac`) | Self-updating delta updater (`updater.js` with SHA-256 verification and automatic rollback); opt-out background post-service diagnostic/recording uploader (`reports.js`); updated macOS release |
| 2026-12-02 | v3.4.12–v3.4.14 | Split-sentence reference parsing (`1 Samuel … ch. 1 v. 15–20`); binary-search max font sizing and line-spacing control; foldable searchable Settings with built-in developer feedback box; ElevenLabs and Deepgram removed in favour of Soniox |
| 2026-12-03 | v3.4.15 | Hot-plug audio device polling and live mic switching without restarting PortAudio/app; word-join/split quote alignment (`«ها أنا ذا»` ↔ `«هأنذا»`, `"Forgot so"` ↔ `"For God so"`), fuzzy English quote index, two-breath quote stitching, and fuzzy hymn-title fallback cards |

## Features (current version)

**Speech-to-screen & audio**
- Four listening modes: **Google** (free default via hidden headless Chrome), **On this PC** (free offline `Cohere Transcribe Arabic` on NVIDIA CUDA 6 GB+, Intel Arc XPU, or CPU on Windows), **Soniox** (`stt-rt-v6` cloud WebSocket at ~$0.12/hr with Bible/hymn keyterm hints), and **Automatic** (picks local GPU if available, else Google, with automatic mid-service failover).
- Live sound-desk or room microphone with hot-plug device switching, Windows system loopback (**This PC's sound** for Zoom/YouTube), **Test with a recording or video** rehearsal mode, and typed text simulation.

**Scripture & reading follower**
- Understands Arabic (MSA and Egyptian colloquial numerals/ordinals), English, and ASR-misspelled book names; detects unreferenced spoken quotes (Arabic and English) mid-sentence once enough ordered words match; suppresses configurable weekly liturgical formulas (**Set prayers** in `data/phrases.json`); accepts spoken navigation (`«اللي بعده»`, `"next verse"`).
- Follows announced passages or consecutive verses automatically (~1 s lookahead before each verse ends, configurable 0–3 s), stops at chapter or passage ends, waits for both voices in bilingual readings, and steps back if the speaker stops to preach.
- Bundled Smith & Van Dyck Arabic Bible (toggleable `tashkeel` vowel marks) plus offline KJV, BSB, WEB, and ASV; built-in keys, chapter prefetching, and 28-day cache for ESV and 30+ API.Bible translations (NKJV default underneath Arabic, NIV, NLT).

**Hymns, lyrics & media**
- Bundled Tasbe7na database of **11,535 Arabic songs** (`data/songs.db`) rendered slide-by-slide with automatic chorus interleaving (`ق`) and live sung-slide tracking.
- YouTube playlist manager plus ~2,240 pre-indexed hymn accompaniment videos from *Boles Basely Music* (across keys `طبقة 1/2/3`) and *Word & Melody* (`كلمة ولحن`), auto-playing only when a song in the church's playlists is explicitly announced for singing.
- **Images** workflow: drag/paste/pick images (e.g., giving QR codes or notices), live pan/zoom (`+`/`-`/arrows) synced directly to the projector, and non-destructive pixel **Crop**.

**Operator console, outputs & remote**
- Slim top bar with unified `/` (`Ctrl+K`) search across Bible, song lyrics, local videos, and YouTube; left rail (**Live**, **Bible**, **Lyrics**, **Videos**, **Images**, **Plan**, **History**); **Hold** (`H`) to freeze auto-projection while queuing cards; 10-step **Back** (`Backspace`) undo stack; custom screen messages.
- Auto-fullscreen projector window on secondary monitor plus LAN/local browser endpoints on `:5050` (`/display`, `?layout=lower&bg=transparent` for OBS lower-thirds, `?bg=green` chroma key, `?en=1`, `?video=1`); 7 bundled Arabic webfonts (`Amiri`, `Cairo`, `Noto Kufi`, `Noto Naskh`, `Readex Pro`, `Scheherazade New`, `Tajawal`) plus `IBM Plex Sans` and `EB Garamond`.
- PIN-protected HTTPS mobile web remote (`:5443`, auto-generating a LAN SAN certificate so mobile browsers permit microphone capture) with thumb-pinned Prev/Next, live detected cards, **Hold to speak** voice-command button, Bible cascade picker, and YouTube/playlist search with video scrubber.
- Per-second attributed history (`data/history/*.jsonl`), 60-day millisecond logs, optional ~11 MB/hr Opus/WAV service recordings linked by timestamp to every transcript line, CLI deterministic replay tool, and background delta self-updater.

## Innovative ideas

1. **Headless-Chrome Web Speech bridge with external Silero VAD cutting and dual-recognizer language arbitration.**
   Browser `webkitSpeechRecognition` normally dies on silence timeouts or hangs open indefinitely on reverberant church PA audio, and only listens to one language at a time. `engine/live.py` spawns a hidden Chrome instance with an isolated profile serving `engine/google.html`, streams 16 kHz PCM into a custom `AudioWorkletProcessor` (dropping 1 sample in 128 when hardware clocks drift), and uses local ONNX Silero VAD pauses to overlap fresh recognition sessions (`"cut"`) with zero lost words. For bilingual services, it runs `ar-EG` and `en-US` recognizers simultaneously on the same audio and discards Google's confidence scores—which transcribe Arabic speech into high-confidence English homophones (`"Iowa Stephanie"` for `«ايوه اشتغل»`)—in favour of word-yield and reference/command heuristics (95% accuracy on home test recordings; README & `engine/google.html`).

2. **Zero-configuration live sermon interpreter mode.**
   When a guest speaker preaches in English with a live Arabic interpreter (or vice versa), the speech engine detects alternating-language sentences automatically ("an interpreter is at work") without operator setup. It tightens VAD segmentation to 0.3 s pauses, runs the local Cohere ASR model in *both* Arabic and English on every audio slice (filtering out hallucinated loops, mixed-script gibberish, and model self-translations), splits bilingual transcripts so references resolve from whichever language was clearer, and during Scripture readings waits until both speaker and interpreter finish a verse before advancing (README "A sermon with an interpreter", `test/fixtures/ezekiel37-interpreted-live.jsonl`).

3. **Colloquial Arabic & ASR-error-tolerant Scripture NLP with mid-utterance projection.**
   `public/engine.js` normalizes diacritics, hamza/alef variants, and Persian letterforms, parses spoken references across classical and Egyptian colloquial numerals (`«يوحنا تلاتة عدد ستاشر»`), and resolves phonetic ASR corruptions (`«رسالة يومية»` → Romans, `«في ليبيا 4 عدد واحد»` → Philippians 4:1) as well as word-boundary splits/merges (`«ها أنا ذا»` ↔ `«هأنذا»`, `"Forgot so"` ↔ `"For God so"`). Unreferenced quotes go live *while the pastor is still mid-sentence* (~3 s into John 3:16 instead of 8 s) once confirmed across two consecutive streaming updates, stitch clauses spoken across two breaths within 15 s, and consult `phrases.json` so weekly liturgical formulas (Trinitarian invocation, doxology, Lord's Prayer) never trigger false-positive verses (README, `public/engine.js`, v3.4.3 & v3.4.15 notes).

4. **Anticipatory reading follower with preacher-pause rollback and explainable cards.**
   Rather than requiring an operator to tap Next or a speaker to say "next verse", the `Director` state machine tracks word progress through the displayed verse and puts up the next verse ~1 s *before* the current verse finishes (adjustable 0–3 s), halting cleanly at the announced passage end or chapter boundary. If the screen advances expecting continuous reading but the pastor stops to expound (8 s of silence or non-verse commentary), the projector automatically steps back to the verse being discussed—and every card that *stays* unprojected explicitly tells the operator why (*Hold is on*, *song being sung*, *Clear quotes off*, or *too few clear words*; README & v3.4.6 notes).

5. **Intent-gated hymn auto-play with key-aware Arabic accompaniment indexing.**
   Mentioning a hymn title in a prayer or sermon illustration (`«يا راويني يا يسوع بحنانك»`) previously triggered unwanted music videos; the app now distinguishes *invitations to sing* (`«خلونا نرنم …»`, `"let's sing …"`) from mere mentions, auto-playing only invited hymns found in the church's own playlists while surfacing cards for everything else. It ships with 11,535 Tasbe7na Arabic lyric entries unfolded into sung verse/chorus order (followed live across a 20 s sliding window) alongside ~2,240 pre-scraped accompaniment videos (`data/songs-given.json`) covering multiple musical keys (`طبقة 1/2/3`), parsing spoken `«طبقة …»` as a key modifier rather than part of a song title (`engine/lyrics_import.py`, v3.4.4–v3.4.8 notes).

6. **Cost-gating silence pause with 2-second audio pre-roll and multi-tier ASR failover.**
   Because real-time cloud STT bills per streamed second, `engine/live.py` closes paid Soniox streams after 2 minutes of VAD silence (pre-service or breaks) and reopens them automatically upon speech or music while prepending the buffered 2 seconds prior to voice onset so opening words are never clipped, and halts listening on OS sleep. If an online service loses internet, runs out of credit, or lacks an API key—or if CUDA/XPU crashes twice in 10 minutes—the engine transparently falls back down the chain (Soniox → local GPU → Google / CPU) while buffering up to 40 s of audio across model reloads (README, `test/engine_faults.py`).

7. **Timestamp-faithful service replay harness and post-exit background telemetry.**
   Every rule change is regression-tested against real recorded church services (`test/fixtures/*.jsonl` + `.truth.json`) and via `test/replay-log.js` (executable on church PCs without Node via `ELECTRON_RUN_AS_NODE=1`), which feeds historical word-by-word arrival timestamps into current detection rules to diff `THEN` vs `NOW` projector changes. In production, optional ~11 MB/hr audio recordings link each logged sentence to its exact audio offset, and a detached Node worker (`reports.js`) continues uploading diagnostics after the operator closes the app so missed Sunday verses can be root-caused mid-week (README, v3.4.10 & v3.4.15 commits).

8. **Zero-prerequisite portable folder with self-rolling-back delta updates.**
   On Windows, `Setup.bat` / `engine/setup.ps1` unpacks an isolated NuGet Python 3.14.7 + MSVC runtime (`engine/python`) inside the app folder and uses a tiny compiled C# launcher (`electron/launcher.cs`) instead of machine-bound `.lnk` shortcuts, letting a church copy one folder—Bibles, 4 GB ASR weights, playlists, and settings included—straight to another PC. Starting in v3.4.11, `updater.js` downloads ~19 MB delta zips when idle, verifies SHA-256 digests, stages backups in `data/updates/before-<version>`, applies updates on launch, and automatically restores prior files if startup fails (v3.4.6 & v3.4.11 commits).

## Tech stack

**Confirmed** (`package.json`, `engine/requirements.txt`, `engine/setup.ps1`, `server.js`, `electron/main.js`)
- **Shell & server**: Electron `45.3.3`, Node.js `>=18` with zero npm runtime dependencies—pure Node built-ins (`http`, `https`, `fs`, `crypto`, `events`, `child_process`). Small C# launcher (`electron/launcher.cs`) and PowerShell setup scripts on Windows; shell bundle/codesign/notarize build (`macos/build.sh`) on macOS.
- **Frontend & detection**: Vanilla HTML/CSS/JavaScript (`public/index.html`, `display.html`, `remote.html`, `settings.html`, `app.js`, `styles.css`) and isomorphic UMD detection/director module (`public/engine.js`, ~205 KB) shared between browser and Node.
- **Speech engine (`engine/`)**: Python `3.14.7` (portable NuGet package on Windows), PyTorch `2.11.0` (CUDA `float16`, Intel Arc `xpu` `float16`, or CPU `bfloat16`/`float32`), Hugging Face `transformers==5.23.0` running `CohereLabs/cohere-transcribe-arabic-07-2026` (`CohereAsrForConditionalGeneration`), `onnxruntime` running `silero_vad.onnx`, `sounddevice` (PortAudio) + `soundcard` (WASAPI loopback) + `av`, `websockets>=15` (Soniox `stt-rt-v6` WebSocket + local headless Chrome `webkitSpeechRecognition` AudioWorklet bridge).
- **Data, certs & testing**: JSON Bibles (`ar_vandyke.json`, `ar_svd.json`, `en_kjv.json`, `en_bsb.json`, `en_web.json`, `en_asv.json`) plus server-side API.Bible chapter cache (`data/english-cache.json`) and FUMS v3 reporting; SQLite (`data/songs.db` converted read-only via Python `sqlite3` into `data/lyrics.json`); OpenSSL-generated 10-year SAN cert for `:5443`; 5 Node test suites (`test/*.test.js`) and 98-check Python fault-injection suite (`test/engine_faults.py`).

**Inferred**
- Browser live sync between `server.js` (`EventEmitter` hub) and console/display/remote views uses Server-Sent Events / HTTP endpoints over Node's built-in `http`/`https` servers rather than third-party WebSocket libraries.
- The developer's telemetry and configuration endpoint (`api.samehf.com/aca`) runs on a self-hosted Raspberry Pi referenced throughout commit messages ("as on the Pi", "the Pi").
- Application code, tests, and release documentation are co-authored with Claude Opus (`Co-Authored-By: Claude Opus 5.5` across commits).

## Sources

- https://github.com/SamehFaragallah/arabic-church-assistant (README, `package.json`, `PROJECT_PROMPT.md`, commit history, source tree)
- https://github.com/SamehFaragallah/arabic-church-assistant/releases (release notes for `v3.4.0` through `v3.4.15`, `v3.4.1-mac`, `v3.4.11-mac`)
- https://samehfaragallah.github.io/arabic-church-assistant/ and https://samehfaragallah.github.io/arabic-church-assistant/en/ (official Arabic and English product pages)
- https://api.github.com/repos/SamehFaragallah/arabic-church-assistant (repository metadata, tags, file tree)
- `research/indie/_candidates.md` (row 71: starting lead verified and updated from v3.4.14 to v3.4.15)
