# phyto (acts2-phyto)

phyto is a free, open-source presentation web app for small worship gatherings, home groups and house churches, published by Studio Liturgy (`studio-liturgy/acts2-phyto`). The About page is written in the first person by one developer who describes church production work in downtown Vancouver; no name was read. It runs in the browser at phyto.live (desktop, plus a phone and iPad layout) and as an iPhone app (Android and iPad "coming later"). Licence is GPL-3.0; it is free and donation-funded. There are no version numbers or git tags: releases are dated entries, the latest being **25 November 2026**. At research time the repo had about 1,345 commits, 16 stars and 1 fork.

The README welcomes self-building for your own devices but advises against running your own account or sync service from the code.

## Development history

The repo's first real commits are 20 May 2026 (the template commit carries an artificial 2025-01-01 date).

| When (2026) | Version | What landed |
|---|---|---|
| 21 May | beta | Release to test users. |
| 28 May | public | Password removed, GitHub repo made public. |
| 23 June | dated release | Offline catalogue of 3,000+ songs, video and PDF media, go live on phones, sign-in and sync, Stripe donations. |
| July | dated releases | Phone intro, contribute page, sync deletion fixes, auto-ending live sessions. |
| 6-19 Aug | dated releases | Chords, Nashville numbers, transposing, chord-sheet and ChordPro paste. |
| 9 Sep | dated release | Mobile preview in presenter, per-gathering hidden sections. |
| 26 Sep | dated release | Two-way set sharing, groups, permanent church address, message sets, shrink-to-fit, transparency page. |
| 1-9 Oct | dated releases | Any Bible version, two stacked versions, YouVersion as scripture source. |
| 18-20 Oct | dated releases | Cheaper live polling, 14-day live cap, per-gathering song arrangements. |
| 24 Oct | dated release | Song modes (Multi-Language, Call and Response), PDF/PowerPoint export, backgrounds. |
| 19 Nov | dated release | Usernames, video playbar in the presenter. |
| 25 Nov | dated release | iPhone app, phone web layout, phone as remote, Donate page. |

## Features (current version)

**Songs**
- Built-in catalogue of about 3,000 songs, searchable offline by title, artist or lyric line, plus metrical psalms from the Seedbed Psalter.
- Chords above words, letters or Nashville numbers, transposing; paste from Ultimate Guitar, WorshipTogether or ChordPro.
- Modes: Standard, Multi-Language (26 languages, with pinyin, jyutping, romaji and other reading aids), Call and Response.
- Per-gathering arrangements and hidden sections; song template with font, case and size.

**Scripture and messages**
- YouVersion versions (1,485 Bibles, 1,262 languages per the project), with bolls.life for versions YouVersion lacks.
- Two versions stacked verse by verse; references in any language.
- Scripture sets can grow into messages with quotes, bullets, statements and images.

**Media**
- Images, PDFs, uploaded video, direct video URLs and YouTube; coloured sections, section looping, auto advance.
- Limits: 5 MB images/PDFs, 100 MB video, 50 MB per account.

**Presenting**
- Gatherings of sets; browser output window; blackout, clear, cross dissolve; fast edit from the preview.
- Catalogue search while presenting; one background for all slides; 16:9, 16:10, 4:3, 21:9.
- iPhone: present over AirPlay or cable, or remote-control a screen link.

**Followers, sharing, export**
- Permanent link and QR code per account or group; phone viewers get chords, transpose, text size and theme.
- Email sharing of sets (two-way), groups (up to three per person), cross-device sync.
- PDF and PowerPoint export at 3840x2160; `.phyto` file import/export.
- Works without an account; sign-in by email code, Google, or Apple (iPhone app).

## Innovative ideas

**1. A permanent address per church, not per service.** Every account and group has one link that always points at whatever is live, and it can be customised. The QR code can be printed once and reused weekly. Evidence: 26 September entry; `lib/account-slug.ts`.

**2. The congregation's phone is a first-class output with private settings.** Followers turn on chords, transpose, switch to Nashville numbers and change text size, affecting only their screen. This serves musicians in a living room without extra stage displays. The presenter has a "Mobile" preview showing exactly what followers see.

**3. Chords live inline in the lyric text and are stripped by projected surfaces.** They are stored as `(G)` anchored to a syllable, so line breaks carry them along and the phone view reads them from the same data. A whitelist of chord qualities stops lyrics such as "(Chorus)" being eaten; numbers and transposition are derived. Evidence: header comment in `lib/chords.ts`.

**4. Multi-Language songs as a column grid.** Each language is a column, slides show them together, and Enter splits a line in only that language. A language bar chooses which languages show and in what order, with reading aids offered as options. Switching song modes keeps the set-aside languages and roles.

**5. Call and Response as a song mode.** Each line is marked Leader or People, and a gap appears wherever the reader changes, on slides and phones. This makes liturgical reading a data property instead of hand formatting.

**6. Arrangements and hidden sections belong to the gathering, not the song.** An arrangement is an ordered list of stable section keys (`"Chorus#0"`), with repeats, so one service's setup never alters the song or another service. Hidden sections also disappear from followers' phones. Evidence: `lib/arrangements.ts`.

**7. Phone remote through a relay room that remembers state.** A signed-in phone drives any number of login-free `/screen/<slug>` screens through a Cloudflare Durable Object. The room stores the gathering, sets and live slide, so a reloaded screen catches up even while the remote is away; sets are content-hashed so reconnects resend only changes, split to fit the 1 MiB message cap, and live changes carry sequence numbers. Evidence: `room/screen-room.ts`, `lib/remote-protocol.ts`.

**8. The phone itself as the projection machine.** In the iOS app, an external display (AirPlay or cable) gets a second web view on `/output` that follows the phone's live state, just as the desktop output window follows the presenter. One output route serves both. Evidence: `lib/local-present.ts`.

**9. Content-driven shrink-to-fit on a fixed stage.** Slides lay out in a 1920x1080 box scaled to thumbnails, preview and output; overflow is corrected by a second CSS transform rather than font size. Text does not reflow, so one measurement is stable and every view agrees. Evidence: `lib/slide-fit.ts`.

**10. Spontaneous worship support.** The whole catalogue can be searched inside a live gathering and any set inserted on the fly, including from the leader's own live page on a phone.

**11. Ministry of the Word as a growing set.** A scripture set can acquire points and images and become a "message", with passages, points and images dragged as blocks. Sermon slides and scripture are one object.

**12. Cost-aware live sync.** Phone viewers poll a versioned database function that answers "unchanged"; polling is every 8 s while active, once a minute after 30 quiet minutes, and stops when hidden. Forgotten sessions end after 14 days. Group edits send a data-free realtime ping, and clients re-pull through row-level security. Evidence: `lib/share-poll.ts`, `lib/share-view.ts`, `lib/live-session.ts`, `lib/sync.ts`.

**13. Forward-compatible file format.** `.phyto` JSON separates `version` from `min_reader_version`, and older readers carry unknown fields through. This is designed for builds of different ages exchanging files (`lib/catalogue-io.ts`).

**14. Public ledger.** `/transparency` shows usage figures and each donation and expense. Evidence: 26 September entry; `routes/transparency.tsx`.

**Smaller touches:** distinct haptic rhythms for going live and being disconnected on the iPhone; a presenter reopened after a long break starts with nothing selected; pictures and videos are preloaded for the live and nearby sets.

No AI features were seen in the release notes or a keyword search of the source.

## Tech stack

**Confirmed**
- TypeScript, React 19, TanStack Start/Router/Query, Vite, Tailwind 4, Radix UI, Zustand.
- Local-first storage in IndexedDB via Dexie; BroadcastChannel between presenter and output windows.
- Supabase (auth, database with row-level security, realtime broadcast).
- Cloudflare Workers, R2 for media, Durable Objects with hibernating WebSockets.
- Resend (email), Stripe (donations), YouVersion Platform API and bolls.life (scripture).
- pdf-lib in a web worker, pdfjs-dist, html-to-image; Vitest and Playwright.
- iPhone app is a Capacitor shell with a native external-display plugin (separate repo `studio-liturgy/phyto-app`, per code comments); service worker offline cache.

**Inferred**
- The project was started from a Lovable template (initial `tanstack_start_ts` template commit, `@lovable.dev/vite-tanstack-config`, many "Changes" commits).
- AI coding tools are probably used in development (`CLAUDE.md` in the repo).

**Not checked**
- Licensing of the built-in song lyrics; the app was not run; transparency figures did not load in the fetched page.

## Sources

- https://phyto.live
- https://phyto.live/about
- https://phyto.live/updates
- https://phyto.live/transparency
- https://github.com/studio-liturgy/acts2-phyto (README, `src/content/updates-*.tsx`, source tree, git log)
- https://apps.apple.com/app/id6834818764 (link only, listing not read)
