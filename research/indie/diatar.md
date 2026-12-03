# Diatár

Diatár is a free church hymn and liturgy projection system from Hungary. It was written by Rieth József for their own parish in Budapest-Mátyásföld, where it has run since Christmas 2005; Vörös László is credited with much of the 2026 rewrite, with several other contributors. It comes as two apps: **Diatár** (the operator or "sender") and **DiaVetítő** (the receiver on the projector machine). The 2026 Flutter line runs on Windows, Linux (Flatpak), web, Android and iOS, with DiaVetítő also on Android TV and tvOS; macOS is a build target, but no macOS download was found. The older Free Pascal desktop line (Windows, Linux, Raspberry Pi) is still downloadable. Free, GPLv3 (stated for the program; the Flutter repo showed no licence file on GitHub). Current Flutter version is **12.1.1 (build 159), 29 November 2026**; the legacy download page offers 13.1.3. The two lines number their versions separately.

The 12.1.1 announcement says no new features will be developed from now on, only bug fixes, with a "final" release planned for Christmas 2026.

## Development history

| When | Version | What landed |
|---|---|---|
| Dec 2005 | first use | Replaces slide-film hymn projection in one parish |
| Jun–Oct 2010 | 10.0–10.2 (legacy) | Audio on slides, 64-bit Linux, timed advance, two-computer mode, RS-232 projector control |
| Dec 2010 – Dec 2012 | 10.3–11.0 | Guitar chords, word-by-word highlight, several hymnals at once, built-in notation editor |
| Dec 2018 – Dec 2020 | 12.2–12.4 | Android app, multiple projectors, Raspberry Pi, notation on Android |
| Dec 2022 | 12.6 | Public hymn lists on the website, up to six projectors |
| Dec 2024 | 13.0 | Liturgy of the Hours, new Raspberry Pi build |
| Jan 2026 | 13.1 | Internet (MQTT) projection, beta |
| Jun–Jul 2026 | 10.0 (Flutter) | AI-assisted rewrite, one codebase, app stores, web apps |
| Aug 2026 | 10.4–10.5 | External commands on events, audio download and playback, offline speech models |
| Sep 2026 | 11.0–11.1 | Images embedded in `.dia`, PIC serial panel, tvOS receiver, camera view, Wake-on-LAN |
| Oct 2026 | 11.3–12.0 | Chord styles, Aretino chant interface, USB sync in the editor, notation editor button, iOS file handling |
| Nov 2026 | 12.1.1 | Notation rendering rewritten, automatic reconnect, diagnostics log |

## Features (current version)

**Library and content**
- Downloadable hymn books (DTX), score and chord image packs and music (DTZ), with update checks
- Accent-, punctuation- and case-insensitive search across books
- Daily Liturgy of the Hours, daily readings ("Napi lelki batyu"), Bible verses from szentiras.eu (personal API key)
- Custom text slides with bold/italic/underline/strike, chords and inline notation; image slides; separators

**Song order**
- 1–20 song orders loaded in parallel, hotkey assignment, autosave, `.dia` (INI) import/export
- Jumps and repeat counters, skipped slides, two verses merged onto one slide, per-slide colours, font and margins
- Summary slide listing the order's song titles; date-based automatic loading (documented for the legacy app)

**Projection**
- Desktop projector window, TCP to LAN receivers, MQTT over the internet; web receiver by URL or QR
- Auto-fit text, margins, alignment, background image modes, transitions, blank-screen colour and opacity
- Choir mode, word-by-word highlight, notation and chord toggles and scaling, inverted-colour score
- Live subtitles from offline speech recognition

**Control and hardware**
- Remappable hotkeys that also work when the projector window has focus
- Serial PIC button panel with LEDs, projector on/off over RS-232, receiver shutdown, Wake-on-LAN
- External commands on app start/exit and projection on/off
- Camera view from the receiver back to the operator

**Admin**
- ZIP backup/restore, USB-stick sync of song orders, encrypted credential storage, opt-in diagnostics log
- README also lists Google Cast; no Cast implementation was found in a quick source search

## Innovative ideas

**Sender/receiver split over a tiny, documented slide protocol.** The operator app and the projector app are separate programs. Packets have a 12-byte header and typed records: state, screen size, picture, background, text, ask-size, idle, and now camera. The format dates from the original Pascal app and is documented in [`kommunikacio.md`](https://github.com/diatar-eu/diatar-lazarus/blob/main/kommunikacio.md); new fields are appended so old receivers keep working. Text slides are laid out on the receiver, so each screen wraps for its own size.

**Two-way screen-size handshake for a faithful preview.** The receiver reports its resolution (and whether choir mode is set locally) back to the sender. The sender then breaks lines in its preview the same way the projector will. The protocol document notes this matters less now that there can be several outputs.

**Remote machine lifecycle inside the protocol.** The state record carries an end-of-show code: stop the receiver, shut down the projector PC, or switch the projector on or off over its RS-232 line. Combined with Wake-on-LAN (11.1), the operator can start and shut down an unattended projector computer from their seat.

**Internet projection as a public, per-parish broadcast.** The sender publishes `state`, `blank` and `dia` topics under `Diatar/<user>/<channel>/` on an MQTT broker. Any number of receivers can follow, including a browser opened from `web.diatar.eu/diavetito/?mqtt=NAME` or a QR code, so people can follow slides on their phones. Accounts have a self-service [API](https://github.com/diatar-eu/api), the receiver only accepts registered names, and a heartbeat supervisor rebuilds dead connections.

**Camera back-channel for the organist ("Kántorszem").** The webcam on the receiver machine streams to the operator's app over WebRTC, with signalling carried in the existing projection connection. The release notes give the reason: from many organ lofts the sanctuary cannot be seen, so the cantor cannot tell when to start or stop.

**Live subtitles with fully offline speech recognition.** The sender transcribes a chosen microphone using sherpa-onnx models (Nemotron streaming at several latencies, Qwen3 ASR, Whisper), with VAD for non-streaming ones. The last four finished phrases plus the partial one are sent as an ordinary text slide titled "Felirat", so every receiver, old ones included, shows captions without changes.

**Musical notation as text that reflows.** Scores are compact `\K` codes embedded in the lyric line, tied to the syllable that follows, with `\G` for chords. The receiver draws and wraps them itself, repeating clef and key signature after each line break, so notation is not a fixed picture. The editor treats a note mark and its syllable as one unit and offers separate note and text cursors, touch selection handles and undo.

**Gregorian chant rendered on the display side.** A verse starting `\?A` holds [Aretino](https://github.com/aretino-chant/aretino-chant) source. The project runs the upstream JavaScript renderer on each platform (QuickJS, JavaScriptCore or the browser), injects Flutter's text measurements so all screens agree, draws the SVG to a canvas and caches it. See `plans/aretino-projection-v1.md`; the plan was marked "proposed", but renderer code and tests are in `diatar_common`, so treat shipped status as partly verified.

**The song order is a small program.** `.dia` entries can be `goto` jumps to named separators with a repeat count, skipped slides, paired verses on one slide, and slides with sound that advance automatically or after a set delay. DTZ files can attach audio and per-verse timings to book content, so a song can run itself.

**Several live song orders with an eviction rule.** Up to 20 orders stay loaded; when the limit is reached, the least recently edited or projected one is dropped, and those bound to a hotkey are protected. This suits a parish switching between Mass, devotion and special orders.

**Liturgical calendar content generated into slides.** The app fetches the day's Liturgy of the Hours (breviar.sk, with yearly ZIPs for offline use) or daily readings and converts them to slides. Readings are chunked by a words-per-slide setting that prefers sentence, clause and quotation boundaries (`text_chunking.dart`).

**Choir mode.** The first line of the next slide is printed below a rule at the bottom of the current one, and it can be set per receiver. The singers' screen can therefore differ from the sender's setting ([tutorial](https://diatar.eu/tutors/korusmod/t1.html)).

**Word-by-word karaoke by hand.** Arrow keys move a highlighted-word index that travels in the state record, so a cantor can lead the congregation through unfamiliar text on every screen at once.

**Physical church control panels and event hooks.** An 8-button, 2-LED serial PIC panel can be mapped to projection, verse and song stepping; the legacy app also supported a parallel-port remote. Events can run shell commands on desktop, Android intents or broadcasts, or iOS deep links, which links projection to lights or other gear without a plugin system.

**Safe defaults on failure.** Since 11.3, losing the LAN connection blanks the receiver instead of leaving the last slide up, and reconnecting resends the current slide. The diagnostics log is opt-in, capped at 1 MiB, excludes names, addresses, topics and slide content, and is never uploaded automatically.

**Pen-drive sync built in.** A contributor's separate tool, DiaSync, was merged into the song-order editor: mirror mode and dry run for carrying orders between machines via USB. It targets cantors who prepare at home and play on several church computers.

## Tech stack

**Confirmed**
- Flutter/Dart monorepo [`diatar-flutter`](https://github.com/diatar-eu/diatar-flutter): `Diatar/` (about 46k lines per `CLAUDE.md`), `DiaVetito/`, shared `packages/diatar_common` (parser, protocol, painter) and `packages/diatar_speech`
- `mqtt_client`, `flutter_webrtc` (patched), `desktop_multi_window`, `window_manager`, `audioplayers`, sherpa-onnx, `qr_flutter`, `cryptography` (AES-256-GCM), `flutter_secure_storage`, flutter-tvos
- Flatpak and Windows installer packaging; MkDocs user docs; Hungarian-first ARB localisation with a CI parity check
- C# MQTT account API with Docker Compose and Mosquitto-style dynsec ([`api`](https://github.com/diatar-eu/api))
- Legacy: Free Pascal/Lazarus [`diatar-lazarus`](https://github.com/diatar-eu/diatar-lazarus) (GPL-3.0, lNet); old Java Android app archived July 2026
- AI-assisted development: stated in the news page; `AGENTS.md` and `CLAUDE.md` are in the repo

**Inferred**
- The MQTT broker is Mosquitto (from the dynsec references)
- Large UI and controller files (about 4–6k lines each) make changes harder; the contributor guide asks not to add to them
- Transposition has an engine and storage but no UI (`HIDDEN.md`), so it is not a usable feature yet

## Sources

- https://diatar.eu
- https://diatar.eu/?page=miisez
- https://diatar.eu/?page=ujdonsagok
- https://diatar.eu/?page=letoltesek
- https://diatar.eu/?page=tutorials
- https://web.diatar.eu/docs/
- https://github.com/diatar-eu
- https://github.com/diatar-eu/diatar-flutter (README, `docs/`, `plans/`, `HIDDEN.md`, `CLAUDE.md`, `release-notes/`, source; HEAD of 2026-12-02)
- https://github.com/diatar-eu/diatar-lazarus (`kommunikacio.md`, `fileformats.txt`, releases)
- https://github.com/diatar-eu/diatar-android
- https://github.com/diatar-eu/api

Dates before 2018 come from a summarised reading of the news archive and were not checked line by line. Nothing was built or run.
