# ClearStage

ClearStage is free presentation software for Windows 10/11 (64-bit), aimed at schools, churches and events. It is made by Jeremy Russell (GitHub `JemIsaac`) and licensed GPL-3.0-only, with no price and a stated promise that it "is free and always will be". Drag in PowerPoint, PDF, Word, photos, videos, music and SongSelect lyric files, plus Bible readings, then click a slide to put it on the second screen. It is very new: the repository was created 2026-11-30 and the current release is **0.42.0 (2026-12-03)**. 45 releases are listed, all dated within four days. The repo has no stars, no website beyond GitHub, and the installer is unsigned.

## Development history

Every version is a GitHub release built by CI from a `version` bump in `app/package.json`. The release list shows 0.19.0 as the earliest.

| When | Version | What landed |
|---|---|---|
| 2026-11-30 | 0.19.0 | Release is published automatically when the version goes up (zip + `latest.json`). |
| 2026-11-30 | 0.20.0–0.20.1 | Code tidy-up and interface polish; installer window scales on 125–200% displays. |
| 2026-12-01 | 0.21.0 | New home screen, tidy download, guided sharing setup. |
| 2026-12-01 | 0.22–0.24 | Install-now-or-later prompt, highlight colour, move where workspaces and data are stored. |
| 2026-12-01 | 0.25–0.26 | "Share with…" by email (HTML invite with a Join button), Manage access, share one workspace's folder only. |
| 2026-12-01 | 0.27 | Owner-only delete, leave/decline, deletes propagate to every PC; never delete a workspace just because its folder is missing (0.27.2). |
| 2026-12-01 | 0.28–0.31 | Download progress for shared media, ownership transfer, team folders, per-workspace move, quicker sync with a syncing bar. |
| 2026-12-02 | 0.32–0.34 | "Launchpad" home screen, sync progress card, backups kept per PC, clock and date settings. |
| 2026-12-03 | 0.35–0.41 | Nested Library folders mirrored to File Explorer, stock photo and video backgrounds, Shift/Ctrl multi-select, breadcrumb folder view. |
| 2026-12-03 | 0.40.2 | Sync decisions and playlist removals are logged to track down items vanishing. |
| 2026-12-03 | 0.42.0 | Right-click Cut/Copy/Paste/Duplicate; paste a copied photo as a workspace logo. |

## Features (current version)

- **Content:** PowerPoint (exact via installed PowerPoint, or editable import), PDF, Word, photos, video, music, SongSelect lyric files, pasted lyrics, Bible readings, blank slides, countdowns, a website, a live app or window, and a camera or capture card.
- **Playlists:** sections with colours and operator notes, templates, run-sheet import from an email or Word document, section headers linked to a folder, per-item loop and auto-advance, Combine/Copy/Remove on multi-select.
- **Library:** reusable items kept as real folders on disk, nested folders, Shift/Ctrl selection, Recycle bin with 30-day restore, shared Library across PCs.
- **Output control:** clear layers (F1 all, F2 slides, F3 media, F4 audio), workspace logo (F5), separate fade to black (B), video and music transport with sound meters, slide thumbnail size shortcuts.
- **Bible:** KJV, BSB, WEB and other free translations without a key; ESV, NIV and others with the user's own API key; a reference typed into search (`jn 3:16-18`, `ps 23 esv`).
- **Search and commands:** Ctrl+F searches everything, with filters (`song:`, `img:`) and `>` commands such as `> timer 5:00`, `> countdown 9:00am`, `> wheel A, B, C`, `> text Please be seated`, `> web example.com`, `> test bars`.
- **Workspaces:** one per room or campus, each with its own playlists, logo and output screen, optional PIN.
- **Sharing:** shared workspaces and Library through OneDrive, SharePoint or a network drive; team folders; view-only or edit access per PC.
- **Remote:** phone or iPad web app over Wi-Fi (Next/Back, tap a slide, long-press to fix text, clears, audio/video controls, wheel, Bible, quick text, test patterns).
- **Extras:** built-in backgrounds (photos and looping videos), themes, classroom games and a wheel spinner, auto-mix tempo analysis for music, daily automatic backups, factory reset that is reversible, export/import of a whole setup.
- **Updates:** automatic from GitHub, installed when the app closes.

## Innovative ideas

**Serverless multi-PC sync on a synced folder.** Instead of a cloud account or its own server, ClearStage treats an ordinary OneDrive, SharePoint or network folder as the sync medium. Each PC keeps a full local copy and always plays from it, so a network drop can never affect what is on screen. Each shared workspace is a folder of per-item JSON files (`docs/`, `playlists/`, `folders/`, `themes/`, content-named `media/`), plus `deleted.json`, `pcs/<pcId>.json` and `access.json` (`app/main/shared.js`). Changes are detected by content hash, not file times, because OneDrive rewrites times. If two PCs edit the same item, the newer wins and the loser goes to the Recycle bin, "so nothing is ever lost". Files named like OneDrive conflict copies are skipped.

**Access control and invites without a server.** Permissions are a file (`access.json`) that records who can edit or only view, invites sent, and PCs removed. A view-only PC receives every change but never sends its own. An invite opens Outlook with a designed HTML email and a Join workspace button (`invite-email.js`, `docs/join.html`), then points the user to the real OneDrive share dialog for the folder. A separate "team folder" mode (`ClearStage team.json`) gives every PC that opens the folder every workspace automatically. Evidence: 0.25–0.29 release notes and the guide's "Sharing between PCs".

**Defensive deletion rules, learned in public.** Because deletion is the dangerous part of folder sync, the release stream shows safeguards being added within hours of each other. The owner's delete propagates to every PC and leaves a 30-day bin copy (0.27.1). Missing folders never delete a workspace (0.27.2). The Library mirror refuses to delete anything when many files vanish at once, and puts them back instead. Locked folders are restored if deleted in File Explorer. Moving a workspace's location copies and verifies before switching, and other PCs follow the move by themselves.

**The Library as real, two-way-mirrored folders.** The Library lives at `<data>/Library/<Folder>/<items>` and is watched in both directions (`libmirror.js`). Drop a file or make a folder in File Explorer and it appears in the app within seconds. Media shows with real file names, and songs and presentations appear as small `.bpres` files you can copy to another PC. Dropped PowerPoint, PDF and Word files are imported on arrival. Deleting in File Explorer moves items to the Recycle bin rather than destroying them.

**Universal output: drive another PC's screens from the normal operator window.** One ClearStage PC can send its full output to another PC running ClearStage over the LAN, either "This PC + X" or "X only" (`uo.js`, `/uo/*` routes in `remote.js`). The target PC must opt in, can require a PIN, and reports its screens. The sender transfers only missing media, using content-hash file names (`/uo/have` returns what is missing, then `PUT /uo/media/<file>`). The target streams video time and "ended" events back over SSE. The output button shows the remote state, e.g. "PC name: output on".

**Phone remote that is also the other PC's protocol.** The remote is a small pure-Node HTTP server (`remote.js`) with a state snapshot, a Server-Sent Events stream, and a command POST, serving a PWA that can be added to the home screen. It ranks network addresses and skips Hyper-V, WSL, VPN, VirtualBox and 169.254 adapters, because "picking one of those makes the remote load forever". The same port carries the universal-output API.

**One command palette for everything.** Ctrl+F combines search of library items, a Bible reference parser (`shared/bibleref.js`; Enter adds the passage to the playlist, Shift+Enter adds it and shows it), and `>` commands for timers, countdowns to a clock time, wheels, quick text, a website and test bars. This puts operator tasks that are usually modal dialogs into one text box.

**Run sheets turned into playlists.** Paste the organiser's email or drop their Word document on the playlist name bar. Each line becomes a section header, and existing sections are re-ordered to match. A section can also be linked to a folder and update itself as files come and go, which suits weekly notices.

**Independent copies by default, linked on request.** Everything dropped in is copied into ClearStage so files never go missing, and copies from the Library or by Ctrl+C are independent. "Paste linked" is an explicit action for shared items.

**Exact vs editable PowerPoint.** The default "Exact" import drives the PC's own PowerPoint over PowerShell COM (`office.js`) and rasterises each slide into a picture, so output matches PowerPoint. "Editable" converts to native editable slides, with the caveat that complex layouts and animations may not survive. The choice can be reversed per item.

**Audio-aware media and auto mix.** `shared/tempo.js` finds BPM, beat positions at start and end, and where sound really starts and stops by analysing a decoded AudioBuffer; its header says this is for "auto mix" between songs (the mixing behaviour itself was not checked). Video and music show live sound meters ("Sound", "No sound yet", "Muted") so the operator can confirm audio is actually reaching the output.

**Safety net for a volunteer setting.** Everything autosaves, the daily and 30-minute backups live in a "User Backups" folder that a factory reset does not touch, and reset moves the old content into a "Before reset" folder it can restore. After a crash it reopens on the same slide and resumes video and music where they were. The installer needs no admin rights and uninstall offers "app only" or "everything" with a Desktop backup.

## Tech stack

**Confirmed** (`app/package.json`, README, source tree):
- Electron 33.2.1, plain JavaScript with no build step, packaged with `electron-builder` 25.1.8 (NSIS target, per-user, `appId` `app.clearstage`).
- `pdfjs-dist` 3.11.174 for PDF rendering; no other runtime dependencies listed.
- Folders: `app/main` (Node main process: `shared.js`, `libmirror.js`, `remote.js`, `uo.js`, `office.js`, `pptx.js`, `bible.js`, `updater.js`, `store.js`), `app/ui` (operator and output windows), `app/remote` (phone web app), `app/shared` (model, render, tempo, games, bible reference parser).
- Hand-written PPTX/zip/XML parsing (`pptx.js`, `zip.js`, `xml.js`) for editable PowerPoint import; PowerPoint COM through PowerShell for exact import.
- Updates: a GitHub Action builds `ClearStage-<version>.zip` and `latest.json` (with SHA-256); the app downloads from the newest release, verifies the hash, and installs on close. Repo is set by `updateRepo`.
- Install via `Install ClearStage.bat` / `app/setup/install.ps1`, which downloads the Electron runtime (about 110 MB) on first run.

**Inferred:** the operator UI is vanilla JS modules (no framework file or bundler seen); persistence is JSON files under `%APPDATA%\ClearStage\Data`; the larger files (`games.js` about 155 KB, `main.js` about 82 KB, `editor.js` about 70 KB) suggest a fast, probably AI-assisted build pace; the output window renders HTML/CSS, not a native pipeline.

## Sources

- https://github.com/JemIsaac/ClearStage
- https://github.com/JemIsaac/ClearStage/releases
- https://github.com/JemIsaac/ClearStage/blob/main/README.md
- https://github.com/JemIsaac/ClearStage/blob/main/How%20to%20use%20ClearStage.md
- https://github.com/JemIsaac/ClearStage/blob/main/app/package.json
- https://github.com/JemIsaac/ClearStage/blob/main/app/main/shared.js
- https://github.com/JemIsaac/ClearStage/blob/main/app/main/libmirror.js
- https://github.com/JemIsaac/ClearStage/blob/main/app/main/remote.js
- https://github.com/JemIsaac/ClearStage/blob/main/app/main/uo.js
- https://github.com/JemIsaac/ClearStage/blob/main/app/shared/tempo.js
