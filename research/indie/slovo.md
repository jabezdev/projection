# Slovo («Слово»)

Slovo is a Ukrainian-language church presentation program for macOS, with a separate Windows 10/11 build, two phone and tablet apps for Android, a browser remote and a Windows "Preacher of Slovo" planning workstation. It is written by GitHub user roman885-85 (Ukraine), who answers to a "владелец" (owner) in the changelog, so it appears to be built for one congregation's real use. It is free to download but has no licence: the README says "all rights reserved, code open for viewing, use only with the author's permission". The current release is 1.4.11 (2026-11-30). Mac and Windows share one version number from 1.4.0. The repository was created on 2026-08-27 and the first release is 0.5 (2026-09-11). The README says the interface and workflow are inspired by VisioBible but that the code is written from scratch.

## Development history

About 90 releases in under three months.

| When | Version | What landed |
|---|---|---|
| 2026-09-11 | 0.5 | First publication: Mac app, "Пульт Слова" 1.6 (phone), "Планшет Слова" 1.2, browser remote. |
| 2026-09-11 to 09-16 | 0.6–0.99 | Dozens of daily releases: songs, templates, NDI, web slides, VisioBible compatibility. |
| 2026-09-19 | 1.0 | Version 1.0 for Mac. |
| 2026-09-20 | 1.1–1.2 | Phone discovery of the Mac by four routes (Bonjour, broadcast, `slovo.local`, subnet scan). |
| 2026-09-23 | 1.2.4–1.3.2 | Eleven releases in one day. |
| 2026-11-01 | 1.3.9 | Windows build 1.0.0 attached (C#, .NET 10, Avalonia, SkiaSharp); Remote 2.5. |
| 2026-11-24 | 1.4.0 | Mac and Windows share one version number; Windows gains NDI, media, web slides, YouTube, PowerPoint. |
| 2026-11-27 | 1.4.4 | "Remote 3.0" and "Tablet 2.0" adopt the Android app interface. |
| 2026-11-28 | 1.4.6 | PowerPoint effects, embedded sound/video, tables, charts, SmartArt. |
| 2026-11-29 | 1.4.7, 1.4.8 | PowerPoint colours matched to PowerPoint; show rules from the file run; "Manually" switch; smooth effects at about 30 fps. |
| 2026-11-30 | 1.4.9–1.4.11 | Fonts read from the presentation file; faster morph; 3D models drawn from their own geometry (GLB). |
| 2026-11-30 | Android 1.0.7 | The separate [slovo-android](https://github.com/roman885-85/slovo-android) app (standalone, no computer needed). |

## Features (current version)

- **Bible:** dozens of Ukrainian, Russian, English and other translations; two translations on one slide; verse-numbering reconciliation between translations; quick pick by address ("Ів 3:16", "Мф.5:3,5,7"); word search; long verses split into pages themselves; books as icons, list or table.
- **Songs:** songbooks with groups, search by number, title or words; verse, chorus and bridge in their own colours; song and songbook editor; import `.vbm`, `.songbook`, `.sps`, `.txt`.
- **Presentation:** PDF and PowerPoint (`.pptx`, `.ppsx`, `.potx`, `.pptm`, `.ppsm`) with transitions, object animation, morph, embedded sound and video, tables, charts, SmartArt and 3D models; images with slide-show interval; announcements with a title.
- **Media:** video, audio, network streams, YouTube (embedded player or yt-dlp); backing-track player with waveform, level meter, loop/next and pitch shift of ±0.5 semitone without tempo change, remembered per file.
- **Screen:** show a monitor or another app's window on the projector.
- **Slide constructor:** separate editors for Bible and song slides: fonts, colours, shadow, outline, margins, background, text placement, with live preview.
- **Outputs:** projector (second monitor, or a window), NDI (also "Slovo Wi-Fi" second source), web pages for OBS and foyer monitors, a pointer and zoom from the remote, HLS "video over Wi-Fi" on Windows, projector mirror window.
- **Control:** Android phone remote, Android tablet operator, browser remote at `slovo.local`, Windows "Preacher of Slovo".
- **Service data:** Plan (service order, file `slovo.plan`), History of everything shown.
- **Resources:** download translations, songbooks, backgrounds, templates and fonts from GitHub, MyBible registry (about 2,800), eBible.org (about 1,300 free translations) and SoftProjector; import VisioBible folders, MyBible, MySword.
- **Compatibility:** VisioBible hot-key sets (2.2, 2.3, 2.4), `hotkeys.ini`, `.sch` templates, `.lng` language files, `Slovo.ini` and the VisioBible Remote API (WebSocket, TCP 8101, UDP 8100).
- **Housekeeping:** UI in Ukrainian, English, Russian and German; in-app offline help; self-update; data stored outside the app bundle.

## Innovative ideas

1. **Drop-in compatibility with an incumbent's data and protocols.** Slovo does not just look like VisioBible, it reads and writes its files and speaks its network protocols. Songbooks (`.vbm`), templates (`.sch`), the data folder, `hotkeys.ini`, `Slovo.ini` sections and keys, `Language/*.lng` files and the Remote API (WebSocket, TCP 8101, UDP 8100) all carry over. A VisioBible user can import their folder in one step, and existing OBS title pages and foyer monitors connect without change. The README is explicit that this was done from data files and documentation, not code. Few worship apps pursue migration this far.

2. **A sermon plan prepared offline and promoted to master live.** The preacher builds a plan at home on a tablet or on the Windows "Preacher of Slovo", from their own library of translations and songbooks, with no connection. At the service one button ("⬆ Завантажити в «Слово»") makes it the master plan of the main program. The 0.5 changelog lists `/api/sermon-plan`, `/api/sermon-end` and a `sermon: {on, title}` state. The plan can be handed back ("Повернути план служіння"). This gives the speaker a separate role and workflow from the operator rather than just a remote.

3. **Four-route discovery so the remote survives hostile Wi-Fi.** Phones and the Windows planner find the Mac or PC by Bonjour/mDNS, UDP broadcast ("SLOVO?" on 8104), the name `slovo.local` and a scan of their own subnet. The 1.1 changelog says it was added because some access points block both broadcast and Bonjour. After repeated failures the remote re-searches by itself and follows the app to a new address (for example after a router change, or a VPN/Parallels interface). The same fixes came from the owner's complaint that the link "found Slovo for a moment and then dropped".

4. **PowerPoint rendered natively on both OS, not shelled out to PowerPoint.** The 1.4.x releases implement a PPTX renderer: effects, transitions, morph between slides, embedded fonts decoded from the file (EOT/MTX via a bundled libeot), PowerPoint spacing rules, colour accuracy, show timings, kiosk and loop rules, charts, SmartArt and 3D models drawn from GLB geometry and rotated during morph. Releases quote measured results: model silhouette IoU 0.998–0.999 against PowerPoint, slide-6 morph frame time 96 to 14 ms (Windows) and 252 to 43 ms (Mac), about 30 fps effects. Most worship software treats PowerPoint as a rasterised import or an external window.

5. **Audio and video leave through many standard pipes, including without a PC.** Windows and Mac emit NDI with transparent background and an extra "Slovo Wi-Fi" source, plus an HLS "video over Wi-Fi" stream with the app's audio. The standalone Android app outputs HDMI, Miracast, RTSP, SRT, MPEG-TS over HTTP, NDI, MJPEG, Chromecast, DLNA, AirPlay and a browser "hall page", discovering targets by mDNS and SSDP. A phone alone can therefore run a small church's projection.

6. **Live captions from speech on a phone.** The Android app shows speech-to-text subtitles in the hall, using system recognition, Whisper over the internet or offline Vosk, with Ukrainian, Russian, English and German switchable on the fly. This is an AI-adjacent output that the desktop worship-software category rarely has.

7. **Data lives outside the application, and updates keep OS permissions.** All translations, songbooks, templates, fonts, plans, settings and history sit in `~/Library/Application Support/Slovo` (Windows: `%APPDATA%\Slovo`). The app updates itself while keeping a stable self-signed certificate so macOS does not reset screen-recording and similar permissions. Moving to another computer means copying one folder. The README explains the reasoning: a signature covers the whole bundle, so data inside would break it.

8. **A public resource catalogue as the content model.** Translations, songbooks, backgrounds, templates and fonts come from `slovo-resources` on GitHub, plus MyBible, eBible.org (VPL converted to MyBible on import) and SoftProjector, with version and "mark all updates" selection and search by language code. Releases are "full" or "app only", the latter fetching resources from the internet.

9. **Built-in self-test and VM-driven verification.** Both builds have `--selftest` and `--check=<sections>` (52 checks on Windows 1.0.0), and the Windows folder holds PowerShell scripts for a Windows VM (UI, NDI, mDNS, stall and benchmark checks) plus pixel comparison tools against the Mac output. This is how a one-person project keeps Mac and Windows at the same behaviour from the same version number.

10. **User-reported fixes in the changelog.** Entries quote the owner's words ("buttons in the remote look crooked"), then describe cause and fix. It is a lightweight feedback loop built into the release notes.

## Tech stack

**Confirmed:**
- Mac: Swift Package (`Package.swift`, swift-tools 5.9, macOS 11+, Swift 6 to build), AppKit UI; targets `Slovo`, `SlovoCore` (formats without UI), `slovo-scan` (checks) and C target `CLibEOT` (libeot, MPL 2.0) for embedded PowerPoint fonts. About 7.2 MB of Swift in the repository.
- Windows: C# on .NET 10, Avalonia and SkiaSharp; self-contained single `win-x64` `.exe`; built on a Mac; Lucide icons.
- Android: Java, built without Gradle by shell scripts against the Android SDK and JDK 17; a shared code base for phone remote and tablet; standalone app in a separate repository with Vosk, libsrt and NDI libraries.
- Protocols: WebSocket, TCP 8101, UDP 8100 (VisioBible Remote API); TCP 8103 (remote, PIN), UDP 8104, HTTP 8105 and 80 (browser remote); mDNS; NDI; HLS; yt-dlp for YouTube.
- Data formats: BibleQuote, MyBible SQLite, MySword, SoftProjector `.sps`, VisioBible `.vbm`/`.sch`, own `.songbook` and `.plan`.

**Inferred:** a Metal-based GPU compositor on Mac for PowerPoint frames (the 1.4.8 notes say the video card composites moving objects and `PPTXGPU.swift` exists), not checked in the code.

## Sources

- https://github.com/roman885-85/slovo
- https://github.com/roman885-85/slovo/releases
- https://github.com/roman885-85/slovo/blob/main/README.md
- https://github.com/roman885-85/slovo/blob/main/CHANGELOG.md
- https://raw.githubusercontent.com/roman885-85/slovo/main/Package.swift
- https://github.com/roman885-85/slovo-android
- https://github.com/roman885-85/slovo-resources
