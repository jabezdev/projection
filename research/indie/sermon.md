# Sermon

Sermon is a church presentation app for Windows 10/11 and macOS 11+ that puts song lyrics, Bible verses, announcements, presentations, photos, videos and timers on projectors and into OBS. The GitHub account behind it is AndreyYushchenko (profile name Andrii Yushchenko, Kyiv); the website speaks as "the Sermon team". It is closed source: the public repository holds only a README, releases, a Telegram announcement workflow and the website branch, with no licence file. It is advertised as free, with no account and offline use, and takes PayPal donations; the 0.7.0 binary also contains an unannounced paid tier, "Sermon Pro". Current version: 0.7.0-beta (2026-11-28). The first release was 2026-09-26.

Method note: besides public pages, the 0.7.0-beta macOS DMG was unpacked and its strings and symbols read. Nothing was run. Points marked "(binary)" show that code or text ships in the app, not that the feature is switched on or works.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-09-26 | 0.1.0-beta | Songs and songbooks (.sps/.spb, ChordPro, .txt), Bible search, media, playlists, timers, second screen, OBS Browser Source and obs-websocket, backups, 9 languages |
| 2026-09-29 | 0.2.0-beta | In-app updates, Pexels search, cross-faded video loops, library export/import |
| 2026-10-05 | 0.2.2-beta | One verse per slide, chorus after every verse, each song remembers its slide, quick list hotkey |
| 2026-10-08 | 0.2.3-beta | YouTube links, Zefania Bibles, "Hide from OBS" |
| 2026-10-11 | 0.3.0-beta | Self-repairing OBS address, text-only announcements |
| 2026-10-15 | 0.4.0-beta | PowerPoint, PDF, ODP and picture presentations |
| 2026-11-14 | 0.5.0-beta | Smarter pasted-song splitting, one text size per song, preview matching output |
| 2026-11-19 | 0.5.1-beta | Hidden screen stays hidden; better line balancing |
| 2026-11-25 | 0.6.0-beta | OpenLyrics, OpenSong, ProPresenter, SongSelect, SongBeamer import; light redesign; French; anonymous statistics; Telegram support |
| 2026-11-28 | 0.7.0-beta | Reference-typing Bible screen, verses per slide, several screens, five more Bible formats, song part labels |

Eleven releases in nine weeks, all flagged pre-release.

## Features (current version)

**Songs**
- Verses, choruses and bridge split into slides automatically; chorus repeated in singing order
- Songbooks with search by title, words or number; chords above lyrics; part labels
- Import: .sps/.spb, ChordPro, .txt, OpenLyrics, OpenSong, ProPresenter 4-6, SongSelect, SongBeamer

**Bible**
- Type a reference or a word; book and chapter buttons; whole chapter visible
- Verses per slide (number or Auto) with manual merge and split; second translation under the verse
- Formats: .spb, Zefania, OSIS, USFX, USFM, MyBible, e-Sword, theWord

**Media and presentations**
- Announcements (text only or over a background), photos, videos, looping backgrounds, YouTube links, Pexels search
- PowerPoint, PDF, ODP and images imported as one picture per slide, with operator notes

**Show control**
- Service playlists, quick list, keyboard and clicker, rebindable hotkeys, pause and hide
- One monitor or all monitors
- Clock, countdown, stopwatch, days-to-event, messages, dial styles, scheduled start

**Stream, data, UI**
- OBS Browser Source page, scene switching, stream-only hide
- Manual and automatic backups, library export/import
- Website library of 10 songbooks and 13 Bible translations for download
- Ten interface languages; light, dark and automatic themes

**Phone remote (binary; website says "coming soon to the App Store")**
- iPhone/iPad "Sermon Remote": slides, songs, Bible, playlists, timers, video control, uploads, preacher messages

## Innovative ideas

### 1. OBS connection that repairs itself
Once connected over obs-websocket, Sermon rewrites the URL in OBS's Browser sources when the router changes a computer's IP. If OBS itself moved, it searches the local network for hosts answering on the OBS port. Evidence: 0.3.0 notes, the OBS guide and privacy page; `ObsClient::discoverObs` and `applyDisplayUrl` (binary).

### 2. Separate "hide" for the stream
"Hide" next to OBS removes slides from the stream and stops scene switching while the projector keeps showing. A "Between services: Nothing" setting makes the OBS page transparent so the camera shows through. Evidence: 0.2.3 and 0.3.0 notes, OBS guide.

### 3. Per-song resume position and three-state slide marks
Each song returns to the slide it was left on, even after hiding the screen or restarting (0.2.2). Marks distinguish the slide on screen, the one shown before it, and where you left a song (0.6.0). The same marking was applied to Bible verses and presentations. 0.2.3 notes that songs start from slide one on each launch, so persistence across restarts appears to have changed.

### 4. Quick list that prepares instead of projecting
A hotkey (Ctrl+L) drops the selected song into an ad hoc list in the live panel. Clicking an entry only opens it with its slides; a separate play button puts it on screen, resuming from the remembered slide. This suits unplanned song requests during a service (0.2.1, 0.2.2).

### 5. Typography rules tuned for hymn books
The text size is set from the longest slide so it stays the same through a song. Long lines wrap only when that makes words noticeably larger, and then into even halves. Part labels sit apart so lyrics do not move between slides, and a "* * *" end mark tells the congregation the song is over (0.2.1-0.7.0).

### 6. Unmarked pasted lyrics are interpreted
If only the chorus is labelled (in English, Russian or Ukrainian), every other paragraph becomes a verse with the chorus repeated after each. "1.", "2." mark verses and "0." marks the chorus, a songbook convention (0.5.0).

### 7. Seamless video loop maker
The user trims a clip and cross-fades its end into its start (0.2.0). The binary has a `VideoLoopAnalyzer` with `bestLoop` and `filmstrip`, which suggests it also proposes loop points. The OBS page reproduces the cross-fade with two stacked video elements, including the audio volumes (binary).

### 8. YouTube as a library item
A pasted link plays on the projector without saving the video; yt-dlp is fetched on first use (0.2.3). OBS gets a YouTube embed instead of a relayed file (privacy page, binary).

### 9. On-demand office converter
PDF works out of the box. For PowerPoint and ODP the app uses installed PowerPoint, otherwise offers to download LibreOffice once into its own folder. This keeps conversion local and adds the converter only for those who need it; slides become static pictures (0.4.0).

### 10. Preacher role on the phone remote (binary, unannounced)
Paired devices have roles: a "preacher" sees the slides and timer and writes messages to the operator but cannot control the show, and the operator can reply. Pairing uses a `sermonremote://pair?host=…&port=…&pin=…` link, and the code includes QR generation, a device list and per-device modes. The remote can also upload files to the computer.

### 11. Library meant to be filled by users
The site hosts ready-to-load songbooks and Bibles, mostly Russian and Ukrainian hymnals, and invites churches to send files in any format for the team to convert. A Telegram bot is told about each new release by a GitHub Action and announces it to subscribers.

### 12. Freemium gating (binary, unannounced)
Strings describe a 14-day trial, a licence key, and "Sermon Pro" unlocking the phone remote, custom and video backgrounds, timers and countdowns, chords on screen, a second Bible translation, OBS scene switching, YouTube, Pexels search and loop settings, plus limits on imported presentations, photos and videos. OBS Browser Source output is stated to stay free. No price was found, the website does not mention Pro, and it is unknown whether 0.7.0 enforces any of it.

## Tech stack

### Confirmed (from the 0.7.0 macOS binary)
- C++ with Qt 6.11.2 Widgets (Core, Gui, Network, Sql, Svg, Multimedia, Concurrent); universal arm64 and x86_64
- SQLite, with tables `items`, `playlists`, `playlist_items`, `song_collections`, `bible_books`, `bible_verses`. Songs and other content share the `items` table, told apart by `type`
- PDFium for PDF rendering; FFmpeg libraries under Qt Multimedia; qrcodegen
- Built-in HTTP server (default port 8090): `/display` is a generated HTML page that long-polls `/state` and reloads on change; `/api/remote/*` serves the phone app
- Own obs-websocket client
- Mixpanel (EU endpoint, `ip=0`) for usage statistics with an install id
- External tools fetched on demand: yt-dlp, LibreOffice. Updates read from the GitHub Releases API
- Website on GitHub Pages; the release notifier calls an endpoint hosted on Vercel

### Inferred
- The Windows build is the same Qt codebase (the binary also names `pdfium.dll`); its installer was not inspected
- Licence activation goes to a small web API, possibly on the same Vercel project
- Bundle identifiers or data from an earlier name ("Gather") are migrated, judging by `gather.db` and `OldNameMigration`

## Caveats

- The privacy page (dated 2026-10-12) says there is no analytics and no usage statistics. The 0.6.0 release added anonymous statistics (opt-out in Settings), and the binary sends events to Mixpanel. The page is out of date.
- Neither installer is code-signed; macOS support is described as experimental.
- No source, tests, licence or issue history to judge quality; the repository had no stars or issues on 2026-12-03. The 0.7.0 assets had about 70 Windows and 37 macOS downloads.

## Sources

- https://github.com/AndreyYushchenko/Sermon-Releases
- https://github.com/AndreyYushchenko/Sermon-Releases/releases
- https://github.com/AndreyYushchenko
- https://andreyyushchenko.github.io/Sermon-Releases/
- https://andreyyushchenko.github.io/Sermon-Releases/changes/
- https://andreyyushchenko.github.io/Sermon-Releases/obs/
- https://andreyyushchenko.github.io/Sermon-Releases/library/
- https://andreyyushchenko.github.io/Sermon-Releases/privacy/
- https://github.com/AndreyYushchenko/Sermon-Releases/releases/download/v0.7.0-beta/Sermon-0.7.0-beta.dmg (static inspection)
