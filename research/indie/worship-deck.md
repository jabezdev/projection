# WorshipDeck (worship-deck)

WorshipDeck turns a church's written order of service into slides: a browser congregation screen, an operator console, a phone remote and an offline PowerPoint deck. It is built by Wira Delta Indonesia (`wiradeltaid`) and is aimed at liturgical and Seventh-day Adventist congregations. It is free and MIT-licensed; the website mentions optional tips. The recommended install is a self-hosted server (Linux or Windows) used from a browser, with an experimental, unsigned Windows 10/11 desktop installer. The current release is v0.2.0 (2026-10-14).

The public repository was created 2026-07-27 and had 1,030 commits, 3 stars and 4 forks when checked (last push 2026-10-29). It started from a clean initial commit: the private single-church original held real member data and was deliberately left out. The website and README download links still pointed at 0.1.x builds when checked.

## Development history

| When | Version | What landed |
|---|---|---|
| Before 2026-07 | private | Built for a single congregation. |
| 2026-07-27 | initial public commit | Clean public lineage with synthetic data. |
| 2026-09-28 | v0.1.0 | Rundown parser, SDA Hymnal and KJV, canvas layout editor, PPTX export with embedded fonts, dual screen, phone remote, offline fallback, emergency designer, experimental sync, Windows installer. |
| 2026-10-01 | v0.1.1 | Indonesian installer, image embedding fixes in PPTX; direct OneDrive OAuth sync abandoned. |
| 2026-10-05 | v0.1.2 | Display targeting, whole-chapter scripture with pagination, fades, session recovery, HDMI capture for guest speakers. |
| 2026-10-14 | v0.2.0 | In-console audio/video player, offline media, video on the congregation screen, QR pairing for the remote, Host/Origin guards. |
| After v0.2.0 | unreleased | "FOH cloud workplace" pairing and delta sync client (SPEC-123); secret-scan and CI housekeeping. |

## Features (current version)

**Planning**
- Paste a rundown; date, hymn numbers, scripture references and speaker names are extracted. Unrecognised lines are shown.
- Administrator-defined service form, fields (with their own extraction regexes) and groupings.
- Song sets, announcement sets and a shared background library. Lyrics edited in a service can be saved back to the song book.

**Content**
- Bundled SDA Hymnal (695 hymns) and KJV (31,102 verses), English only; other song books can be added as JSON.
- Canvas slide editor with undo/redo; layout import from `.pptx`.
- Bundled font families (docs say both 35 and 41) plus custom font upload.

**Live**
- Operator console with filmstrip, run sheet and slide grid; separate congregation window; blank with `B` and a 300 ms fade.
- Hide a slide for one run; slide transitions.
- On-demand scripture, as a full slide or an overlay, paginated by line budget.
- Audio/video playlist with shuffle and repeat; video can be projected.
- Guest speaker video from an HDMI capture card or USB camera (video only).
- Phone remote over LAN.

**Output and administration**
- 16:9 `.pptx` export with embedded fonts.
- English and Indonesian interface.
- Accounts with scrypt hashes, rate limiting and session revocation; factory reset.
- Experimental push/pull sync between two instances.

## Innovative ideas

### 1. The chat message is the input
The planner's WhatsApp-style rundown is the source document: it is parsed into a service, then a slide plan, then outputs. Unrecognised lines are surfaced, never silently dropped. This replaces building a playlist item by item.

### 2. The parser is configuration, not code
A stored `ParserProfile` holds prefix-stripping rules, date and section patterns, hymn patterns, book aliases, role patterns and label-to-song-slot mappings (`internal/parse/profile.go`). Administrators can also give each custom form field its own regex. A church can adapt intake to its own writing habits without a rebuild.

### 3. One slide plan, two delivery paths
The same plan drives the live browser screens and a standalone PowerPoint file. A visiting speaker's laptop or a failed server can still run the service. Canvas geometry is kept 1:1 with PPTX units (12192000 x 6858000 EMU), text wrapping imitates PowerPoint, fonts are embedded, and hidden slides are omitted from the export.

### 4. PowerPoint as a layout round trip
Existing decks can be imported to extract shape geometry, colours and layouts into the SQLite registry, including de-obfuscating embedded fonts (`internal/pptximport/font_extract.go`). Churches keep their established look and then edit it in the browser.

### 5. Layouts and liturgy are data
Slide layouts, form fields, groupings and announcement slots live in a registry, with placeholders such as `{song_title}` filled at run time. Each service takes a snapshot of the registry rows (`internal/plan/snapshot.go`), so a service carries its own layout copy. A private `data/local/` registry can override the shipped defaults without entering version control.

### 6. State on the wire, never "toggle"
Presenter-to-projector messages carry the intended value (blank on or off, named transition) so late or duplicated messages are harmless, and a reopened projector recovers everything with one `request-sync` (`src/lib/present-channel.ts`). The presenter is the single authority.

### 7. One projector liveness verdict
Heartbeat acknowledgements and the window handle feed a single pure evaluator returning `never-opened`, `live` or `lost` (`src/lib/projector-liveness.ts`). A presenter that never opened a projector shows no warning, and uncertainty after an open attempt resolves to `lost`. This avoids both false alarms and a dead screen reported as healthy.

### 8. Mid-service resilience
The service plan and its media are pre-cached in IndexedDB (last four services), so presenting continues if the server drops (`src/lib/offline/service-snapshot.ts`). Presenter position, blank state, transition and overlay are saved in the browser and resumed after a refresh. Local media is served by a service worker that answers byte-range requests from browser storage (`public/media-sw.js`).

### 9. Emergency designer during a live service
An operator can draft or patch a replacement slide visually, including uploading and cropping a background, while presenting, even with the server unreachable. Edits are applied as local patches with increasing revision numbers over the planned slide.

### 10. Account-free phone remote
The console shows a pairing code (6 digits, 60-second lifetime in source) or QR code, so a volunteer's phone gets slide and media control without admin credentials. Commands are limited to an allow-list of intents, and the server holds last known state to replay on reconnect (`internal/httpapi/remote.go`). The docs still describe a 4-digit code.

### 11. Guest laptop as a projector source
Instead of unplugging cables, the guest's HDMI feed enters through a capture card and is switched like another source. Capture is armed explicitly, never falls back to a default webcam, must prove readiness within 5 seconds in the operator preview, and keeps audio off (`src/lib/capture-broker.ts`).

### 12. Sync that refuses to disturb a service
Sync is manual only, assets are content-addressed by SHA-256, and edits on both sides prompt keep local, use remote or save both. The unreleased cloud pull also takes a lock and returns 409 if a presenter is active, and holds the pull if local changes are pending (`internal/httpapi/foh_sync.go`). Both are experimental.

### 13. Repository tests that guard privacy and claims
Tests fail the build if real congregation names, phone numbers, bank details or unapproved binaries are tracked. Others check README claims, legal copy and changelog shape, and the release job refuses a tag with no changelog section. This is a process idea rather than an app feature.

## Tech stack

**Confirmed**
- Go API server (`cmd/api`, `internal/`) with embedded SQLite (`modernc.org/sqlite`).
- React 19, TypeScript, Vite SPA, Tailwind CSS 4, Base UI, Lucide icons.
- Fabric.js canvas editor; react-easy-crop.
- PPTX export: pptxgenjs and JSZip in a Node worker (Node 22.12+) that Go spawns and feeds over stdin (`internal/pptx/worker.go`); custom font embedding.
- PPTX import written in Go.
- BroadcastChannel between presenter and projector; server-sent events for the remote; IndexedDB and a service worker for offline use.
- Windows desktop: WebView2 window (`go-webview2`), Inno Setup installer.
- Tests with `node --test` and Go tests; Playwright is a dev dependency; GitHub Actions.
- GitHub reports JavaScript as the primary language (the test files are `.mjs`); the application itself is Go plus TypeScript.

**Inferred**
- Developed heavily with AI coding agents (`AGENTS.md`, `CLAUDE.md`, `_bmad` folders, numbered specs and peer-review commits).
- The unreleased cloud sync suggests a hosted offering is being prepared, although current docs say there is no cloud backend.

Nothing was built or run for this report; behaviour is taken from docs and source.

## Sources

- https://github.com/wiradeltaid/worship-deck (README, CHANGELOG, `docs/`, source, tags, releases)
- https://github.com/wiradeltaid/worship-deck/releases
- https://wiradelta.com/worship-deck
- https://wiradelta.com/worship-deck/updates/
