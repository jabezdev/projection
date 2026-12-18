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
17. Live sources are one layer. Screens, windows, cameras, NDI, phones and web pages are all `CaptureSource` kinds started by `capture::Captures`, each writing BGRA frames into a `FrameSlot`. A source runs only while its item is cued, and stays warm for 3 seconds after it leaves. Web pages render in a hidden window of the app's own webview and are captured like any window; there is no CEF.
18. Phones and laptops send video as JPEG frames over a separate local HTTPS page with the app's own certificate. It is off until the operator turns it on, and every link carries a random key made at launch. There is no WebRTC.
19. Slides and documents come in three ways. As pictures: PowerPoint, Word or LibreOffice (whichever is installed) saves a PDF, and the PDF pages become picture slides, the same path as an imported PDF. As text: `.pptx` and `.docx` are read directly with no office program, into a plain text item. Driven: a PowerPoint file is a `slideshow` live source; PowerPoint runs the show in a window of its own that is captured like any other window, so the show reaches both screens, fades and layers without a fullscreen window fighting the outputs.
