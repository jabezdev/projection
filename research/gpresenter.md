# G-Presenter (gpresenter.com)

Researched 2026-12-02 from the public site (home, background-loops, terms, privacy, donate) and every release note at github.com/mel0620/g-presenter-releases (65 releases, v1.0 on 2026-03-26 to v1.16.2 on 2026-12-01, plus beta tags up to v1.16.5-beta).

Offline worship presentation software for Windows. Built by one developer in the Philippines (Rommel Cuneta, GitHub `mel0620`), who serves on a church media team. No account and no subscription. There's a free tier, and Pro is a one-time licence bound to one PC, with a 15-day trial.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-03-26 | 1.0 (tag 1.1.0) | Song library, service builder, KJV/ASV/Tagalog, XML Bible import, side-by-side Bible, media library, countdown, phone remote, Wi-Fi multi-display + stage, import/export, PowerPoint import, OBS browser-source overlay (lower third, full screen, subtitle) |
| 2026-04-10 | 1.1.1 | Auto-update from GitHub |
| 2026-04-11 | 1.1.2 | Section jump keys (1–4, C, P, B, T, I, O, E), rehearsal mode, PowerPoint via COM with LibreOffice fallback |
| 2026-04-14 | 1.1.3 | Song "Edit All" as text, hide Bible version, PowerPoint on remote and stage, OBS URL builder |
| 2026-04-23 | 1.1.4 | Slides library (deck editor), per-character rich text, outline, song backgrounds, stage renders full slides, 21-item performance pass |
| 2026-05-07 | 1.1.43 | Atomic SQLite writes, antivirus-aware errors, diagnostic log |
| 2026-05-22 | 1.1.44 | Per-line text bands, WYSIWYG tiles, real next-slide on stage, song templates, help in 12 languages |
| 2026-05-27 | 1.1.45 | Live song edit without jumping, hide lyric backgrounds on stage |
| 2026-06-02 | 1.1.46 | Wired (HDMI) stage display, output monitor picker, clock mode, red overtime, rolling DB backups, corruption recovery |
| 2026-06-15 | 1.1.47 | Foreground image, multi-image slideshow, PDF import, remote Bible pickers, Italian (14 languages), data-loss fix |
| 2026-06-19 | 1.1.48 | Accent themes, MP3 player modes |
| 2026-07-01/03 | 1.1.49–51 | Browser slides (web, YouTube, vdo.ninja), interactive Canva, grouped Scripture, italic |
| 2026-07-17 | 1.2.1 | Camera items and camera backgrounds, vMix overlay, deck lists |
| 2026-07-24 | 1.3.3 | NDI as camera input, CSS background loops + downloadable packs, gradients, F1–F7 tabs |
| 2026-07-26/31 | 1.3.6–1.4.1 | Full backup as `.gpbackup` ZIP (ZIP64) with local files and Bibles |
| 2026-07-31 | 1.4.0 | Side-by-side Scripture browser, message/countdown toggle on stage |
| 2026-08-06 | 1.4.2 | Max lines per slide for Scripture ("Part 1 of 3") |
| 2026-08-25 | 1.5.0 | Text boxes, slide groups, service order groups, background transitions, word/line/letter animations |
| 2026-08-26 | 1.5.1 | Saved color swatches |
| 2026-09-03 | 1.6.0 | Prism Slate icon theme, song title/author credit on output, title-first search |
| 2026-09-16 | 1.7.0 | Deck text boxes and movable images, media zoom, Scripture formatting |
| 2026-09-26 | 1.8.0 | Text glow, countdown designer + templates, persistent PINs, custom aspect ratios, video on wireless displays |
| 2026-10-07 | 1.9.0 | Getting Started tour, Quick Overlay (static/scrolling) |
| 2026-10-17 | 1.9.2 | Remote zoom/pan/pinch, shared presentation clock for video sync |
| 2026-10-28 | 1.10.0 | TXT song import/export, local folders without import, interface scale |
| 2026-11-03 | 1.11.0 | Editor redesign, Group view, section colors, chords + Nashville + live transpose, remote rebuilt as a control deck, remote ↔ operator chat, 6 wireless displays |
| 2026-11-06 | 1.11.3 | CPU vs GPU video decoding setting |
| 2026-11-10 | 1.12.0 | PowerPoint animations recorded as video, custom stage layouts, countdown and stage from the remote |
| 2026-11-14 | 1.13.0 | Background adjust (brightness/contrast/saturation/hue), fit modes, In/Out text animations, drag-to-place countdown |
| 2026-11-17/18 | 1.13.2–3 | Graphics processor picker; stage runs in its own process |
| 2026-11-20 | 1.14.0 | Several verses per slide, up to 4 wired stage screens, chord-set view, band notes, lower-thirds designer, custom shortcuts |
| 2026-11-20/21 | 1.14.1–2 | Free Bible import, selective export/import with copies |
| 2026-11-23/24 | 1.14.3–5 | 10 more lower-third styles, stage layout styling, camera behind verse, backup restore and locks |
| 2026-11-25 | 1.15.0 | Ctrl+F quick search, multiple arrangements per song, firewall detection |
| 2026-11-26/30 | 1.16.0 (+6 betas) | NDI output, media drawer, preview-before-live, linked song templates, Lyrics Flow, audio routing, camera on wireless displays |
| 2026-12-01 | 1.16.2 | NDI audio, sound on wireless displays and OBS |

Patterns:
- Ships a release every 2–5 days, often several a day, with a beta update channel since 1.11.
- Starts broad and shallow, then deepens each area: lyrics → per-line bands → text boxes → animations → In/Out. Stage display: text → full slide → wired → layouts → 4 screens → NDI.
- Most fixes are about sync between surfaces (output, preview, stage, remote, LAN displays) and video timing. They come from a browser-per-surface design.
- Data safety came early and keeps returning: atomic writes, rolling backups, corruption dialog, locked backups.
- Release notes are written for operators, in a "what you'll notice on Sunday" voice. Early ones show engineering detail (test counts, chunk sizes) that later ones drop.
- Test suite grew from 293 (April) to 382 (May) unit tests.

## Features (current, v1.16.2)

### Service order and presentation tab
- Items: song, slide deck, Scripture (single, multi-verse, grouped), image, video, local media, CSS loop, color, PowerPoint, PDF, browser page, camera, blank, countdown.
- Named groups in the service order (Worship Set, Sermon), collapsible, with one-item groups and drag in/out; shown on the remote.
- Drag and drop with a drop line; reordering never changes the live slide.
- Duplicate a presentation (songs shared, not copied); rename.
- Preview before live for media, web, camera and blank (silent, marked PREVIEW); Go Live button or Shift+L. Songs, decks, PowerPoint and Scripture go live slide by slide.
- The audience screen stays black at startup until the first Go Live.
- Slide views: Grid, List, Group (by song section, colored headers); slides per row 2–10; resizable preview and service columns; Ctrl+B hides the service panel.
- "Up Next" under the preview, or switch it to watch any wired stage screen live.
- Operator Notes tab saved with the service.
- Media drawer under the slides (M): videos, pictures, loops, colors, templates, local folders; click to put behind the words on every screen, + to add, drop onto a slide to set its background.
- Live zoom and pan on images, PDF and PowerPoint pages; remote follows.
- Blank (Shift+B), hide lyrics/Scripture (Shift+H), rehearsal mode (Shift+R).
- Lyric section jump keys, customizable, with your own section names.
- Song title and author credit in a corner of the output (one or two lines, size, opacity, color; fades between songs).
- Logo or watermark in any corner.

### Songs
- Library search ranked title first, then author/tag, then lyrics; tags; select mode with checkboxes.
- Sections: Verse 1–n, Chorus, Pre-Chorus, Bridge, Tag, Intro, Outro, Ending, Interlude, Refrain, Vamp, Post-Chorus, Instrumental, Breakdown, Turnaround, Hook, Chorus 2, Bridge 2; colors per label; your own names.
- Paste Lyrics and .txt import detect headings in many languages ("Verse 1", "1 Verse", "Chorus x2", "Куплет 1").
- Slide groups (Ctrl+G), collapsible, add a whole group to the custom order.
- Arrangements: any number per song ("Full", "Bridge + Chorus") plus Original; switch in the service order or from the remote; the live slide stays.
- Edit All: the whole song as text, one paragraph per slide.
- Lyrics Flow: edit the open song as text while live; blank line = new slide, `[Verse 1]` names a part; re-split into 1–4 lines per slide keeping formatting and chords; undo/redo.
- Editor: Style, Motion and Notes tabs; split slide (Alt+Enter), add (Ctrl+Enter), duplicate, undo/redo for typing.
- Text: font, size, color, bold, italic, underline, case (UPPER, Capitalize, Sentence, lower), letter spacing, line height (negative allowed), shadow (soft/medium/strong), glow, outline (1–8 px), text background bands (fit each line, widest line, full width). All apply to selected words, a text box or the slide.
- Text boxes anywhere on the slide, each with its own font, color and animation; guides, nudge, Ctrl+D.
- Apply to all slides by part: text, shadow, glow, outline, background.
- Saved color swatches shared by every editor.
- Backgrounds: color (presets, transparent), gradient (linear/radial/conic, 2–4 stops), image, video, loop, camera, browser; Apply to this/selected/all slides; adjust brightness, contrast, saturation, hue; fit (inherit, fit, cover, stretch); foreground image.
- Background transitions: none, fade, dissolve, 0–2 s; set globally or per slide.
- Text animations In and Out, separate timing: fade, zoom, word fade, word rise, line reveal, type on, character cascade; speeds from 0.15 s to 1.5 s.
- Auto-advance per slide; can be disabled globally.
- Song templates: thumbnail in its real look, linked songs (edit template → every song changes), unlink, Original, template editor with sample words, ordered list with usage counts, travel with exports.
- 16 public-domain starter hymns with chords.

### Chords (Pro)
- Chord Editor: `[G]Amazing [C]grace` pinned to words; any chord (Bbmaj9, F#m7b5, C6/9, slash chords); suggestions from the song's key.
- Nashville numbers with a song key (minor keys via relative major).
- Paste a chord sheet with chords above words, or inline; "Key: B" read from the sheet; chord-only paragraphs become intro charts.
- Transpose in the editor (spelled for the new key) and live transpose for this service only, from the operator or the remote.
- Slash chords transpose however they are written (D/f#, B♭/D, (G/B)).
- Chord sets per part ("Verse: E B G#m A"), filled from chords or a sheet.
- Notes for musicians on wordless slides ("Band only, build up").
- Chords only on stage screens and remote, never on the audience output or OBS.
- TXT export in ChordPro style with the key.

### Slide decks
- Library with tags and search; full-screen deck editor matching the song editor.
- Text boxes, bullet and numbered lists, movable images, foreground image.
- Insert Scripture as slides (one per verse or combined).
- Batch of images → one slide per image.
- Auto-advance timing for slideshows.

### PowerPoint and PDF
- PowerPoint import through installed PowerPoint (COM), falling back to LibreOffice (three export strategies).
- Slides come in as pictures; animations and transitions (Push, Fade, Morph) are recorded as short videos played click by click.
- PDF import: pages rendered to images and cached.
- Import several files at once; progress shown per page.

### Bible
- Bundled KJV, ASV, Ang Dating Biblia 1905.
- Zefania XML import, free since 1.14.1, several at once, UTF-16 and ISO-8859-1, reasons when a file fails (zipped, OSIS, broken); red-letter text; your own order of versions.
- Browse by book/chapter/verse, Old/New filters, side-by-side browser.
- Compare two or three versions, side by side or stacked.
- Multi-verse slides (Shift/Ctrl+click) with references cited as picked ("5:1, 5, 7").
- Max lines per slide splits long passages ("Part 1 of 3").
- Formatting: font, size, color, alignment, line height, spacing, shadow, background (color, gradient, media, loop, camera), verse numbers as superscripts, hide version name.
- A verse stays up while other items are previewed.

### Media
- Images (JPG, PNG, GIF, WebP), video (MP4, M4V, MOV, WebM), 50-upload library plus linked local folders without import.
- Sort newest, oldest, largest, name; filters; new local files appear on their own.
- Colors tab: worship-lit solids and gradients, editable presets.
- 24 built-in CSS loops plus 66 downloadable loops in 17 categories; imported packs (Pro).
- Pexels stock photos and videos (Pro).
- Hour-long videos, seek anywhere, hours on the clock; warns when a video can't keep up (HEVC phone videos, above 1080p30).
- Video decoding CPU or GPU; graphics processor choice on laptops.

### Browser and camera
- Browser items: any site, YouTube, Canva, vdo.ninja; interactive mode; arrow keys forwarded to the page; refresh across all surfaces; mute.
- Browser page as a lyric or countdown background.
- Cameras: webcams, USB capture, NDI virtual input; as a slide or behind lyrics, Scripture or countdown; fade with the background transition; sent to wireless displays over the network; audio mute.

### Countdown
- Modes: duration, target time, current clock.
- Overtime counting up in red; colors white → orange (30 s) → red pulse (10 s).
- Title, timer and subtext: drag to place, resize on the preview, edit in place, multi-line, left/center/right.
- Fonts, glow, background (color, gradient, image, video, loop, camera, browser), its own fit.
- Saved designs as templates.
- Show on output, stage, or both; add or remove time from the phone.

### Audience output
- Opens fullscreen on the remembered projector; recognizes it after unplug or renumbering; asks once with several displays.
- Never covers the operator screen; with no projector it opens as a window and says why; "Detect displays" explains Windows mirroring.
- Steps aside on unplug, returns on reconnect; a new screen never takes over a live output.
- 16:9, 4:3, more presets and custom aspect ratio.
- Quick Overlay: static or scrolling announcement over output, preview and stage mirror; speed, size, colors, opacity, position, loop, separators; editable while showing.
- App refuses to quit while output or stage is open; screen never sleeps; single instance.

### Stage display
- Wired: up to 4 monitors, each named ("Band", "Vocals"), with its own layout and chord mode (off, letters, numbers).
- Wireless: phones and tablets by PIN, each choosing its own layout, chord notation and chord visibility.
- Mirror or stage mode.
- Layout editor: current slide, next, full song (following, or as written), chord set, message, countdown, notes, clock, song info, up to 6 text parts; snap to percent and center guides.
- Per-part styling: font, caps, spacing, outline, shadow, vertical alignment, box color/opacity/corners/border, fill the box; layout background, default font, margin; recommended values.
- Starter layouts: Standard, Vocalist, Band with chords, Speaker, Phone; sketches on hover.
- Switch layouts from the presentation tab in one click.
- Next names the next song; "Verses 16–18 of 36"; next verse while Scripture is live.
- Messages with alignment and size; quick messages; auto-clear when emptied.
- Presenter notes with their own font size.
- Clear lyrics formatting option (plain bold white, Normal or Uppercase); hide lyric backgrounds.
- Separate process so stage video doesn't slow the projector.

### Remote (phone/tablet browser, Android companion app)
- QR code + persistent PIN, network picker; up to 4 devices.
- Control deck of large tiles: previous/next, blank, hide lyrics, zoom, live badge, key up/down/reset, Standard/Nashville.
- Service order tiles ("Skip to Romans 8:28"), slides grid with thumbnails that follows live, Bible search and pickers, lines per slide.
- Arrangement picker, countdown control, stage screen management (add, name, monitor, layout, chords), audience output on/off and monitor.
- Video plays in step using a shared presentation clock with drift correction; zoom, pan, pinch.
- Chat with the operator: quick phrases (Repeat the chorus, Go to the next song, Hold this slide, Blank the screen, Mic issue), delivery status, unread counts; operator gets a chime, a pop-up and quick replies (Ready, On it, Not yet, Which song?).
- Language picker; works on old iOS Safari.

### Broadcast and streaming
- OBS/vMix browser-source overlay URL carrying only the PIN; old URLs keep working.
- Lower-thirds designer: 16 styles (Classic Bar, Accent Strip, Floating Card, Reference Tab, Minimal, Subtitle, Cinematic, News Split, Top Rule, Light Card, Elegant, Bold Band, Sunset Band, Ocean Card, Midnight Strap, Emerald Pill); separate looks for lyrics and Scripture; gradient or fade boxes, accent, border, reference beside or in a tab; In/Out animations; preview over your own still; saves update every source live.
- Multi Display link as an OBS or vMix browser input, with `&audio=1` for sound.
- NDI output (Pro): audience output, transparent overlay, each stage screen; per-source name, 720p/1080p/4K, 25/30/50/60 fps; receiver status; one frame a second when idle; video sound optional; bundled NDI runtime.

### Audio
- Floating MP3 player: playlist kept on disk, drag to sort, seek, loop one, loop all, shuffle, volume, mute.
- Audio routing (Pro): audience sounds and MP3 player to separate devices; test chime; falls back to the default device on unplug.
- One audio source at a time across preview and output; preview plays sound when the output is closed.
- Sound on wireless displays per device.

### Data and safety
- SQLite written atomically (temp file + rename) with retries for antivirus locks.
- Automatic backup on every start: last five plus one from an earlier day; lock any of them; restore with restart; database size shown.
- Corruption dialog at startup: restore latest backup, reset (keeping the bad file), or quit.
- Diagnostic log with rotation and an "Open log" button; errors mapped to advice (antivirus, admin, disk full).
- Full backup `.gpbackup` (ZIP64) with local media and imported Bibles.
- Selective export of songs, decks, media and presentations as ZIP or JSON; a presentation carries everything it uses.
- Import: skip, override or keep both as copies; cancel; summary of what was added.
- TXT import/export of songs.

### App and settings
- 14 languages (English, Spanish, Italian, Portuguese, Tagalog, Korean, French, Chinese, Hindi, Arabic, Indonesian, Tamil, Russian, Ukrainian); most machine-translated.
- Themes and accent colors; Prism Slate icon theme (color per kind).
- Interface scale with Ctrl +/−/0.
- Custom shortcuts: up to four keys per action, conflict prompts, reserved keys refused; F1–F7 tabs, F2–F5 focus search; Ctrl+F quick search for songs and Scripture; Ctrl+O output, Ctrl+M remote, Ctrl+D multi display, Ctrl+Shift+O overlay, Ctrl+Shift+M chat.
- Getting Started tour on empty installs; searchable Help & Features (`?`).
- Firewall detection for remote, displays and NDI with one-click Allow.
- Auto-update with stable and beta channels.
- Windows 10+ 64-bit, 4 GB RAM minimum, 8 GB and a dedicated GPU recommended.

### Licensing and business
- Free tier vs Pro (one-time, per device, v1.x updates). 15-day trial.
- Pro: stock media, MP3 player, remote chat, countdown/stage controls, custom stage layouts, Nashville chords, presenter notes, Quick Overlay, countdown designs, logo, loop import, broadcast overlay, NDI, audio routing, camera, browser slides (the site's lists contradict each other on some of these).
- Offline signed key tied to a hardware ID (MAC + CPU fingerprint, survives MAC changes); bought by emailing the ID; GCash, Maya, InstaPay, Buy Me a Coffee.
- Community on a Facebook group.

## Tech stack

Confirmed from release notes and downloads:
- **Electron** (notes say minimum Electron 41, Chromium 134), Node.js 22, packaged by electron-builder (`G-Presenter-Setup.exe` ~100 MB plus `latest.yml`), electron-updater with a beta channel.
- **Vue 3** with Vite (manual chunks, lazy-loaded editors), `@vueuse/core`, Iconify with Font Awesome 6 icons (Nuxt/Iconify mentioned), `qrcode`.
- **SQLite via sql.js** (WASM, in memory, saved to disk atomically); media blobs in IndexedDB, later moved to file paths; settings in localStorage.
- Every surface (output, preview, stage, remote, LAN displays, OBS) is a web page. Windows talk through `postMessage`; LAN clients long-poll a local Node HTTP server every 200 ms.
- Video is HTML `<video>` synced by a shared clock; cameras use `getUserMedia`; NDI input came through NDI virtual webcams, NDI output through the bundled NDI runtime.
- Loops and animations are CSS. Fonts are found by reading the Windows registry.
- PowerPoint through COM automation, LibreOffice as fallback; PDF pages rendered to images.
- Website: Next.js with Turbopack on Netlify; Firestore download counter; releases on GitHub.
- Developer background: mostly Vue repos; other apps include an OBS remote dashboard and `g-monitor-talkback`.

Costs visible in the notes: no ASIO, web slides only on the default sound device, and the stage display moved to its own process to stop video stalls.

## Sources

- https://gpresenter.com/
- https://github.com/mel0620/g-presenter-releases/releases
- https://github.com/mel0620/g-presenter-releases/releases/latest/download/latest.yml
