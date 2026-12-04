# HTTP / WebSocket API

Programmatic control API.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): WebSocket 5505 and REST 5506 with 165 actions incl. state and thumbnail queries; HTTP emitters.
- **ProPresenter** ([propresenter.md](../propresenter.md)): HTTP/JSON API and raw TCP socket API (JSON lines). HTTP/JSON API documented in Settings plus raw TCP socket API with CRLF JSON lines.
- **Proclaim** ([proclaim.md](../proclaim.md)): App Command API on fixed port 52195; password auth (default `proclaim`) with token header; commands for slides, items, sections, quick screens, On Air, song parts. App Command API on HTTP port 52195 with plain-text network password.
- **Holyrics** ([holyrics.md](../holyrics.md)): API Server with 231 actions, token permissions, sha256 hashed auth, ETag; LAN or internet (Plan). API Server with 231 actions, per-token permissions, hashed auth, ETags, internet relay with api_key.
- **OpenLP** ([openlp.md](../openlp.md)): REST API v2 (HTTP 4316) and WebSocket 4317. REST plus WebSocket API.
- **OpenSong** ([opensong.md](../opensong.md)): Automation API: REST + WebSocket (port 8082), single shared key; slide JPEG preview endpoints, song/set control, screen modes, alerts, insert song; push notifications. Custom HTTP and WebSocket server in Xojo with Basic auth key, no TLS.
- **Quelea** ([quelea.md](../quelea.md)): HTTP remote control API on port 1112; auto-detect endpoint on 50015.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Ktor REST + WebSocket API on 8765 documented in ~2,200 lines.
- **Lyricue** ([lyricue.md](../lyricue.md)): Line-based TCP protocol (`query` SQL→JSON, display, get, media, bible, snapshot…).
- **Bible_Presenter (Tamil Nadu)** ([bible-presenter-tn.md](../indie/bible-presenter-tn.md)): Python command queue server (POST /cmd, /state) usable by agents; no auth. Remote-control server accepts import_new_song from external agents; no auth, listens on all interfaces.
- **Chrome Bible Utilities** ([chrome-bible-utilities.md](../indie/chrome-bible-utilities.md)): Chrome extension messaging API: updateText, updateFrame, getVerses, projectVerses, live verse stream. Reports the sent or cleared verse per window so song apps know what is on screen; used by a Norless extension.
- **Dauf** ([dauf.md](../indie/dauf.md)): Public GraphQL API for bibles, books, chapters, verses with slug filters. Public GraphQL Bible API with GraphiQL; verse slugs as stable identifiers.
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): HTTP API (off by default).
- **OpenPresenter (open-mission)** ([openpresenter-open-mission.md](../indie/openpresenter-open-mission.md)): OpenAPI/Swagger at `/docs`.
- **Pewbeam** ([pewbeam.md](../indie/pewbeam.md)): HTTP API.
- **SDB2** ([sdb2.md](../indie/sdb2.md)): sdb2-api Python project serves database read-only over HTTP.
- **Slovo** ([slovo.md](../indie/slovo.md)): VisioBible Remote API (WebSocket, TCP 8101, UDP 8100) plus /api/sermon-plan.
- **TajiCast** ([tajicast.md](../indie/tajicast.md)): HTTP remote control.
- **VisioBible** ([visiobible.md](../indie/visiobible.md)): RemoteAPI publishes slide text (with next slide) over WebSocket/TCP for OBS pages. JSON packets with ShowSlide/HideSlide over WebSocket, TCP 8101, UDP 8100; Out0 gives text paged as on projector 0; ready HTML pages for OBS captions, stage and lobby.
- **Voxxa** ([voxxa.md](../indie/voxxa.md)): Opt-in localhost HTTP API with bearer token.
- **Worship Q** ([worship-q.md](../indie/worship-q.md)): Local API.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Local API specified in OpenAPI and AsyncAPI and checked in CI.
