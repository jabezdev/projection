# Architecture

PALTO: a React control panel in Tauri; the projection and confidence screens are native wgpu windows with no webview. `core_engine` decides what is on air. One `media_engine` session decodes each video once for both screens and owns the only audio output. `render_engine` draws, `protocol` holds the wire types and the shared data model (`protocol::model`, mirrored in Convex), `persistence` is SQLite and resolves a service into what the engine plays, `bible` holds the Bibles and reads references, `network_server` is the remote and OSC.

The control panel (`desktop/crates/app/frontend/src`) is split by what the operator sees: `app/` wires the engine to the UI and owns which dialog is open, `columns/` holds the three operator columns (`rundown`, `lyrics`, `outputs`), `screens/` the full-window editors (library, song, item, presentation, settings), `modals/` the small dialogs, and `ui/` the shared controls. Code without UI lives in `api/`, `service/`, `song/`, `library/` and `output/`.

## Decisions

1. Native outputs only. If they fail, use a separate output process, never a webview.
2. One decoder per session, shared by both screens. One audio output mixes the on-air video and the music session, with a master gain.
3. The engine owns playback state. React is for editing and controls only.
4. Windows 10/11 on a Ryzen 3 2200G with a GTX 1050 Ti is the bar. Linux runs under XWayland.
5. Keep it light: bounded queues, redraw only on change, no per-frame JSON.
6. Offline-first: sync feeds the local library and never blocks a service.
7. Once released, Convex functions and the OBS feed only gain optional fields.
8. Sync pushes before it pulls. Edits go up as the same small operations as undo; an operation whose `before` no longer matches becomes a conflict, kept on the computer, never a block. Every Convex write takes the next number from one sync clock, so a pull never misses a late commit.
9. Fields that only mean something on one computer (capture sources, slide images, file paths) stay in `device_binding` and never sync. Media files match by SHA-256.
10. Templates are a list of parts; a service made from one is plain items with a section per part, so changing a template never changes planned services.
11. A Bible passage is stored as a reference and translation ids, never as text, so licensed Bibles never leave the computer that imported them. Bibles are gzipped TSV, loaded on first use; the two bundled ones are compiled in.
12. Slides are fitted when the service resolves: text that would not fit at 70 % of the set size splits into more slides, measured with the projection's fonts at 16:9. The renderer still shrinks anything that overflows.
13. Every dialog goes through `ui/modal/Modal` (backdrop, Escape, focus trap). Each feature folder owns its CSS file; `styles/index.css` imports them once, in an order where no two equally specific rules compete.
14. Clears and freeze are engine state (`ProgramState.cleared`, `frozen`). Building a scene drops the cleared layers, and the scene feed keeps the last pictures while frozen. Media cued during a freeze waits, suspended, until it ends.
15. Music is its own layer. Audio items never go on air: cueing one plays it as music, which keeps playing under whatever comes next until it is stopped, faded or cleared (F4). Next and Previous skip audio items.
16. A Bible passage can pick a Bible look: named text-style changes over the base projection style (`OutputConfig.bibleLooks`), kept apart from song looks. The projection and the slide fitter both apply it, so splits match what is shown.
17. Song lyrics stay plain text in `Section.lyrics`; chords (`chords`), per-line language tags (`lineLanguages`), and stage notes (`notes`, `slideNotes`) live in optional companion fields. Chords and notes never appear on audience projection or the OBS feed; editors parse and format inline `[G]`, `>` and `//` markers so existing search and older clients stay clean.
18. Chords are stored as written, in the song's key. Every view derives its letters from that: the service key (`SongItem.key`) transposes, a capo turns them into shapes, Nashville numbers drop the key. Rust (`protocol::model::chord_plan`) is the reference; the desktop, web and phone-page copies are pinned to it by `desktop/fixtures/chord-math.json`. Per-device transposition lives only on the device and never changes the service.
