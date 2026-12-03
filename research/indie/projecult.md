# Projecult

Projecult is a closed-source Brazilian church projection app. It is Portuguese-only and aimed at the Brazilian evangelical context. Its site, projecult.com, describes it as "O culto no telão, com controle total no PC" ("the service on the big screen, with full control from the PC"). The developer is not named anywhere I could find. The only contact is `suporte@projecult.app`. The app has no public repository, README, changelog or docs, so this profile rests on the marketing page, `version.json` and the download files. **Platforms:** Windows x64 desktop (a small installer fetches the full build), plus an Android "Remoto" APK that is sideloaded rather than on Google Play. The site also mentions cloud accounts and plans ("Planos, perfil e suporte") but publishes no prices, so the licence and price are **unknown**. The **current version** is 1.3.18 (build 34), per `version.json` (checked 2026-12-03). The Windows files carry a `Last-Modified` of 2026-08-21. The Android remote is at 1.3.10.

> [!NOTE]
> No source or docs are public, so everything below comes from the landing page and download metadata. Anything beyond that is marked as inferred.

## Development history

Only one release is visible. There is no public version archive, release feed or changelog.

| When | Version | What landed |
|---|---|---|
| 2026-08-21 (file timestamps) | 1.3.18 (build 34) | Fixes auto-update on Windows: the app now applies the files and reopens itself. Notes come from `version.json`. |
| 2026-08-21 (file timestamps) | Remoto 1.3.10 (Android) | Current mobile remote APK. |
| Earlier | 1.0 to 1.3.17 | Not documented. Build 34 and patch 18 imply fast iteration. |

The site's asset cache-busting `?v=20260821` matches the file dates. `version.json` has `mandatory`, `mandatoryWindows` and `showOnStartup` flags, so the app polls it at startup and can show an update prompt.

## Features (current version)

All of the following is taken from the site's feature sections.

- **Output**
  - Projection window on a second monitor. You pick the screen for the "telão" and start it with one click.
  - The window opens clean, with no bars or chrome.
- **Service plan ("Roteiro do culto")**
  - An ordered run of songs, videos, texts and "moments".
  - You advance item by item so the team can see what is live.
- **Bible**
  - Search by reference or by word, then project the verse in large, legible type.
- **Hymns**
  - Opens the Harpa Cristã by number, title or lyric text.
  - Sends it to the screen stanza by stanza.
- **Media library**
  - Video, images, audio, quick text and presentations in one place.
  - Meant to avoid hunting through folders mid-service.
- **Remote control**
  - Scan a QR code on the phone and it connects over the same LAN.
  - The site says "sem digitar IP" (no typing an IP).
  - There is an Android remote app.
- **Editor Pro**
  - A built-in editor for video, image and slides.
  - Multi-track timeline, layers, and ready-made presentations for the screen.
- **Account**
  - Cloud account, church plans, and a support chat.

## Innovative ideas

1. **QR-paired LAN remote.**
   - The site pitches a QR scan on the phone that joins the PC's network session with no IP entry. It also advertises an Android app for this.
   - Many worship tools make you type an IP or port, or rely on a web remote.
   - Pairing is a good fit for volunteer-run churches. The mechanism is not documented. It may be a QR with an embedded `ip:port` and token plus a LAN WebSocket or HTTP server, but that is inference.
   - Evidence: the "Controle remoto por QR" section of the landing page.

2. **Service plan as the primary object that drives live control.**
   - The Roteiro mixes songs, videos, text and "moments" in one ordered list. You step through it item by item, and the team shares one view of what is on air.
   - Bible lookups and hymns also feed the same flow ("sem sair do fluxo").
   - This unifies the usual separate song, Bible and media tabs. It is a workflow idea, not a data-model proof.
   - Evidence: the hero text and the Roteiro section.

3. **Second-monitor output in one click, clean window.**
   - The monitor is chosen from a list and the projection window opens without chrome.
   - This is the standard dual-screen pattern, but it is sold as an explicit one-tap flow.
   - Evidence: the "Projeção no segundo monitor" section.

4. **Built-in multi-track editor ("Editor Pro").**
   - Timeline, layers and video/image/slide authoring sit inside a presenter.
   - Most presenters import media from outside tools such as PowerPoint, Canva or DaVinci.
   - This turns the presenter into a lightweight production suite. How capable it is, whether it is paid, and which formats it exports are unknown.
   - Evidence: the "Editor Pro" section only. No screenshots were inspected.

5. **Two-stage installer with self-update.**
   - `Projecult-1.3.18-Setup.exe` is only 2.8 MB. The site says it "baixa a versão completa" (downloads the full version) and installs it.
   - A `version.json` manifest carries `latestVersion`, `latestBuild`, URLs, `mandatory` flags and `notes`. The 1.3.18 notes say auto-update now "applies the files and reopens by itself".
   - This is a simple, self-hosted update channel with no store. It lets a solo developer ship builds quickly.
   - Evidence: the HEAD requests for the file sizes, and the `version.json` and `site.js` contents.

6. **Brazil-first content bundling.**
   - The Harpa Cristã is searchable by number, title or lyric text, and it is wired to the stanza-by-stanza flow.
   - This reflects a regional hymnal tradition that global tools often ignore.
   - Evidence: the "Hinos no telão" section. Whether the hymn text is licensed or bundled is unverified.

## Tech stack

**Confirmed**
- The marketing site is static HTML/CSS/JS on Firebase Hosting. This is confirmed by the Firebase "Page Not Found" template, the Plus Jakarta Sans font, and `/version.json` loaded by `site.js`.
- The Windows target is x64, with an installer plus a full zip. The zip is 165 MB and is named `...windows-x64-debug.zip`.
- The Android remote is a ~69 MB APK, sideloaded.
- The update manifest is a JSON file with a version, a build number and mandatory flags.

**Inferred**
- The "windows-x64-debug" naming, a cross-platform Android remote and a Windows desktop app together suggest a Flutter desktop app. The 165 MB debug build, the "Remoto" APK and the Firebase-hosted site (a Google ecosystem) all fit. This is unverified, and it could be Electron, Tauri or .NET.
- The cloud accounts and support chat point to Firebase Auth, Firestore or similar, but nothing confirms it.
- The QR remote likely uses a LAN HTTP/WebSocket server inside the desktop app. The 69 MB APK size suggests a framework runtime rather than a thin native app.
- The Editor Pro timeline likely uses FFmpeg or a similar media engine.

## Sources

- https://projecult.com (landing page, Portuguese, fetched 2026-12-03)
- https://projecult.com/version.json (version 1.3.18, build 34, Windows and Android URLs, notes)
- https://projecult.com/site.js (download and version loader)
- https://projecult.com/downloads/Projecult-1.3.18-Setup.exe (HEAD only: 2,839,019 bytes, Last-Modified 2026-08-21)
- https://projecult.com/downloads/Projecult-1.3.18-windows-x64-debug.zip (HEAD only: 165,030,978 bytes)
- https://projecult.com/downloads/Projecult-Remoto-1.3.10.apk (HEAD only: 69,365,152 bytes)
- [_candidates.md](/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md) (the Projecult row)
