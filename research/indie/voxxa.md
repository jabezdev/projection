# Voxxa

Voxxa is a booth-PC companion that listens to the band, works out where the singers are in today's setlist and tells existing presentation software (ProPresenter, FreeShow, OpenLP, OpenSong, or anything that takes arrow keys) to change slides. It never projects lyrics itself. It is developed by `nategroks`, free under GPL-3.0-or-later (paid "Sunday Support" and setup are announced but not detailed), and targets Windows first, then macOS and Linux. The crate version is 0.1.0; the newest tag is `v0.1.0-rc.5` (2026-12-02), and no release is publicly visible (release candidates are unpublished drafts per the project's status file). Researched 2026-12-03 from a clone at `68d9826`.

## Development history

| When | Version | What landed |
|---|---|---|
| 2025-12-05 | — | First commit |
| 2026-04 | — | A Tauri voice-dictation app with local Whisper, CI and updater |
| 2026-05-26/28 | — | Rebuilt as a worship slide auto-advancer: presenter drivers, importers, smart blanking, stage window, HTTP API |
| 2026-10-24 | — | Strategy, research and architecture decision records (ADRs) |
| 2026-11 | — | Headless `voxxad`, `voxxa-eval` replay gate, repeat-aware position tracker, Simple mode, Call for help, WorshipTools Presenter keys, signed updater |
| 2026-11-23 | v0.1.0-rc.1 | First release candidate (draft) |
| 2026-11-27/28 | kit-v0.1.0 | Public multi-church setup kit |
| 2026-11-29/12-02 | rc.2–rc.5 | Release-build decoder speed fix, operator hotkeys, FreeShow driver v2 with read-back, interface overhaul slice |

The clone has 570 commits.

## Features (current version)

**Following**
- Silero VAD, local Whisper (a 5 s window decoded every 1 s) and fuzzy matching against the loaded setlist.
- Section-aware tracking of repeats and jumps; auto-blank on talk or silence and unblank when singing resumes.
- Manual next/previous and jump-to-song override.

**Presentation apps**
- Network drivers for ProPresenter 7.9+ and 6–7.8, FreeShow, OpenLP 2.x and OpenSong.
- Keystroke fallback for EasyWorship, MediaShout, WorshipTools Presenter and others.
- mDNS, port and (for WorshipTools) process discovery.

**Setlists**
- Native JSON, `.voxxa-set`, TXT, OpenLyrics, OpenSong, ChordPro, PPTX, PDF, `.pro7`, EasyWorship 6 database.
- Planning Center Services import and Hymnary.org public-domain lookup.

**Operator**
- Simple mode (mode switch, status light, Call for help), first-run guide with a 20-second test, Advanced panels.
- Worship-leader stage window, tray controls, global F13 Next / F14 Back / F15 Hold / F20 Stop following.
- Opt-in localhost HTTP API with bearer token for Stream Deck, Companion and pedals.

**Privacy and distribution**
- No account or telemetry; outbound-request counter; updates only when the operator asks.

**Not built yet:** "Songs + Scripture" mode (visible but disabled), sending the help bundle automatically, and most of the newer follower designs (below).

## Innovative ideas

### Built

**A "driver of other people's presenters", not a presenter.** Voxxa leaves rendering, licensing and the projected screen to the church's current software and only sends position changes (ADR-011). A church can add voice following without migrating its library. Previews are allowed only on operator-side screens.

**Position in a song, not next-line matching.** The setlist may label verse, chorus, bridge and tag sections, and an evidence accumulator weighs repeat-aware moves with dwell time and margin before issuing a `goto` rather than "advance" (ADR-009, ADR-016, `aligner/evidence/`). Repeated choruses are therefore first-class. The full graph-wide tracking in ADR-009 is still open.

**"Bad blank is better than wrong slide."** Silence and unmatched speech blank the output through a state machine, and starting or re-showing a song needs a stricter match score than advancing (`aligner/mod.rs`). Prayer and talk between or during songs are explicit test fixtures.

**Deterministic replay as a CI gate.** The GUI and the headless `voxxad` share one listening loop; every input is logged with its time, so `--replay` reproduces every action byte for byte (ADR-013). `voxxa-eval` scores precision, recall, latency, false advances and blank timing against operator-tapped truth, and CI fails on regressions (ADR-015).

**Capability tiers with verify-after-send.** Apps that can jump and report the current slide (Tier A) are treated differently from keys-only apps (Tier B), where a human minder stays at the keys (`kit/README.md`, ADR-032). The FreeShow driver re-reads the output after every move because FreeShow answers 204 even when nothing moved, marks position uncertain on mismatch, restricts which actions it may send, and by default can refuse an unprotected API.

**Defensive keystroke rules for a blind app.** For WorshipTools Presenter, keys go only when Presenter's own process is in front, and Voxxa never presses Right across a song boundary; it asks the operator to put the next song live (ADR-019). Hotkey-triggered keys wait for physical modifiers to be released so a held Shift cannot change the meaning.

**One-sentence status for volunteers.** Simple mode reduces the app to a switch and a traffic light whose sentence comes from a tested first-match table ("Hearing talking, not a song. The screen stays blank.") with runbook links when red (ADR-017, ADR-018).

**Reviewed support bundle.** Call for help shows every file before saving one zip to the Desktop, lets the volunteer leave out heard words, redacts secret-looking settings and sends nothing itself (ADR-018). Support is designed around church privacy rather than remote telemetry.

**Visible privacy proof.** Every outbound request increments a counter shown in the UI (`net_stats/mod.rs`), so "local" is something the operator can check. It is a self-reported count, not a firewall.

**Church setup as an agent-runnable kit.** `kit/` holds templates, checklists, numbered prompts and Claude Code skills for song intake, layouts, practice and review, with a strict split between the public repo and a private per-church folder (ADR-029). Agents work only with counts, labels and file names, never lyrics. Several referenced tools are not built yet.

**Shadow Sundays before autonomy.** The process is to listen and log without moving anything for at least two services, score them, and only then let Voxxa drive (kit README).

### Designed or lab-tested, not in the shipped source

These come from ADRs marked "Proposed"; treat them as intentions.

- **Arm on words, fire on onset:** Whisper words (1–3 s late) arm the next line, and the vocal-energy rise after a breath fires it. The author's lab reports median delay falling from 1.90 s to 0.18 s on one solo take, with little gain over a full band (ADR-030).
- **Parts-map follower:** a song is a map of parts and the planned order is only a hint, so the leader can return to any part (ADR-031).
- **Practice memory:** one JSON file per song, learned at rehearsal (order, pace, pauses, typical mishearings) (ADR-023).
- **Master layout and trigger engine:** app-independent graphics and spoken cue phrases ("let us pray") mapped through per-app binding profiles, suggest-first, with a weekly plan that can only make behaviour more cautious (ADR-024, ADR-025).
- **Re-anchoring on any app:** hash captured output frames to know which slide is really showing, with key hints and API read-back as other sources (ADR-036, draft).
- **Watchdog and health check** before volunteer use (ADR-034; the Hold and Stop hotkeys do exist).

## Tech stack

**Confirmed** (`Cargo.toml`, `package.json`, source)
- Rust 2021 and Tauri 2; plain JavaScript/CSS front end built with Vite.
- `cpal` audio, Silero VAD through ONNX Runtime (`voice_activity_detector`), `whisper-rs` 0.13.
- `tokio`, `reqwest` (rustls), `tokio-tungstenite`, `axum`, `enigo`, `mdns-sd`.
- `quick-xml`, `zip`, `pdf-extract`, bundled SQLite (`rusqlite`) for importers.
- Settings in webview `localStorage`; JSON files and JSONL session logs, no app database.
- NSIS/MSI, DMG, AppImage/deb targets; Flatpak, winget and SignPath packaging files; DCO contributions.

**Inferred**
- Development is heavily AI-assisted: `CLAUDE.md`, per-role decision logs and multi-lane AI review records are in `.10x/`.
- Real-world use is a single pilot church with limited live testing; the follow-accuracy figures come from synthetic fixtures and the founder's own takes, so reliability with a full band is unproven.
- The leftover Python prototype (`main.py`, `voxxa/`) predates the Rust app.

## Sources

- https://github.com/nategroks/voxxa
- https://github.com/nategroks/voxxa/blob/main/README.md
- https://github.com/nategroks/voxxa/blob/main/docs/INTEGRATIONS.md
- https://github.com/nategroks/voxxa/blob/main/docs/SETLIST_FORMATS.md
- https://github.com/nategroks/voxxa/blob/main/docs/quick-start.md
- https://github.com/nategroks/voxxa/tree/main/.10x/adrs
- https://github.com/nategroks/voxxa/blob/main/.10x/status.md
- https://github.com/nategroks/voxxa/blob/main/kit/README.md
- https://github.com/nategroks/voxxa/blob/main/src-tauri/Cargo.toml
