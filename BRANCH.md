# Group 6: One list of actions

Status: done. Cloud remote is built but has only been tested against the Convex test backend, not a deployed one. Branch `group-06-actions`, base `main`.

## Goal

Every input maps to one named action list, and the API sends state, not toggles. Keys, clickers, USB pedals, MIDI, Stream Deck and OSC moved onto it; then a REST API, a command line, macros, an action log, a command palette, MCP, and roles and security for phones and tokens.

## Features covered

| Feature | State |
|---|---|
| [Custom keyboard shortcuts](research/features/custom-shortcuts.md) | built: rebindable per action, conflict message, reserved keys refused (Ctrl+K, Ctrl+B, Tab, F12), state choice (switch, turn on, turn off) per binding |
| [Clicker support](research/features/clicker-support.md) | built: clickers are keys (Page Up/Down, B, period); 80 ms debounce on devices; long-press layers and a clicker profile per model skipped |
| [HID devices](research/features/hid-devices.md) | partial: raw reports from pedals and button boxes (off until enabled); untested on hardware; global hotkeys and F13 to F20 skipped |
| [REST API](research/features/rest-api.md) | built: `/api/v1` state, actions, log, run by POST, run by GET with a token; no WebSocket subscribe beyond the existing `/ws` |
| [CLI](research/features/cli.md) | built: the app executable doubles as `palto` (state, actions, log, any action, mcp) |
| [Scripting, macros and triggers](research/features/scripting-macros.md) | partial: macros of actions and waits, run by key or MIDI or API, "when PALTO starts"; triggers on slides and items and conditions skipped |
| [Action log](research/features/action-log.md) | built: 750 events with source, result and reason, export to a file; in memory only |
| [Command palette](research/features/command-palette.md) | built into Ctrl+K quick search: actions beside songs and media, `>` for commands only |
| [MCP and AI agents](research/features/mcp-ai-agents.md) | built: `palto mcp` over stdio, view-only unless `--allow`, 120 calls a minute; OAuth and a remote MCP endpoint skipped |
| [Remote roles](research/features/remote-roles.md) | built: operator, presenter, viewer per paired phone and per token, changeable later |
| [Remote security](research/features/remote-security.md) | built: roles, per-token hashes (already), lockout after 5 wrong tokens for 15 minutes, request rate limit per address, local-only commands, no GET side effects without a token; HTTPS and approval per action skipped |
| [Cloud remote](research/features/cloud-remote.md) | partial: team members press Next, Back, Black and Logo on the web "Now showing" page; the church computer picks the commands up during a live service when it is switched on in Settings, Cloud sync; tested only with the Convex test backend; no live video or slide editing from the cloud |
| [MIDI](research/features/midi.md) | built earlier, now on the action list; MIDI out and faders skipped |
| [OSC](research/features/osc.md) | built: `/palto/<action>`, `/on` and `/off` set states, values fill parameters; feedback port skipped |
| [Stream Deck](research/features/stream-deck.md) | built earlier on the action list; Companion works through the REST GET links or OSC; key images and a Companion module skipped |

## What was built

**Actions (`protocol/src/action/`).** `Action` is an enum with 34 named actions. `info()` gives each its id, label, group, access level (view, navigate, operate), whether it has a state and its parameters; `catalog()` lists them, and the TypeScript fixtures carry the list. `commands(snapshot)` turns an action into engine commands: `black {on:true}` sends nothing if the screen is already black. `from_parts(name, args)` reads an OSC address, a CLI line or a GET link (`black/on`, `timer_start 300`). `StateDigest` is the small "what is on screen" answer. `Role`, `Access` and `Origin` carry who is asking. `access_of_command` says what each raw engine command needs; the file and library commands need to be local.

**Bindings (`protocol/src/input.rs`).** `InputBinding` is now the trigger plus the action, flattened (`"action":"black","on":true`). Version 3 files load unchanged (`clear` still reads as `clear_slide`). New trigger `hid`.

**Dispatcher (`app/src/actions/`).** One `Dispatcher` checks the role, resolves, sends and logs. It is also the `network_server::Host`, so phones, REST and OSC all go through it. `macros.rs` runs macros on their own thread (4 at a time, stop all, no macro inside a macro, 50 steps, 10 minute waits). `log.rs` is the ring of 750.

**Inputs (`app/src/input/`).** `triggered` debounces, learns or runs the bound action. `hid.rs` reads non-keyboard HID devices when enabled; it shares one HID handle with the Stream Deck reader (`hidapi.rs`) because the library allows one at a time.

**Network (`network_server/src/`).** `api.rs` is REST, `guard.rs` the per-address limit and lockout, `pairing.rs` gained roles and `create_token`. WebSocket commands from phones now go through the role check (before, any paired phone could send any engine command, including saving services). The phone page hides the controls its role cannot use (`/api/check` returns `role`).

**CLI and MCP (`app/src/cli/`).** Any argument on the command line runs the CLI instead of the window. It reads the port from `app-config.json`, and needs no token on this computer. `mcp.rs` is a small JSON-RPC server: tools `palto_state`, `palto_log` and one per action up to the chosen level.

**Cloud remote (`web/backend/convex/remote.ts`, `app/src/sync/remote.rs`).** Additive Convex only: a `remoteCommands` table, a `remote` permission (admin, operator and leader), `remote:send` (a team member), `remote:allowed`, and `remote:take` (the paired church computer). Admins and operators become operator-role commands, leaders presenter-role. `take` hands over at most 20, deletes them and drops anything older than 10 seconds, so a command is never run late. The sync loop calls `take` once a second only while the setting is on and this computer holds the live service; commands go through the same dispatcher, with source "cloud NAME", so they are role-checked and in the action log. The setting is off by default.

**Interface.** Settings, Controls: the action list is built from the catalog (with a "Switch / Turn on / Turn off" select on state actions and a row per macro), the Devices box gained the USB switch, and two boxes were added under it: Macros and Action log. Settings, Cloud sync: one checkbox for the cloud remote. Web "Now showing": a row of buttons above the text for people who may use it. Settings, Remote: a role select before pairing and in the devices list, and a "Scripts, Companion and AI assistants" box for tokens; the OSC help text lists the new addresses. Ctrl+K quick search lists actions below songs and media. No existing screen, strip or layout was moved or restyled.

## Decisions and assumptions

- **Actions are an enum, not strings with params.** Compile-checked resolution and one serde shape for bindings, REST, macros and MCP. Alternative: a loose name plus JSON map, rejected because every consumer would re-validate.
- **`on` is optional; absent means switch.** Hardware buttons have no state to send, and old binding files mean switch. REST, MCP and the CLI document the state forms first. Alternative: separate `black_on` and `black_off` actions, rejected as a longer list.
- **Setting a state compares against the engine snapshot, then sends the existing toggle command.** Engine commands stay as they were (released wire). Race: two setters at the same instant can both see the old state.
- **Loopback programs without a token are operators; a browser never is.** A request with a non-local `Origin`, or a POST that is not `application/json`, is refused, and GET links that act need a token. Same trust the WebSocket already used. Alternative: always require a token, rejected because the CLI would need setup.
- **Roles are three: operator, presenter, viewer.** Presenter moves through the service and runs media transport (a preacher or worship leader with a phone); viewer only watches. Old paired devices stay operators.
- **Raw `SetBackground`, `SetActiveText`, music by file path and service or theme edits are local-only.** A paired phone could send them before; none of the phone page's buttons do.
- **The CLI is the app executable.** No second binary to bundle in the Windows installer. On Windows it attaches to the parent console (`AttachConsole`). Cost: a few milliseconds before the window code starts, and `PALTO.exe` with any argument never opens a window.
- **MCP defaults to view only.** A wrong assistant call must not blank a live screen; the person who sets it up opts in with `--allow`. A token on `--token` gives server-side enforcement; `--allow` only filters the tool list.
- **HID is opt-in and reads by report, not by button.** Opening devices the user did not choose can clash with other software; a press is "the report changed to something not idle", so any pedal works without a device database. Keyboard and mouse collections are never opened.
- **The log lives in memory.** It is for the service in progress; export writes a file. Persisting every press would add disk writes on the church PC.
- **The cloud remote is off by default and only runs while this computer holds a live service.** Control from outside the building should be a choice. The server also needs the sender to be a team member with the `remote` permission; singers and librarians cannot send.
- **Cloud commands expire after 10 seconds.** A phone with a bad connection must not replay a Next press a minute later.
- **Command palette is the existing Ctrl+K.** One box instead of two; `>` limits it to commands.

## Not done and follow-ups

- **Cloud remote on a real deployment.** Needs the web app and Convex production deployed (ROADMAP "Cloud sync for real"), then a phone on mobile data. More buttons on the web page (media, stage timer) are one line each in `NowShowing.tsx`.
- Global (unfocused) hotkeys and F13 to F20; clicker long-press layers.
- Triggers on slides and items, conditions in macros, a visual macro timeline.
- OSC feedback and a Companion module; Stream Deck key images; MIDI out and faders.
- HTTPS for the phone page, approval per action, token expiry, per-device action allowlists.
- OAuth for MCP and a remote MCP endpoint.
- The log is not kept across restarts.

## How to test by hand on the church PC

1. Settings, Controls: bind a clicker's buttons (Add, then press the button). Set Black to "Turn on" on one key and "Turn off" on another: pressing "on" twice must leave the screen black.
2. Plug in a foot pedal that does not act as a keyboard, turn on "Read buttons from USB pedals", bind it. Unplug and replug it.
3. Make a macro "Start": Black on, wait 2 seconds, Logo on. Bind it to a key and set "When PALTO starts" on a second one; restart PALTO.
4. Settings, Remote: allow the network, pair a phone as Presenter. The phone should show Next and Back but no Black or Stage. Change it to Viewer from the devices list: controls disappear after reconnecting.
5. Make an operator token, then from another computer: `curl -H "Authorization: Bearer TOKEN" http://PC:8080/api/v1/state`, and `curl -X POST -H "Content-Type: application/json" -d '{"action":"black","on":true}' http://PC:8080/api/v1/actions`. Six wrong tokens in a minute lock that computer out for 15 minutes.
6. In a terminal on the PC: `PALTO.exe state`, `PALTO.exe black on`, `PALTO.exe log 10`.
7. Companion or Stream Deck "Website" button: `http://PC:8080/api/v1/do/black?on=true&token=TOKEN`.
8. Ctrl+K, type `black`: "Black: turn on" runs without a service loaded. Type `>` for the full list.
9. Add `PALTO.exe mcp` as an MCP server in an assistant; it can read the state and log only. Add `--allow navigate` and it can press Next.
10. Settings, Controls, Action log: every press above should be listed with its source.

## Merge notes

Base `main` at 0.5.0. Files other groups are likely to touch: `protocol/src/input.rs` and `lib.rs` (the `InputAction` type is gone, replaced by `Action`), `network_server/src/lib.rs` and `client.rs` (the `CommandSink` and snapshot closures became one `Host` trait), `app/src/startup/mod.rs` and `remote_server.rs`, `app/src/commands/mod.rs` (handler list), `app/src/main.rs` (CLI check at the top of `main`), `ControlsSettings.tsx`, `RemoteSettings.tsx`, `QuickSearch.tsx`, `protocol.fixtures.ts` (regenerate with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`). `AppConfig` gained `hid_enabled` and `cloud_remote`; Convex gained the `remoteCommands` table, the `remote` permission and `remote.ts` (and `_generated/api.d.ts` lists the new module by hand, so run `convex codegen` after merging if another group added modules too); `Device` in `remote-devices.json` gained `role`; `input-bindings.json` is now version 4; new files `macros.json`.
