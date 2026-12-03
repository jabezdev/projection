# WorshipScreen

WorshipScreen is a free, closed-source, browser-based church presentation service for song lyrics, Bible passages, images, videos, playlists and countdown timers. The site says it "was created by a worship team for its own church" and was later shared with other congregations. The HINT names Yevhen Davydenko & a small Ukrainian team as developers. The site footer credits "Developed by Zengi.Tech", and the "Delete Your Data" and Terms pages are served from the same Laravel site. It runs in a web browser (`app.worshipscreen.live`), with EN and UA interface and site languages. A Windows companion called "WorshipScreen Studio" is reported on the Microsoft Store. I could not confirm that listing from the Store itself (search-engine summary only), so its feature set and version are unverified. The service is free, with optional donations through Patreon. An account is required (email/password, Google and Facebook login). An internet connection is required. There is no public version number; the Terms of Use were "last updated August 3, 2026" and the blog is dated 2026, so the project is active as of Dec 2026.

## Development history

No public changelog or repository was found. The timeline below comes from indirect evidence only.

| When | Version | What landed |
|---|---|---|
| ≤ Feb 2025 | n/a | Guide already shows playlist default name "New playlist 2025-02-21 12:30:50", so the playlist workflow existed by then |
| 2025 (Easter) | n/a | Reviewer pastor reports use at Easter service (landing-page testimonial) |
| 2026 | n/a | Landing page rewritten as SEO-focused "church presentation software", UA localisation, blog added (articles dated Aug 2026) |
| Aug 3, 2026 | n/a | Terms of Use updated; they mention controlling from "a computer or phone" and "broadcast links / access tokens" |
| 2026 (undated) | n/a | "WorshipScreen Studio" appears on the Microsoft Store (unverified) |

## Features (current version)

- **Songs**
  - Personal song library: paste full lyrics, label parts (verse/chorus), and slides are generated automatically.
  - Per-song persistent background (photo, video or YouTube link) from a system library or user upload.
  - Edit lyrics directly inside the playlist/live view.
- **Playlists**
  - A playlist = songs + Bible passages + images/videos for one service; operator picks items during the show.
  - Reorder, add and delete items; a playlist-wide background can be set while songs keep their own.
- **Bible**
  - Prepare verses ahead or add an unplanned verse live in the same way; Previous/Next Verse buttons.
  - Translation chosen per account; missing translations are added on request by email.
- **Slides / media**: upload images and videos, or add YouTube links; used for announcements and sermon material.
- **Timer**: countdown (e.g. 5 min) or count-to-clock-time (e.g. 18:00), with optional background.
- **Display / output**
  - "Manage Stream" opens the operator view; "Go Live" opens a display tab that is dragged to a projector, TV or LED screen. A smart-TV browser can open the display directly.
  - Operator can control from a computer or phone.
  - Idle default background (e.g. church logo) when nothing is live.
- **Settings**: font, colour, alignment and text position; UI language; password.
- **Other**: Google/Facebook sign-in, Patreon donations, bilingual (EN/UA) help and blog.

## Innovative ideas

1. **Server-relayed "broadcast" output instead of a local second window.** The operator's click does not drive a local projector window directly. The SPA bundle POSTs to `/verse/broadcast_part` (songs, Bible, timers) and `/sliders/broadcast/` (slides), and the display client reads the result. That is why a TV's own browser can be the output and why the operator can be on a phone in another room. The display URL carries a `broadcast_token` query parameter, and the bundle builds an auth string `broadcast:<token>` or `bearer:<token>` depending on whether it is the display or the operator. Evidence: strings in `app.worshipscreen.live/assets/index-*.js`; Terms of Use warning against "publicly sharing access tokens, broadcast links". The Echo reference in the bundle suggests a websocket push channel, but I did not verify this.
2. **Zero-install, zero-hardware output pipeline.** Any device with a browser (smart TV, stick, laptop) becomes a presentation output through a tokenised link. This removes the usual "second HDMI display with presenter app" setup. The site's own blog covers dual-monitor setup on Windows as the fallback for non-TV outputs. Evidence: FAQ ("a compatible TV can also open the presentation directly in a browser"), guide step "Go Live ... drag that tab to the projector".
3. **Auto-generated slides from labelled lyrics.** Users paste the whole song with part labels and slides are generated; a reviewer lists "you don't have to create each slide manually" as the standout feature. Slides are derived, not authored, and editable in place during the show.
4. **Background as a first-class property at several levels.** Backgrounds attach to the song, the playlist's Bible section, the timer, the account default (idle screen), and the playlist. Photo, uploaded video and YouTube links are treated the same. Evidence: user guide sections 02–04. It lets volunteers get a polished look without per-slide design.
5. **Unplanned-item path equals planned-item path.** An unplanned verse or song is added with the same "Add" control as in playlist building, from inside the live view. Evidence: guide section 03. A deliberate volunteer-friendly design for live changes.
6. **Idle screen automation.** During breaks the display shows the church logo or a scripture reference on a background without operator action (reviewer testimonial plus the "Default background" setting). This is a small output-state idea: the display has a default state beyond blank/black.
7. **Volunteer-first positioning / SaaS data model.** Everything (songs, playlists, media, translations, fonts) is per-account server data, so the same service follows the user to any machine. The trade-off is that nothing works offline ("requires an Internet connection"). Evidence: FAQ and Terms.

## Tech stack

**Confirmed**
- Marketing site `worshipscreen.live`: Laravel (CSRF meta token, `/storage/blog/...` ULID-named files), Vite build (`/build/assets/app-*.js`), Google Tag Manager, Inter and Dela Gothic One fonts.
- Operator/display app `app.worshipscreen.live`: single-page app built with Vite and Vue (`__VUE` markers in the vendor chunk) using Vuex-style `common/SET_ACTIVE_BROADCAST` module actions, with Axios for HTTP.
- Backend at `api.worshipscreen.live/api` with OAuth routes `/login/google` and `/login/facebook`.
- Auth tokens kept in `localStorage` (`access_token`, `broadcast_token`, `user_id`, `locale`).
- Developer credit: Zengi.Tech.

**Inferred**
- Backend is probably Laravel (same-company site, route style `/verse/broadcast_part`); push to display likely via Laravel Echo (Reverb/Pusher), based on the "echo" token in the bundle. Not verified.
- Windows "Studio" app is probably a packaged wrapper (MSIX with webview) of the web app, given the small team. Not verified.
- Bible texts are probably served from the server database, since the user must email to add translations.

## Sources

- https://worshipscreen.live (landing page, FAQ, reviews)
- https://worshipscreen.live/ua (Ukrainian site)
- https://worshipscreen.live/instruction (user guide)
- https://worshipscreen.live/terms-of-use (Terms, last updated Aug 3, 2026)
- https://worshipscreen.live/blog and https://worshipscreen.live/blog/worship-display-software-reviews (vendor blog, 2026)
- https://app.worshipscreen.live and its `assets/index-*.js`, `assets/vendor-*.js` bundles (inspected for framework and endpoints)
- https://www.patreon.com/cw/WorshipScreen/membership (donations)
- https://zengi.tech/ (developer credit in footer)
- Microsoft Store listing "WorshipScreenStudio" (search-engine summary only; not directly verified)
- /home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md (starting row)
