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
17. Outputs are a configurable list of up to 8 native wgpu windows (`outputs.json`, keeping permanent Projection and Confidence), each with role, look override, layer visibility, max lines, safe inset, mirror, shape/edge mask and optional video-wall edge-blended tile. Slides fit per output at its actual canvas size and aspect rather than once at 16:9; lower-third and overlays join the cleared layer set; single-monitor outputs fall back to a window so they never cover the operator; display hotplug pauses and restores disconnected live outputs without hijacking other screens.
18. An output may have no window: a feed (`OutputDef.feed`) is drawn off-screen by `render_engine` at its own size and frame rate, only while something changes (one repeat a second while idle), and each frame goes to a bounded sink. Everything else hangs off that sink in the `feeds` crate: NDI (runtime loaded at run time), the web page and phone view (keyed per output, served by `network_server`), recording and the text file. A sink never blocks drawing and nothing waits for the network.
19. One list of actions. Every input (keys, clickers, MIDI, Stream Deck, USB pedals, OSC, REST, the command line, MCP, macros, phones, the command palette) names a `protocol::Action`. An action with a state takes `on` and sets it; leaving `on` out switches it, which only buttons do. The app's `Dispatcher` is the only place that checks the role, resolves the action against the engine snapshot and writes the action log.
20. Every phone and API token has a role: operator, presenter or viewer. Commands that reach files or the library (background, free text, music by path, saving services and themes) are local-only. Programs on this computer need no token, but a browser page never counts as one; running an action with a GET link needs a token.
