# GospelSlides

GospelSlides (https://gospelslides.com) is a free, browser-based church presentation app for projecting hymn lyrics, worship songs, Bible passages and (per its FAQ) PowerPoint onto a hall projector. It was built by George Siafa for Cardiff Full Gospel Assembly (Cardiff, Wales) and then opened to any church. Platform is a web browser only; there is no installer. It is closed-source SaaS with no public repository found. It costs nothing: the site's schema.org data lists price 0 USD, and the FAQ says playlists and branding are free too. An account is required (sign-in or create account, free). There is no version number; the site is continuously deployed and is active in 2026 (checked 2026-12-03). The presenter's publicly visible changes appear as in-app "announcement" pop-ups with videos and a Help page of video tutorials.

## Development history

No public changelog or release list was found, so the history is thin.

| When | Version | What landed |
|---|---|---|
| Before 2026 | n/a | Built in-house for Cardiff Full Gospel Assembly, then opened to other churches (About page / FAQ). |
| 2026 | rolling | Public site with song library, multi-translation Bible, playlists, branding, Connected screens, OBS/vMix overlay mode (home page feature list). |
| 2026 | rolling | In-app announcement modals with video demos of new features and a Help video library with likes/dislikes and view counts (page source). |

## Features (current version)

- **Songs**
  - Search by title or by a line of the lyrics.
  - Library of public-domain hymns, plus songs the church adds itself.
  - Songs split into verses, choruses and bridges, shown one section at a time.
  - Choose one, two or three lines per slide, or the whole section.
  - Jump to the chorus while a song is on screen.
- **Scripture**
  - Look up a passage by reference, or search Scripture by word.
  - Several translations, including licensed English texts.
  - Up to four translations of the same verse stacked one under the next.
  - Other languages (public-domain Bibles in English, Spanish, French, Portuguese, Italian, German, Polish, Russian per search summaries) "when they are switched on for your church".
- **Service flow**
  - Playlists (order of service), favourites, church branding saved to the account.
  - Preview the next slide, then send it live.
  - One-click blank screen.
- **Output**
  - Manage screen (operator) and a separate Live Projector window dragged onto the extended display.
  - "Another" button opens extra windows; any number of views (hall, overflow, confidence monitor, song leader iPad, TV, overlay).
  - Per-screen font, size and layout under "Connected screens".
  - vMix/OBS overlay mode per screen: transparent page with outlined lyrics, used as a Browser Source.

## Innovative ideas

1. **Output is just a URL, synced by account.** The projector, extra windows and other devices are all web pages showing "the same live slide"; on another device you simply sign in with the same account. No pairing code, no local network discovery, no installed receiver. Evidence: FAQ "Can I show lyrics on more than one screen?". The trade-off is that it needs internet and a login.
2. **Per-screen presentation settings on one shared live state.** Each connected screen has its own font, size, layout and overlay flag while all follow one live slide. This is a clean split of "what is live" (shared) from "how this screen renders it" (per output), giving confidence monitors and stage displays without separate output types. Evidence: FAQ and "Connected screens" wording.
3. **Overlay mode designed around the chroma-key trap.** A per-screen "vMix overlay" makes the page transparent with outlined lyrics for a Browser Source, and the FAQ warns not to chroma-key black because black text would vanish too. Treating lower-third lyrics for streaming as a first-class output mode, not an export, is unusual for worship software. Evidence: FAQ "How do I use GospelSlides with vMix or OBS?".
4. **Up to four Bible translations stacked per slide.** Parallel-text display is built into the slide layout, in the multilingual spirit the church context needs (Wales, diaspora congregations). Evidence: feature list on the home page.
5. **Per-church feature gating.** Some languages and licensed texts are "switched on for your church", implying a tenant model where an admin enables licensed content per organisation, which also handles Bible licensing cleanly for a hosted service. Evidence: feature list wording. Mechanism is inferred.
6. **Lyric-line search and section-granular lines-per-slide.** Searching by a remembered lyric line, plus one/two/three-line or whole-section slides chosen at show time, avoids pre-building slides. Evidence: feature list and FAQ "Can I search hymns by lyrics?".
7. **Search-engine and onboarding-oriented product surface.** schema.org SoftwareApplication, SearchAction (`/Songs?search=`) and FAQ markup, plus in-app video announcements and a Help video library with reactions. This is product-led growth rather than a feature, but it shows how a tiny solo project reaches churches. Evidence: page source.

## Tech stack

**Confirmed (from page source / headers):**
- Server-rendered website with a first-party login and anti-forgery tokens (`RequestVerificationToken` header on POSTs), an ASP.NET-style convention.
- Bootstrap (CSS and JS bundle, `bootstrap.Modal`), vanilla JavaScript inline scripts, Google Analytics (gtag).
- Browser APIs used: `localStorage`, `sessionStorage`, `fetch`; multi-window output via the browser.
- schema.org JSON-LD for SEO.

**Inferred:**
- ASP.NET Core MVC/Razor on the server (from `RequestVerificationToken`, capitalised routes such as `/Songs`, `/Manage`, `/Help`). Not verified.
- Live slide sync between the Manage and Live Projector pages is probably by SignalR/WebSocket or polling through the server, given that remote devices on the same account stay in step. Not verified.
- Same-browser extra windows might use BroadcastChannel, but the cross-device claim requires a server path.
- Relational database holding songs, playlists, branding and per-church feature flags.

## Sources

- https://gospelslides.com (home page, JSON-LD feature list and FAQ)
- https://gospelslides.com/About (developer and story; JSON-LD Person George Siafa, Cardiff Full Gospel Assembly)
- https://gospelslides.com/Help (video help library)
- https://cfga-cardiff.net/ (affiliated church)
- Web search summary for GospelSlides features and pricing (2026-12-03)
- Row in [_candidates.md](/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md)
