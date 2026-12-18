# Group 19: presentations

Status: done. Everything builds and its logic is covered by tests. The PowerPoint and Word automation (PowerShell scripts that talk to Office) could not run here (no Windows, no Office), so it is untested; LibreOffice conversion, the text readers, the slide show protocol and the capture wiring were run for real or against fakes.

Base: `group-03-live-sources` at 6ab453f. Branch: `group-19-presentations`.

## Goal

Get a church's slides into a service without anyone fighting software on Sunday: PowerPoint decks and Word documents as pictures or text, PowerPoint itself driving a live show, Google Slides decks pulled in as pictures, and Canva through the live web source group 3 added.

## Features covered

| Feature | State | Notes |
|---|---|---|
| [powerpoint-images](research/features/powerpoint-images.md) | built | PowerPoint (COM), else LibreOffice, saves a PDF; the existing PDF page renderer makes the slide pictures. Speaker notes come along. Animations are lost, as in every product that does this. |
| [powerpoint-native](research/features/powerpoint-native.md) | partial | `.pptx` text and speaker notes are read directly, no office program needed, into a text item. No shapes, pictures, builds or transitions (no native renderer). |
| [powerpoint-control](research/features/powerpoint-control.md) | built, untested on Windows | A `slideshow` live source: PowerPoint plays the show in a window that PALTO captures. First, Previous, Next, Last, slide counter, hidden slides skipped. |
| [word-documents](research/features/word-documents.md) | built | `.docx` text into text slides (headings, blank lines and page breaks start a slide), or any Word/Writer file as pictures through Word or LibreOffice. |
| [pdf](research/features/pdf.md) | already built, now fed | Already imported through pdf.js. Group 19 sends every converted file and every Google Slides export through it. |
| [google-slides-canva](research/features/google-slides-canva.md) | built (Slides), by design (Canva) | Slides decks shared by link are downloaded as a PDF while preparing (offline at service time). Canva stays a live web page (group 3); for offline use, download the design as a PDF and import it. No sign-in or picker. |

## What was built

New crate `desktop/crates/office` (no UI, no Tauri, 19 tests)
- `pptx.rs`, `docx.rs`, `package.rs`, `xml.rs`: read the zip and XML. Slide order from `presentation.xml`, titles first, footers and slide numbers skipped, hidden slides skipped, notes per visible slide.
- `engine.rs`, `process.rs`: find PowerPoint, Word (registry) and LibreOffice (PATH, Program Files), pick the order for a file type, convert to PDF with a 4 minute limit, fall back to the next program if one fails.
- `scripts/*.ps1` and `scripts.rs`: embedded PowerShell for PowerPoint and Word PDF export and for the slide show host.
- `show.rs`: the slide show child process, spoken to in one short line per command, answered with one JSON line.
- `google.rs`: deck address to export address, deck name from the download header.

App (`desktop/crates/app/src`)
- `capture/slideshow/`: the `Input` for `CaptureKind::Slideshow`, a `Host` and `Deck` trait pair so the logic is tested with fakes, and the commands `choose_slideshow`, `slideshow_step`, `slideshow_state`.
- `capture/own_window.rs`: the "wait for our window, then capture it" loop, moved out of `capture/web/` so both use it. Web behaviour is unchanged.
- `commands/office.rs`: `choose_office_document` (convert to PDF, hand it to the existing `read_chosen_pdf`), `import_document_text`, `import_google_slides`.
- `system/check/live.rs`: one line in System check saying which office programs were found.
- Protocol: `CaptureKind::Slideshow`.

Control window (`desktop/crates/app/frontend/src`), nothing moved
- Presentation editor: two buttons next to Import PDF (`screens/presentation/OfficeImport.tsx`): "Import PowerPoint or Word…" and "Google Slides link…" (an address field in the same strip).
- Text item editor: "Fill from a PowerPoint or Word file…".
- Insert picker: a "PowerPoint show…" tile in the Live list; the slides button now reads "Slides from PDF, PowerPoint or images…".
- Item editor, capture item: "PowerPoint show" in the Kind of source menu (`kinds/live/SlideshowFields.tsx`).
- Stream card: a Slide show controls strip (`SlideshowControls.tsx`) like the web page one.
- `api/presentations.ts` holds all the new calls.

## Decisions and assumptions

1. **Pictures go through a PDF.** Every office file becomes a PDF, then the existing page renderer. One rendering path, and PowerPoint, Word and LibreOffice all export PDF well. Alternative: export PNGs from PowerPoint (a second path, no benefit).
2. **Order of programs.** Microsoft formats prefer PowerPoint or Word (best fidelity), open formats prefer LibreOffice, and a failure falls to the other program. No bundled converter: LibreOffice is 300 MB and Windows churches usually have Office. With nothing installed the error says to install LibreOffice, import text, or export a PDF.
3. **Native import is text only.** A shape renderer (what Slovo and ProPresenter did) is months of work and drifts from PowerPoint. Text with notes covers lyrics decks and announcements, the cases where editing matters. Alternative: the picture import for everything else.
4. **A driven show is a live source, not a fullscreen PowerPoint window.** PowerPoint runs the show windowed, without title bar or border, parked off screen (same trick as the web source), and the existing window capture feeds it to both screens. This avoids the window focus fights, always-on-top clashes and antivirus noise the research lists for "drive the installed PowerPoint", keeps it under fades, layers, logo and clear, and shows it on the confidence screen. Cost: the picture is a 1080p capture (30 frames per second), not PowerPoint's own output, and PowerPoint's windowed mode is not true kiosk. Alternative: fullscreen on the projector display (not taken; the output is a native window of ours).
5. **Manual advance only.** The script turns off slide timings so only the operator moves slides. Alternative: respect timings (surprising on a live service).
6. **Hidden slides are skipped everywhere** (text import, notes numbering, the driven show, PDF export), so "Slide 3" means the third slide you can see.
7. **No sign-in for Google Slides.** The export address works when the deck is shared with anyone with the link. If Google answers with a sign-in page the error says to change sharing. Alternative: OAuth picker (needs a Google Cloud app, review and a secret; not worth it for a one-time import).
8. **Canva stays live.** Canva has no public export address. The live web source (group 3) already plays a shared design; the import form says to use a PDF download for offline.
9. **Speaker notes go into the item notes** (the existing team notes field), as `Slide N: text`, only when the item has none. Showing them live belongs to group 13 (stage screen).
10. **The slide show path is Windows only.** `slideshow` shows a problem line on other systems and when PowerPoint is not registered. LibreOffice Impress driving is not built.
11. **PowerShell, not a Rust COM crate.** The scripts are short, run in a child process that can be killed, and can be fixed on the church PC. PowerShell 5.1 ships with Windows 10 and 11. A COM crate would add a large dependency that nobody can test here.
12. **No new sync fields.** The Slideshow source (a file path) stays in `device_binding` with the other capture sources. PDF pages become device-bound slide pictures like every presentation.
13. **Docx slides.** A heading, a blank paragraph or a page break starts a new slide; lines in between stay together. Long slides are split by the existing slide fitter (decision 12).

## Not done and follow-ups

- Run the Windows hand tests below. The riskiest parts: PowerPoint accepting `Presentations.Open` with no window followed by a windowed `Run()`; the borderless, off screen window being captured; the window title match (`window:|<title>`; if it fails, the fallback is to match by program `POWERPNT.EXE`).
- A thumbnail grid and "go to slide N" for a driven show (the script already understands `goto N`; no UI yet).
- Operator hot keys (arrow keys) for stepping a driven show; today there are buttons in the card only.
- LibreOffice Impress as a driven show; Keynote on Mac.
- Embedded video and audio in a driven show play through PowerPoint's own audio, outside PALTO's mixer and master volume.
- A native `.ppt` or `.odp` text reader (they convert to pictures; text import needs `.pptx`).
- Keeping the pictures in step when a deck changes on disk ("Linked PowerPoint", theopenpresenter).
- Canva or Google Slides sign-in and pickers.

## How to test by hand on the church PC

1. Windows with PowerPoint: Presentation editor, "Import PowerPoint or Word…", pick a `.pptx` with speaker notes. Expect slide pictures in order, hidden slides missing, and the notes in the item. PowerPoint should not stay open or ask anything. Try with PowerPoint already open with another deck: that deck must stay open.
2. Same with a `.docx` (Word) and with neither installed but LibreOffice present. With nothing installed, check the message.
3. Text item editor, "Fill from a PowerPoint or Word file…": a `.pptx` and a `.docx`.
4. Google Slides: share a deck with anyone with the link, paste the address, check the pictures; try an unshared deck and a published-to-web address and read the messages.
5. Driven show: insert picker, Live, "PowerPoint show…", pick a deck with animations. Cue the item: the projection must show slide 1 within a few seconds and no PowerPoint window may be visible on any display. Next steps through builds, Previous goes back, the counter follows, closing PowerPoint's window turns the screen black with a reason. Cue another item and back within 3 seconds (kept), after 3 seconds (restarts). Check that PowerPoint exits afterwards and in Task Manager no `POWERPNT.EXE` stays if it was not open before.
6. Leave a show cued for 30 minutes on the 2200G and watch CPU.

## Merge notes

- Base `group-03-live-sources`, which is not on `main` yet. Merge group 3 first.
- This file replaces group 3's `BRANCH.md`; keep both when merging (rename one).
- Likely conflicts: `ARCHITECTURE.md` (decision 19 may collide with another group) and `ROADMAP.md` (group 19 line); `desktop/Cargo.toml` (workspace member) and `crates/app/Cargo.toml` (`office`); `protocol/src/library.rs` (`CaptureKind`); `capture/mod.rs` (`inputs()`), `capture/web/mod.rs`, `commands/mod.rs`; `ui` files `CaptureSettings.tsx`, `CaptureCard.tsx`, `MiniLibrary.tsx`, `PresentationEditor.tsx`, `TextItemEditor.tsx`, `ServiceItemEditor.tsx`, `library/liveSources.ts`, `api/models.ts`.
- Any code that matches on `CaptureKind` exhaustively needs a `Slideshow` arm; the TypeScript `Record<CaptureKind, …>` maps in `liveSources.ts` already have it.
