# Live Church Captions (Church Cap)

Church Cap, in the repo `Church-Cap/Live-Church-Captions`, is a local-first live captioning and translation server for churches. It takes one audio feed from the sound desk, transcribes it on the church computer with Whisper, and serves captions over the LAN to phones (by QR code), a room display, OBS and ProPresenter. It is not a lyrics or slide presenter. It is published under a project account ("Church Cap" / "Church Cap contributors"); no individual developer is named in the sources read. It is free under the MIT licence, with a donation option. Platforms are Apple Silicon macOS (signed and notarized), Windows 10/11 x64 (not Authenticode-signed) and 64-bit Linux (terminal-first). The current version is v0.9.0, released 2026-11-12. On 2026-12-03 the repo had 23 stars, 2 forks and 3 open issues.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-05-16 | initial commit | Repository created |
| 2026-05-20 | v0.1.0 | First release of local Whisper captions with QR access |
| 2026-05-23 | v0.2.0 | Public preview: better phone layout, session transcript, encrypted cache, TXT/VTT/SRT/JSON export |
| 2026-06-17 | v0.3.0 | Multilingual translation modes, diagnostics, sensitive-moment barrier |
| 2026-06-23 | v0.4.0 | QR-paired Service Leader page, Linux support |
| 2026-06-30 | v0.5.0 | CPU and GPU "Church Cap Box" appliance profiles |
| 2026-07-04 | v0.6.0 | CTranslate2 INT8 SMaLL-100 translation, audience language requests |
| 2026-07-20 | v0.7.0 | Word-timestamp cues with correction in place, bounded translation queues |
| 2026-07-23 | v0.7.3 | Silero-based guard against invented words after speech stops |
| 2026-08-11 | v0.7.6 | Service Context (Beta), Bible-reference formatting, audio watchdog |
| 2026-08-25 | v0.8.0 | Tauri desktop supervisor, installers, signed updater |
| 2026-11-12 | v0.9.0 | First-run assistant, ProPresenter outputs, fixed-language presentation outputs, new updater key |

The v0.7.5 changes (spoken translated audio) are described in the architecture doc but have no separate GitHub release.

## Features (current version)

**Capture and recognition**
- One selectable audio input, with a level meter, digital-silence warning and stalled-stream recovery.
- OpenAI Whisper or faster-whisper; CPU, NVIDIA CUDA, or Apple MPS (OpenAI Whisper only).
- Speed/accuracy slider, advanced timing controls, 15-second benchmark and hardware-based recommendations.
- Church glossary (`config/glossary.csv`), caption profanity filter, Bible-reference formatting, repetition-loop trimming.
- Optional Service Context from pasted sermon notes.

**Audience**
- QR code with hostname and IP fallback; no app or account.
- Live feed, optional session transcript, font size, light/dark, pause, screen wake lock.
- Translated captions through Argos or SMaLL-100, with language requests and a cap on active languages (default 2).
- Optional **Listen** button for translated speech (Sherpa-ONNX voices).
- UI strings localised for the supported caption languages.

**Outputs**
- `/display` (room screen), `/obs` (transparent overlay), `/propresenter` (Web object), each with `?lang=` for one fixed language.

**Operation and privacy**
- Password-protected operator page, with separate operator (9090) and viewer (8080) ports.
- Restricted Service Leader page paired by one-use QR.
- Blank/private mode, transcript retention controls, encrypted cache, export to TXT/VTT/SRT/JSON.
- Anonymised service reports, storage accounting and reviewed cleanup, factory reset.
- Tray or menu-bar app on Mac and Windows with signed updates; Docker for web-only testing.

**Known limits (v0.9.0 notes)**
- A page that connects during a private pause can still receive captions shown before the pause.
- Linux CUDA is unvalidated. No Intel Mac build. The Windows installer bundles CPU-only PyTorch.
- The project advises a 60–90 minute rehearsal before a live service.

## Innovative ideas

**1. Captions as revisable cues, not appended text.** A server-side cue ledger (`app/source_units.py`) compares consecutive Whisper hypotheses: agreed words form a stable prefix and only the newest tail stays mutable. Cues carry an ID and a rising revision, so a correction replaces the line in place; they seal at punctuation, 14 words, five seconds, window advance or a Whisper final. Only a sealed cue becomes history (`docs/architecture.md`).

**2. A guard only on the weak edge word.** Confident words publish immediately, and only a low-confidence last word near the live audio edge waits for a second matching decode. The sealed audio boundary is fed back so later rolling windows skip finished audio, keeping a one-second overlap. Decodes follow a start-to-start deadline, so model compute is not added on top of the refresh interval.

**3. Silence-hallucination protection.** Silero voice-activity detection limits recognition input to detected speech plus a short tail. Re-decoding unchanged audio cannot confirm a doubtful word, and model-added punctuation is not accepted as evidence that it was real (v0.7.3 notes).

**4. Different stability rules per surface.** Room Display and OBS use a two-line policy that shows only the server-confirmed stable words and keeps the last good wording if a revision is unstable. Phones may show the live draft until confirmed text exists. One cue stream serves both, with no extra model call or delay.

**5. Presentation outputs that are viewers of a special kind.** OBS, ProPresenter and Room Display connect with `role=presentation`. They are excluded from the congregation count but still create translation demand, so a fixed-language stream output keeps being translated with no phone watching. The operator sees their connection state, and ProPresenter gets a five-step in-app guide with a copyable Web-object URL.

**6. Demand-driven translation under a capacity cap.** By default the most-requested languages are translated, up to the operator's limit. Visitors can request an installed but disabled language, and the operator or Service Leader accepts or rejects it from a floating card showing slot use. Per-language queues are bounded and fair, obsolete drafts are coalesced, and only the stable prefix of the current English cue is retranslated.

**7. Shared, lazy spoken translation to phones.** A finished translated cue is synthesised once per language and shared by all listeners; with no listeners nothing is synthesised. Each language queue holds two cues and the browser drops a backlog over 4.5 seconds, so audio cannot drift far behind. A silent looping track in one HTML audio element keeps mobile Safari's tap permission and can expose native media controls (`docs/translated-audio.md`).

**8. A deliberately small remote for the service leader.** A one-use QR code (90 seconds, secret in the URL fragment) is exchanged for a restricted cookie with four-hour and two-hour-idle expiry. The phone can start, stop, blank, change input while stopped, manage languages and share the audience link, but cannot reach settings, updates or models. Its preview connects as a non-counted observer, and health shows green, amber or red from estimated delay.

**9. Private moments as a real barrier.** Blanking discards captions received while blanked, drops the active transcript draft, resets recognition buffers and uses a short drain window on resume so buffered private speech stays out of history. Pending and in-flight synthesised audio is discarded too. Phones show the notice in the viewer's language (note the known late-joiner limit above).

**10. Sermon notes without prompt bias.** Service Context extracts suggested terms, references and corrections from pasted notes for operator review, and by default applies only deterministic text corrections. Putting terms into Whisper's prompt is a separate experimental switch capped at two terms and eight tokens. Notes are held in memory and excluded from transcripts, reports and logs.

**11. Measurements that contain no content.** Versioned service reports (schema 13) record stage timing, word-guard counts, queue pressure, viewer-seconds, audio stalls and engine versions. They keep no audio, caption wording, rejected words, timestamps or confidence values, so a church can share one for tuning.

**12. Recover the stream, keep the model.** A watchdog on the PortAudio callback heartbeat tells legitimate silence from a stalled device. On a stall it reopens only the input, with backoff up to 30 seconds, clears stale audio so it is not decoded again, and keeps the loaded model and CUDA context.

**13. Thin native shell around one web app.** Every user surface is the same FastAPI web app. The Tauri app only supervises the engine: start, health check, tray, orphan prevention (a Windows job object, `windows_job.rs`), recovery and updates that are refused while captions are live. Linux and the appliance reuse the same code.

**14. Appliance identity kept separate from hardware detection.** The "Church Cap Box" experience is enabled only by an explicit environment variable or identity file, never inferred from a GPU. CUDA decides what can be accelerated; the profile decides which UI and limits apply (README, Deployment Profiles).

## Tech stack

**Confirmed**
- Python 3.10–3.13 (3.12 recommended); FastAPI 0.139.2, Uvicorn, Jinja2, WebSockets.
- openai-whisper 20250625, faster-whisper 1.2.1 (CTranslate2), NumPy, sounddevice (PortAudio), Silero VAD.
- Translation: Argos Translate, SMaLL-100 (CTranslate2 INT8 or PyTorch), OPUS-MT for Tigrinya, OpenCC for Chinese scripts.
- Speech output: Sherpa-ONNX.
- Plain HTML, CSS and JavaScript front end; flag-icons SVGs.
- Desktop shell: Tauri 2.12 (Rust 2024) with single-instance, opener and updater plugins; packaged Python engine built from a PyInstaller-style spec (`church_cap_engine.spec`).
- Tests under `tests/` (321 reported passing at v0.7.6); CI with Bandit and pip-audit.

**Inferred**
- The website is hosted on a site builder (it looks like Wix, from the served scripts).
- Large single files (`app/main.py` about 197 KB, `operator.html` about 316 KB) suggest no front-end build step or component framework.

## Sources

- https://github.com/Church-Cap/Live-Church-Captions (README, source tree, commits)
- https://github.com/Church-Cap/Live-Church-Captions/releases
- https://github.com/Church-Cap/Live-Church-Captions/blob/main/docs/architecture.md
- https://github.com/Church-Cap/Live-Church-Captions/blob/main/docs/service_leader_controls.md
- https://github.com/Church-Cap/Live-Church-Captions/blob/main/docs/translated-audio.md
- https://github.com/Church-Cap/Live-Church-Captions/blob/main/docs/project/ROADMAP_TO_V1.md
- https://www.churchcap.org

Claims about behaviour come from the project's own docs and release notes; the app was not installed or run.
