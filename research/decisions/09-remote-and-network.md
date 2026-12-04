# 9. Remotes, APIs, control protocols, integrations and chords

## 9.1 Phone/tablet remote: how it connects

### Option A: LAN, native app with discovery
- **EasyWorship Remote** (iOS, Android, Apple Watch): Bonjour (must be installed on Windows), pairing + lock icon for Full Control.
- **ProPresenter Remote** (iOS/Android/Mac; included with subscription; separate control and observe passwords; Remote Classic for ≤ v20).
- **MediaShout Remote** (iOS only, UDP ping on 1818 then TCP).
- **ZionWorx Remote** (Controller and Viewer modes; multiple controllers stay in sync; v5 adds QR web remote).
- **Holyrics app** (US$0.99 iOS; counted against Plan device limits; FAQ about router client isolation).
- **FreeShow Remote** (React Native; iOS, Android, Android TV/Fire TV; Bonjour + QR).
- **Quelea** Mobile Remote, Mobile Lyrics, Stage Mode apps (auto-detect server on port 50015).
- **Church Presenter** apps (35 languages, no account; QR pairing) with **standalone mode**: phone copies songbooks and Bibles over Wi-Fi once, then presents to a TV by AirPlay/Cast/HDMI without a computer.
- **Lyricue Remote for Android** (dead), Slovo tablet/remote/preacher apps, Diatar remote (MQTT).

### Option B: LAN, web page served by the desktop app (no install)
- **OpenLP:** HTTP 4316 + WS 4317, QR in settings, Angular web remote updated separately, optional auth (defaults `openlp/password`, off), SSL with external certs.
- **FreeShow:** RemoteShow 5510 (password; phone and tablet layouts mirroring the app), StageShow 5511, ControlShow 5512 (clicker + Draw), OutputShow 5513 (live video + Opus audio to phones), max 10 connections default.
- **Quelea:** Mobile Remote 1112 (password), Mobile Lyrics 1111 (CORS for overlays).
- **G-Presenter:** QR + persistent PIN, up to 4 devices; big tiles; operator chat with quick phrases ("Repeat the chorus", "Mic issue") and quick replies; old iOS Safari works.
- **SoftPresenter:** HTTPS on 4316, 10+ char password; programs pair with a 6-digit code valid 2 minutes and can only run the show unless `--editing`.
- **LyricDisplay:** 6-digit join code regenerated each launch; 5 failures lock the IP 15 min; 24-hour JWT per role; phones can submit **lyric drafts** for operator approval.
- **CEF Lyrics:** 6-digit PIN pairing, per-device 256-bit token stored hashed, revocable; phones upload media and run full backups with console approval.
- **ProjectOn:** Flask on 15171, `/remote`, `/mremote` (96 px buttons), `/stage`; no auth; "Block Remote Inputs"; loads Socket.IO from a CDN (needs internet).
- **SongShow Plus:** PWA on port 55000, register to user/org or anonymous with token (Silver).
- **Big Screen:** the whole control surface is a PWA.
- **Worship Deck:** 6-digit code, 60 s lifetime, allow-listed intents, server replays last state on reconnect.
- **Cantara 3:** the real console component runs on the presenting machine and streams DOM patches to `/console` (Dioxus LiveView).

### Option C: through the vendor cloud
- **WorshipTools:** remote and stage apps connect through the account, not the LAN; "do not need to be on the same network"; Pro required.
- **Proclaim Remote:** team members only; Local Wi-Fi mode with internet fallback; editing in the remote (Pro, 2026); **annotations drawn on the audience screen**.
- **theopenpresenter:** web remote by login or public project link; Studio peers discover over mDNS; iroh tunnel for remote access without port forwarding.
- **Holyrics** internet relay with API key (Plan).

### Option D: no remote
- PraiseBase, Praisenter, EpicWorship, Worship.net, OpenWorship-inno8, SoftProjector, VideoPsalm (listed as "coming soon"), SongPro, Crater Qt (view-only TV cast; remote settings greyed).

### Control safety models
| Model | Products |
|---|---|
| Open on LAN | ProjectOn, Datasoul remote displays (Java serialization, no auth), Gods Assembly Songbook (open CORS) |
| Password/PIN | OpenLP, Quelea, ProPresenter (control vs observe), SoftPresenter, G-Presenter |
| Short-lived pairing codes + tokens | LyricDisplay, CEF Lyrics, Worship Deck, SoftPresenter programs |
| Operator approval per action | Church Presenter (per-device allow/block, permissions: control screen, add/remove schedule, go live, upload) |
| Roles | Sermon preacher role (sees slides/timer, messages operator, can't control), EmetPro preacher Q&A (one-tap replies, delivered/seen/answered), FreeShow profiles |
| Targeted control | Cloud of Worship: a request names one device; only a session with an open projector advertises as host; one-way |

### Remote features beyond next/prev
- Draw/annotate on output: FreeShow ControlShow, Proclaim, Church Presenter (operator approves), theopenpresenter (pencil/highlighter/laser).
- Upload photos/files from phone: Church Presenter, CEF Lyrics, Sermon.
- Transpose from phone: G-Presenter, theopenpresenter musician view.
- Messaging operator ↔ phone: G-Presenter chat, EmetPro console ↔ preacher, Sermon preacher role.
- Watch output on phone: FreeShow OutputShow, ZionWorx Remote Viewer, Crater TV cast (MJPEG ~12 fps, switches to `<video>` for video).

## 9.2 Computer-to-computer
- **Follower machines:** EasiSlides multicast (Windows→Windows, no video/audio), Datasoul remote displays, Worship Him Power (control up to 3 PCs), ProPresenter **Network Link** (peer group, no master), EasyWorship MIDI sync of several machines (rtpMIDI), SDB2 MQTT "rooms" with retained state, ClearStage "universal output" (drive another PC's screens; target opts in with PIN), Lyricue (MySQL shared; same paths needed), OpenWorship Screen Mirror host/guest.
- **Virtual displays as streams:** OpenWorship (8 app-only monitors watched in a browser or MP4; push to TVs via Cast, DLNA, Roku, AirPlay).

## 9.3 Control APIs and protocols
| Protocol | Products |
|---|---|
| HTTP/REST | ProPresenter (HTTP/JSON + raw TCP JSON lines), FreeShow (REST 5506, 165 actions), OpenLP (API v2), OpenSong Automation API (8082, slide JPEG endpoints, vmix format), Proclaim App Command API (port 52195 fixed; default password `proclaim`), Holyrics API Server (231 actions with sha256 token scheme, per-token permissions), Church Presenter (Ktor 8765; 2,200-line API doc), Quelea (`/transpose`) |
| WebSocket | FreeShow 5505, OpenLP 4317, Church Presenter |
| OSC | FreeShow 5505, LyricDisplay (19 addresses, allowlist, rate limiter, feedback port), SongBeamer (UDP 10023, X32-style `/xremote` subscriptions) |
| MIDI | ProPresenter, EasyWorship (subscription; trainable cues; Prime, Playback, Ableton), Proclaim (in: notes/CC/PC; out: lighting scenes; Ableton automation), WorshipTools (USB, 5-pin, network MIDI; learn mode), FreeShow (notes + CC; channel map: Ch1 show, Ch3 clear…), LyricDisplay (10 s MIDI learn), SongBeamer, Holyrics (MIDI Time Code) |
| MQTT | SDB2, Diatar (with account API) |
| CLI | SoftPresenter `sp` (JSON replies via local socket), Lyricue `lyricue_remote` |
| Command socket | Lyricue line protocol (`query` SQL→JSON, `display`, `osd`…) |
| HID | FreeShow raw HID triggers (pedals, surfaces) |
| Scripting | Holyrics JavaScript (ES5.1 Nashorn; triggers, rules, modules, startup scripts), SongBeamer Pascal-style `.sbpas`, FreeShow actions/conditions, ProPresenter macros, SoftPresenter macros, MediaShout plug-ins |
| Show control | ProPresenter DMX, CITP, AMP, GlobalCache, RossTalk, SMPTE timecode; FreeShow LTC/MTC; Proclaim Philips Hue; SongPro RS232 projector control; OpenLP PJLink |
| MCP for AI | SoftPresenter `sp mcp` (Off / Prepare / Prepare and run screens), Anthem `anthem-mcp`, OpenWorship MCP pack |

## 9.4 Stream Deck and button panels
- **Native plug-ins:** ProPresenter, EasyWorship (Mini/XL), Proclaim (Stream Deck Store).
- **Bitfocus Companion modules:** FreeShow (official), EasyWorship, OpenSong (third party), Church Presenter (native Companion Satellite with live status).
- **Via OSC/MIDI/CLI:** LyricDisplay, SongBeamer, SoftPresenter.
- **Clickers and pedals:** EasyWorship hotkeys and AirTurn, MediaShout button remap (7.7.1), WorshipTools Bluetooth pedal, theopenpresenter EVIOCGRAB clicker on screen computers (Linux), Quelea Android volume rocker.

## 9.5 Planning and church-management integrations
| Integration | Products |
|---|---|
| Planning Center Services | ProPresenter (deep: placeholders, attachments, arrangements from sequences, upload back, PCO Live timers), Proclaim (items, chords, durations), FreeShow (plans 1 week ahead, chord charts, PCO Live), OpenLP plugin, Quelea (OAuth2, attachments), SongShow (match by CCLI), Holyrics, theopenpresenter, Church Presenter (church's own free PCO credentials; read-only) |
| Other planners | Elvanto/Tithe.ly (Quelea, Proclaim, Big Screen), WorshipPlanning.com (Proclaim), ChurchSuite, MyWorshipList (theopenpresenter), ChurchApps/B1 + Lessons.church + OnStage + AmazingLife (FreeShow), TimelyChurch (SoftPresenter, hidden until API ships), asaph/LouveApp/Voluts (Holyrics), generic REST endpoints (OpenWorship-inno8), protocol links + polled JSON (LyricDisplay) |
| Own planning product | EasyWorship Planning beta (agenda, roster, setlist; not in one-time licence), WorshipTools Planning (real-time sync), Holyrics teams/roles grid |

## 9.6 CCLI and licensing integrations
| Capability | Products |
|---|---|
| SongSelect search/import in app | ProPresenter (Advanced subscription), EasyWorship (subscription), MediaShout, Proclaim (ChordPro needs Premium), SongShow Bronze, WorshipTools (admin), SongBeamer (contract + update entitlement), Worship Him, OpenLP (in-app browser) |
| Auto-reporting | ProPresenter (once per day per song; colour status), EasyWorship, MediaShout (confirmation window), Proclaim, SongShow, WorshipTools (copyright + streaming licences), SongBeamer AutoReport |
| File import only | FreeShow, Quelea (USR removed 2020), ProjectOn (Cloudflare blocks in-app login), PraiseBase, Lyricue, VideoPsalm, ZionWorx (v5 one-click) |
| Usage log for manual reporting | FreeShow JSON, Lyricue audit table, OpenSong activity log, SongPro (shown > 50 s; separate DB; reminder 28 days before licence due), SDB2 (counted after 60 s), PraiseBase statistics |
| Other societies | SongBeamer VG Musikedition quarterly Excel; SDB2 "collecting society" |
| Partner API closed | OpenWorship notes CCLI retired new partner sign-ups; FreeShow FAQ says CCLI restricts to paying commercial apps |

## 9.7 Other integrations
- **Music services:** MultiTracks.com (ProPresenter, Proclaim Chart Pro), Loop Community/Prime (WorshipTools Loop Connect: "Import a setlist. Get finished slides."), Musicademy split tracks (ZionWorx vocal mix slider), Spotify (FreeShow control, theopenpresenter playlist import), Ableton Live (Proclaim, EasyWorship).
- **Bible software:** Logos (Proclaim), OnlineBible (ZionWorx).
- **Broadcast:** OBS WebSocket (FreeShow, Church Presenter, OpenLP, Holyrics, EmetPro, LyricDisplay source creator), ATEM (Church Presenter), Resi (ProPresenter).
- **Captions/translation:** VoxLive (SoftPresenter).
- **Lighting:** ProPresenter DMX, Proclaim MIDI lighting + Philips Hue.

## 9.8 Chords and musicians

| Approach | Products |
|---|---|
| None | Big Screen, PraiseBase, SoftProjector, MediaShout, SongShow, ProjectOn, Worship.net, OpenWorship-inno8, Crater, EpicWorship, LyricDisplay (strips chord lines on paste), SoftPresenter (strips ChordPro chords) |
| Chords from integrations only | ProPresenter (MultiTracks), WorshipTools (ChordPro into slide notes; stage template must include notes layers; Nashville 2026), Proclaim (SongSelect Premium, PCO, MultiTracks) |
| Chord lines above lyrics | OpenSong (`.` lines; capo printing; German H/B), Quelea (auto-detects incl. `H`, `♯`, `is`), SDB2 (≥50% spaces), Datasoul (regex + `=` lines) |
| Inline ChordPro `[G]` | OpenLP (English/German/Neo-Latin notation; warn when no key `[=G]`), Church Presenter, G-Presenter, theopenpresenter (converts between ChordPro and dot-lines), VideoPsalm (also Do-Re-Mi), OpenWorship |
| Click-to-place editor | FreeShow (middle-click removes), SongBeamer (chords keep position regardless of font) |

- **Where chords show:** stage/musician views only (Proclaim, G-Presenter "never on audience or OBS", theopenpresenter, Anthem, OpenLP), configurable per output (SDB2 eight content modes per screen, SongBeamer projector/stage/NDI, FreeShow per output), main screen (VideoPsalm; its stage view couldn't show chords).
- **Transposition:** song-level (most), per-service only (G-Presenter), per device (FreeShow StageShow, Church Presenter tablet −1/0/+1, theopenpresenter musician view), via API (Quelea, FreeShow, OpenLP).
- **Notation options:** Nashville numbers (G-Presenter, WorshipTools), Roman numerals (Proclaim), capo (OpenSong, VideoPsalm), hide bass note (VideoPsalm), chord sets per part (G-Presenter "Verse: E B G#m A"), guitar tabs and chord diagrams in printouts (Datasoul).
- **Music extras:** metronome (FreeShow, Church Presenter), pads (Proclaim, theopenpresenter), BPM sync of background video speed (Holyrics), lyric slides timed to an MP3 (Holyrics Automatic Presentation, LyricDisplay LRC autoplay), MIDI cues from Playback/Ableton.
- **Separate musician apps:** WorshipTools Charts and Rehearse, SDB Viewer (read-only F-Droid app), Quelea Mobile Lyrics chords.

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Remote transport | native app LAN · web page LAN · cloud · none | Web page on LAN with QR + PIN; cloud for commercial suites |
| Remote safety | open · password · pairing tokens · approval | Short-lived codes + per-device tokens |
| API | none · REST/WS · OSC/MIDI · scripting | REST + WebSocket + Companion module is the indie standard |
| Hardware control | keys only · Stream Deck plug-in · Companion | Companion module covers most hardware |
| Planning | none · PCO import · own planner | PCO import is expected in US market |
| CCLI | none · file import · SongSelect + auto-report | SongSelect API gated by CCLI partnership |
| Chords | none · stage-only · per output with per-device transpose | Stage-only chords with per-device transpose |
