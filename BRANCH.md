# Group 25: Speech and AI

Status: done (untested with a real microphone and a real recogniser; see "Not done").
Branch `group-25-speech-ai`, base `main` at 874aa06.

## Goal

Add listening to PALTO without making the church PC heavier or putting a service at risk: live captions, translation, spoken verse suggestions, voice commands, lyric following, an assistant, AI looks and spoken announcements. Everything works offline or is clearly optional and online, models are opt-in downloads loaded only while listening, nothing is bundled, nothing blocks the operator.

## Features covered

| Feature | Research | Status |
| --- | --- | --- |
| Live captions | [live-captions](research/features/live-captions.md) | built (band on the projection, original, translated or both) |
| Translation | [machine-translation](research/features/machine-translation.md) | built for captions and for songs (translated copy of a song) |
| Spoken verse detection | [speech-verse-detection](research/features/speech-verse-detection.md) | built as suggestions only; no auto-live |
| Voice-following lyrics | [speech-lyric-following](research/features/speech-lyric-following.md) | built, off by default |
| Assistant | [ai-assistant](research/features/ai-assistant.md) | built (slash commands without a model, plans from a chat model) |
| AI design | [ai-design](research/features/ai-design.md) | built for Looks |
| Spoken announcements | [spoken-announcements](research/features/spoken-announcements.md) | partial: read any text or the slide on air with the system voice; no scheduled loops or gong |
| Voice commands | [voice-commands](research/features/voice-commands.md) | built, off by default |
| MCP for agents | [mcp-ai-agents](research/features/mcp-ai-agents.md) | skipped (belongs with group 6, one list of actions) |

## What was built

New crate `desktop/crates/speech` (pure logic, no audio or network, 84 tests):

- `segmenter.rs`: energy voice detector with an adaptive noise floor, cuts phrases at pauses or at a maximum length.
- `resample.rs`, `wav.rs`, `multipart.rs`: microphone audio to 16 kHz mono, WAV bytes, upload body.
- `api.rs`: request and reply shapes for an OpenAI-style transcription server, chat completions and LibreTranslate; `is_local` tells local and network addresses from online ones.
- `numbers.rs`, `verses.rs`, `watch.rs`: spoken number words, reference detection with mishearing recovery ("Travers 29 verse 13"), joining a reference split by a pause, no repeats within 20 s.
- `commands.rs`: voice command grammar. `follow.rs`: repeat-aware lyric follower. `captions.rs`: hallucination and sound-tag filter, glossary, wrapped scrolling board with fade.
- `hearing.rs`: one object that turns a transcript into effects (captions, suggestion, action, step, translate request), unit tested end to end.
- `plan.rs`, `design.rs`, `translate.rs`, `tts.rs`, `settings.rs`, `models.rs`: validated assistant plans, validated AI looks, numbered line translation, system voice commands, settings, model catalogue.

Engine and projection:

- `EngineCommand::SetCaptions` and `ProgramState.captions` (optional field, skipped when empty); capped at 400 letters in `core_engine/src/engine/commands.rs`.
- `render_engine/src/main_scene/band.rs`: a caption band at the bottom of the projection. The scene hides it when the Messages layer is cleared and lets it update while frozen (`app/src/output/scene`).

App (`desktop/crates/app/src/speech/`): `capture.rs` (microphone), `listen.rs` (capture, segment, transcribe, hear threads), `server.rs` (starts and stops a whisper.cpp server on this computer when configured), `downloads.rs` (model download with progress and cancel), `speak.rs` (system voice, music ducking), `ai.rs` (chat, design, translation calls), `commands.rs` (Tauri commands, song translation), `state.rs`, `effects.rs`, `scene.rs`, `http.rs`.

Frontend:

- Settings, new tab "Speech & AI" (`screens/settings/speech/`): listening, microphone test, behaviours, recogniser and model downloads, translation and AI, voice.
- Floating cards (`app/attention/useSpeechToasts.ts`, existing toast container): listening with Stop, recogniser trouble, "Heard John 3:16" with Open.
- Assistant dialog (`modals/assistant/`), reached from Service actions and Ctrl+J.
- Bible dialog takes an initial query, so a suggestion opens with the verse already picked.
- Look editor: a "Design with AI" row. Library inspector: "Translate…" on songs.

## Decisions and assumptions

1. **No speech engine inside PALTO.** PALTO sends short WAV pieces to an HTTP recogniser (the OpenAI transcription request shape: whisper.cpp server, faster-whisper-server, LocalAI, Groq, OpenAI). Why: whisper-rs or sherpa-onnx would add a C++ build, 10s of MB and a Windows cross-build risk, and the engine would sit in the live process. Not taken: bundling a native engine. If it is wanted later, only `listen.rs` changes.
2. **Models are downloads, the server is the operator's.** Models (Whisper ggml, 32 to 190 MB) download from huggingface.co on request into `<data>/models/speech`. The whisper.cpp server program is a path the operator sets (link in the settings); when the address is local and a program and model are set, PALTO starts it on listening and kills it on stop or exit. Why: the program is a separate release asset whose file names change; downloading and unpacking it blindly could not be tested here. Not taken: auto-downloading the server.
3. **Nothing leaves the network without a switch.** Every call goes through `SpeechSettings::allowed`: addresses that are loopback, private (192.168, 10, 172.16 to 31, ::1) or `.local` are fine; anything else is refused until "Allow sending to online services" is ticked. Keys are plain JSON in the data folder, the same as the sync token. Not taken: an OS keychain (no existing dependency).
4. **Verses are suggestions only.** A card opens the Bible dialog with the verse already picked; the operator cues it. Chapter-only mentions are weak suggestions. Why: the research (AnchorCast, Anthem, Church Presenter) shows false positives on air cost more than one click. No auto-live mode.
5. **Lyric following and voice commands are off by default.** They act on the screens without a click. Following only moves forward to the nearest matching slide (repeated choruses resolve to the next one), going back needs nearly the whole slide sung, and any move the operator makes wins.
6. **Voice commands: safe set and wake word.** "next slide", "previous verse", "next song", "go to verse 12" work as a whole short phrase; black, clear, logo, live, freeze, play, pause and a bare "next" need the wake word first ("palto, black screen"; one letter of mishearing allowed). Matched commands are never shown as captions. Not taken: free-form commands inside long sentences.
7. **Captions are per phrase, not revised.** The recogniser is called on phrases cut at a pause or 6 s, so captions lag by about the phrase plus the recognition time and are not rewritten after the fact. Why: revisable cues need interim decoding, which would double the load on a Ryzen 3. Translation shows the original at once (Both) or waits up to 4 s for the translation and falls back to the original (Translated).
8. **Captions are a band on the projection, not a Message item.** One fixed style (white on 72 percent black, 3.2 percent of the width). Why: group 14 owns audience messages and overlays; this is the smallest addition. The Messages key hides it. Not taken: caption style settings, a separate caption output (groups 1 and 2).
9. **The assistant is validated and manual.** The model must answer with one JSON object of at most 6 steps from a fixed set (show a verse, next, previous, black, clear, logo, live, go to an item by title, timer, stage message, speak); truncated or unknown replies are refused. Nothing runs until Do it, and a plan goes stale if the live item changed. Only item titles and the on-air title are sent, never lyrics; the prompt says typed text and titles are data. Not taken: tool calls that edit the service.
10. **AI design only changes Looks.** The model fills a whitelist of 25 text-style keys with clamped values and fonts from the installed list; the result is previewed in the Look editor and saved only by the operator's own Save. Not taken: AI backgrounds, graphics or slide layouts (groups 4 and 20).
11. **Song translation makes a copy.** "Translate…" creates a new library song "Title (Language)" with the same slides and arrangement, tagged with the language, and leaves the original untouched. Why: the song model has no per-line language yet (group 5). The numbered-line protocol realigns models that wander; a wrong line count is refused.
12. **Spoken announcements use the system voice** (Windows System.Speech through PowerShell reading the words from stdin so text cannot become script; espeak-ng on Linux). Music dips to a quarter while speaking and is restored only if nobody changed it meanwhile. Not taken: scheduled announcement loops with a gong (group 14 and 15), Piper or sherpa voices (a model download plus a runtime).
13. **Light by construction.** No thread, socket or memory unless listening; audio is a bounded queue of 64 chunks, segments a bounded queue of 3 (the oldest is dropped), four failed recognitions in a row stop listening with a card that says what to do. The caption text is the only thing the engine stores.
14. The TypeScript `remoteAddress` mirrors Rust `is_local` for the settings warning only; Rust is the one that enforces.

## Not done and follow-ups

- Never run against a real microphone, a real whisper.cpp server or a real LLM: only unit and integration tests, as the brief requires. Expect to tune the voice detector (`segmenter.rs` constants) and the follower thresholds (`follow.rs`) on the church PC.
- Auto-download of the whisper.cpp server program; sherpa-onnx or whisper-rs as an in-process option.
- Settings changes made while listening apply the next time listening starts.
- Caption style and output choices; captions on the confidence screen, the OBS feed and phones (the `/feed/v1` feed is untouched).
- A spoken-announcement schedule, gong and a hotkey for "read this slide" (the button is in Settings, Speech and AI; the assistant can also `speak`).
- Spoken translation of captions (text-to-speech per language), interpreter mode, per-sermon verse context, saved logs and replayable diagnostics (research mentions them; none built).
- Speech and AI actions are not on the group 6 action list yet; when that lands, voice commands should map through it.
- Voice "read it in the NIV" translation switching and verse stepping by voice after a suggestion.

## How to test by hand on the church PC

1. Install whisper.cpp for Windows (a release with `whisper-server.exe`), then Settings, Speech and AI: download Base English, set the program path, set the address to `http://127.0.0.1:8178/v1/audio/transcriptions`.
2. Press "Test the microphone", say a sentence. It should come back in a few seconds. Watch CPU and RAM in Task Manager while listening (the 2200G should stay under about half a core with Base English).
3. Start listening, turn on captions, speak: the band appears on the projection, scrolls, fades after 6 s of quiet, hides with the Messages key, and keeps updating while Frozen.
4. Say "turn to John chapter 3 verse 16": a card "Heard John 3:16" appears; Open shows the Bible dialog with it picked.
5. Turn on voice commands; say "next slide", then "palto, black screen". Say "the next verse says that we should clear our hearts": nothing happens.
6. Put a song on air, turn on following, sing or play a recording: the next slide follows after about four words. Move a slide by hand mid-song: the follower accepts it.
7. Stop the recogniser mid-service (kill the server): after a few failures a red card says listening is off and where to go; the operator controls keep working.
8. Assistant (Ctrl+J): `/black`, `/timer 5`, `/verse John 3:16`. With Ollama running and an AI address set, ask "go to the offering".
9. Looks, new look, "Design with AI". Library, select a song, Translate… (needs a LibreTranslate address or an AI model).
10. Read aloud: Settings, Speech and AI, Speak; with music playing the music should dip.
11. Set an online address without ticking the box: everything refuses with a card telling you to allow it.

## Merge notes

- Base `main`. New files mostly; shared files touched: `desktop/Cargo.toml` and `Cargo.lock` (new member), `protocol/src/commands.rs` and `program.rs` (one variant, one optional field), `core_engine/src/engine/commands.rs`, `render_engine/src/scene/mod.rs` and `main_scene/{mod,renderer}.rs` (a `band` field), `app/src/output/scene/{projection,feed}.rs`, `app/src/main.rs`, `commands/mod.rs`, `startup/mod.rs`, `shutdown.rs`, `bible/src/{lib,reference}.rs` (two functions made public), `app/Cargo.toml`.
- Frontend: `SettingsScreen.tsx` (a tab), `Toasts.tsx` (props), `App.tsx`, `useDialogs.ts`, `Dialogs.tsx`, `useShortcuts.ts` (Ctrl+J), `RundownColumn.tsx` and `ServiceMenu.tsx` (one menu entry), `BibleDialog.tsx` (initial query), `LookEditor.tsx`, `Inspector.tsx` and `LibraryScreen.tsx`, `styles/index.css` (two imports), `protocol.fixtures.ts` (regenerated).
- Likely conflicts: groups 6 (action list, `input/mod.rs` callers), 14 (audience messages and the caption band in `main_scene`), 1 and 2 (`MainScene`, outputs without a window), 22 (shortcuts, menus), 8 (strings), 5 (song model) and 10 (Library inspector).
