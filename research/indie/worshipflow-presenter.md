# WorshipFlow: Church Presenter

WorshipFlow: Church Presenter is a mobile-first church presentation app for Android. The worship leader builds and runs a service from a phone or tablet. The congregation sees the output on any TV, projector or tablet browser on the same Wi-Fi, reached by QR code or URL. No presentation PC or HDMI hardware is needed.

- **Developer:** ianChrist007 (an individual developer with a personal portfolio site, ianchrist007.com). Web search attributes the app to "Christian Mosquera"; I could not confirm that on the developer's own pages.
- **Platforms:** Android (Google Play, package `com.ianchrist007.worshipflow`). The display is a web page, so it needs no app on the TV or browser.
- **Licence/price:** Closed source, no public repository found. The Play listing shows a plain "Install" button, so it is probably free. The page shows no price, ads or in-app purchase text in the parts I parsed. Rated 3+. **Unverified.**
- **Current version/date:** The Play page last updated on **Nov 16, 2026**. The only version-like string in the listing is `1.1.1`, which is probably the app version but is not labelled. About **100+ downloads**, so it is very new and small.
- **Name collision:** Play also has `app.worshipflow.android`, a different app named "WorshipFlow" (schedules, repertoire and worship team). It is not this product.

## Development history

Release notes are not exposed on the public Play page. Only the dates below could be confirmed.

| When | Version | What landed |
|---|---|---|
| 2026 (exact date unknown) | 1.0.x (inferred) | First Play release: songs, Bible, services, Wi-Fi display |
| 2026-11-16 | 1.1.1 (probable) | Latest store update. The listing mentions an Android live notification that keeps the display in sync while the app is backgrounded, and auto-reconnect when the display drops Wi-Fi briefly |

## Features (current version)

**Present live**
- Start a service and control slides from the phone.
- Connect displays by QR code or URL; any web browser works.
- Next, Previous, Jump and Black screen controls.
- NOW / NEXT preview on the live remote.
- Optional stage notes, run-of-show timing, lower-thirds and countdown.

**Songs and lyrics**
- Offline song library with Verse, Chorus and Bridge sections.
- Paste or ChordPro import, bulk import, tags, favourites and recents, section reordering.
- Musician chord panel for live use.

**Bible**
- Full World English Bible (WEB) bundled offline, all 66 books.
- Reference picker, verse highlights and adjustable reading size.
- Passage collections.
- Add verses to the running service during live.

**Services and slides**
- Drag-and-drop service builder with slide preview in the editor.
- Per-slide background and typography overrides.
- Duplicate a service or "start from last Sunday".
- Named templates and global search.

**Display style**
- Global background, font and text colour for live output.
- Per-type backgrounds for slides, Bible, songs and PDF, so PDF is a supported item type.

**Backup and settings**
- JSON export and import of songs and services.
- Theme editor, display preferences, onboarding wizard and practice mode.

## Innovative ideas

1. **The phone is the whole presenter, and the display is a thin browser client.** Most worship software assumes a desktop plus HDMI or NDI. Here the Android device is both editor and controller, and any browser URL becomes an output. The Play description states "no extra presentation hardware required" and "works in any web browser". A cheap smart TV or a stick running a browser becomes a projection endpoint with nothing installed on it.

2. **QR/URL pairing on the local network.** "Go Live" shows a QR code or URL that the display opens on the same Wi-Fi. This is the Chromecast-style "scan and show" flow without Chromecast, AirPlay or any vendor protocol. The listing warns that guest or isolated Wi-Fi networks may block device-to-device traffic. That implies the phone itself serves the page and a live channel, not a cloud relay. This is an inference; the transport (WebSocket or SSE) is not documented.

3. **Resilience features aimed at a flaky phone-hosted server.** The listing calls out two fixes for the weak point of the design. An Android foreground "live" notification keeps the display in sync while the leader briefly switches apps. The display auto-reconnects if it drops Wi-Fi briefly. Most desktop presenters never have to think about the host being suspended by the OS. These are real design choices, not just features.

4. **Live NOW/NEXT remote plus on-the-fly Bible insertion.** The phone remote shows what is on screen and what is next. Verses can be added to the running service during live, and passage collections give quick access. The data model is a service as an ordered list of mixed items (slides, songs, Bible, PDF) that stays editable while live.

5. **"Start from last Sunday", templates and practice mode.** Duplicate-last-week is the common real workflow of small churches. Practice mode and an onboarding wizard target volunteers rather than media operators. The product is aimed at "small teams who want a simple Sunday workflow without a full desktop setup".

6. **Per-content-type styling cascade.** Output style resolves in layers: global, then per type (slide, Bible, song, PDF), then per-slide override. This gives consistent defaults while allowing exceptions, and it is cheap to render on a browser display.

7. **Run-of-show timing and countdown on the same remote.** Stage notes, timing, lower-thirds and a countdown are controlled from the phone. This brings stage-display ideas to a small-team tool without a second screen app.

## Tech stack

**Confirmed**
- Native Android app distributed on Google Play.
- Output is a standard web page opened in a browser over local Wi-Fi; there is no receiver app.
- Local song and Bible storage with JSON export/import. The WEB Bible is bundled in the app.
- ChordPro and PDF content handled.

**Inferred (not stated by the developer)**
- The phone runs an embedded HTTP/WebSocket server and pushes slide state to browsers (consistent with the same-Wi-Fi and isolated-network warnings, and the foreground-notification fix).
- Probably a cross-platform or Kotlin/Compose UI. Nothing in the listing identifies the framework.
- The developer's portfolio site is a themed single-page web app; whether the app shares code with it is unknown.

## Sources

- Google Play listing: https://play.google.com/store/apps/details?id=com.ianchrist007.worshipflow&hl=en (fetched 2026-12-03; description, "Updated on Nov 16, 2026", 100+ downloads, rated 3+)
- Developer portfolio: https://ianchrist007.com
- Privacy policy: https://ianchrist007.com/privacy-policy/
- Terms of service: https://ianchrist007.com/terms-of-service/
- Unrelated app with a similar name, for disambiguation: https://play.google.com/store/apps/details?id=app.worshipflow.android
- Web search summaries of the Play listing, run via search_web on 2026-12-03.
