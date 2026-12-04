# 2. Audience output, screens, layers and broadcast

## 2.1 How many outputs, and what is an "output"

### Option A: fixed small set of roles
- **Two (audience + stage):** Datasoul, SoftProjector 2.0, SDB2 (virtual screens A and B), Worship.net (indexes `Screen.AllScreens(1)` directly, errors with "Secondary screen not detected" if missing, no picker), EpicWorship (Screen Picker dialog at start).
- **Three named roles:** MediaShout (Control, Main, Stage), Quelea (Control, Projector, Stage), OpenSong (single, dual, preview-dual modes).
- **Four named roles:** EasyWorship (Control, Front of House, Alternate Output, Foldback; "N-number outputs" only on roadmap), EasiSlides (up to 4 any size), ZionWorx 4 (projector + NDI text overlays).
- Simple to explain; churches with extra screens buy hardware splitters.

### Option B: numbered windows with a type each
- **SongShow Plus:** up to 6 Output Windows (Ultra tier). Window 1 is always Main; 2–6 are Presentation, Stage, Preview, Environmental Projection (background only), Lower Third or Other. Named windows become tabs in the Program Panel.
- **Worship Him Power:** up to 5 independent feeds, each can play video.
- **LyricDisplay:** 2 default lyric outputs + 4 custom + Stage + Timer + Multiview Preview grid (8 feeds).
- **Proclaim:** up to 8 Virtual Screens of type Slides (one), Confidence (many), Notes (one), Alternate Content (many).

### Option C: unlimited outputs, each with a "look" or profile
- **ProPresenter:** separates **Screens** (Single, Mirror, Grouped wall, Edge Blend) from **Outputs** (System display, Blackmagic SDI, NDI, Syphon, Placeholder). Up to 8 unique outputs advertised. **Looks** pick which layers each screen shows.
- **FreeShow:** unlimited outputs, each with colour label, display/coords, forced resolution, bounds lock, identify overlay, always-on-top, offscreen mode; **Output Styles** override background, aspect, layers, max lines, template.
- **Church Presenter:** unlimited outputs; every output follows a named **profile** (content, Bible translations, song language order, styling). Linked profiles inherit from a master and keep only overrides, with per-field Revert; **profile sets** switch all outputs at once. Display modes per profile: full, lower third, stage.
- **WorshipTools Presenter:** Main Audience + Stage built in; "+ Add Screen" (Pro) with type Audience or Stage; per-screen template override (e.g. "Lower Thirds: Lyrics").
- **Crater:** extra outputs are Mirror (own theme and transition) or Stage.
- **SoftPresenter:** any number of screens, each with a **Look** (which layers, theme, captions, see-through, edges).
- **Praisenter:** a display controller per display on the Present page, so different content per screen; **linking** lets one controller drive several (no chains, no two masters).
- **OpenWorship (indie):** screen cards, each with display, clears, transitions, lock; Select/Deselect/Solo where content goes.

### Option D: any device with a browser is a screen
- **theopenpresenter:** screens pair by QR code; Fire TV, Android TV, Google TV apps and a Tauri kiosk app that boots fullscreen and waits for the host. Free plan 3 displays.
- **Big Screen:** Frontend and Stage Monitor outputs on other computers, auto-reconnect, synced clocks and video; "Become Location Control Surface".
- **Lyricue:** display programs on other hosts are found by Avahi and appear under "Miniview".
- **VerseCast:** Google Cast receiver output. **Proclaim:** Apple TV via AirPlay.

## 2.2 Content per output: same, filtered, or different

| Model | Products |
|---|---|
| Same content everywhere, only styling differs | LyricDisplay ("shared cue, independent layout"), PraiseBase (every non-primary screen shows the same thing), SongShow synced outputs |
| Layer filtering per output (Looks) | ProPresenter, FreeShow output styles, SoftPresenter, Proclaim alternate content (remove background/foreground) |
| Different translation / language per output | Church Presenter profiles, Proclaim alternate screens, ZionWorx v5 ("dynamic text pagination across multiple outputs"), Worship Him (alternate-language feed) |
| Fully independent content per output | Praisenter, OpenWorship screen cards, FreeShow "specific outputs" binding per slide/item, theopenpresenter |
| Item-type filters | Big Screen Additional Outputs show only chosen item types; Holyrics hides presentation types per output |

## 2.3 Output layers

- **ProPresenter:** 8 fixed layers: Mask, Messages, Props, Announcements, Slide, Media, Video Input, Screen Color; audio separate. Clear keys F1 All, F2 Slide, F3 Media, F4 Props, F5 Audio, F6 Message, F7 Announcements.
- **FreeShow:** Background, Slide, Overlays, Effects (visual) + Audio, Slide timer. F1–F4 clear, Esc Clear All, **Restore Output** undoes a clear; overlays can be locked across clears.
- **SoftPresenter:** Media, Slide, Announce, Props, Messages, Audio; F2–F6; "Like SoftProjector" key layout preset.
- **OpenWorship:** Clear All F6, Background F7, Slide F8, Long Text F9, Foreground F10.
- **WorshipTools:** F10 slide, F11 background, F12 all.
- **Quelea:** Logo F5, Black F6, Clear text F7, Hide F8.
- **Holyrics:** F8 background, F9 blank/logo, F10 black, plus freeze.
- **Proclaim quick screens:** Blank F10, Logo F11, OSB F9, Text toggle F8, Last Shown F12, plus custom and lighting quick screens.
- **OpenSong output modes:** Normal N, Black K, White W, Logo L, Hidden H, Frozen F, NDI Z.
- **MediaShout:** Key Objects (persistent clock, timer, logo) and layer locking.
- **Worship.net:** Normal F1, Hide Text F2, Black, White.

Common building blocks: black, logo, clear text but keep background, freeze, and "restore last". Function keys are the convention, but each app maps them differently.

## 2.4 Display handling details (where apps differ in care)

- **Remember the projector by name/EDID:** G-Presenter, Crater, SongBeamer (by device ID, EDID names), OpenSong.
- **Unplug/replug:** G-Presenter and Crater step aside and come back; SoftPresenter hides and returns; LyricDisplay shows a 10 s toast; OpenLP hides live when screens change.
- **Never cover the operator screen:** G-Presenter, SoftPresenter (single display → window).
- **Single-monitor mode:** corner preview or output behind console (Crater), overlay mode (MediaShout Ctrl+Shift+O), Picture-in-Picture floating logo with hover preview (Quelea 2027 beta), click-to-advance on the output (VideoPsalm, OpenSong).
- **Identify screens:** FreeShow, Praisenter, Proclaim, OpenLP, SoftPresenter (also test patterns), Quelea (test patterns).
- **Keep awake:** VideoPsalm, SongBeamer, SoftPresenter, G-Presenter disable screensaver/sleep; VideoPsalm also disables Aero Peek.
- **Custom geometry:** EasyWorship, Quelea, OpenLP, ZionWorx (for DualHead2Go and LED walls).
- **Aspect and canvas:** Proclaim offers 16:10, 16:9, 4:3, 21:9, double/triple-wide, vertical, 4K per screen. SoftPresenter is 1920×1080 only.
- **Wide walls / edge blending:** ProPresenter (Grouped, Edge Blend), FreeShow (edge blend + crop), Church Presenter (merge outputs), Holyrics (Vertex Mapper, no own blending).
- **Masks:** Proclaim (one mask per output, image or shape), SongShow (display masks), ProPresenter (Mask layer).
- **HDR / 10-bit:** only ProPresenter (8-bit/10-bit, SDR/HLG/PQ).
- **Mouse cursor hiding**, screen saver blocking, overscan margins are small but common asks.
- **Refuse to quit while live:** G-Presenter.

## 2.5 Broadcast outputs

### NDI
- **Built-in NDI send:** ProPresenter, EasyWorship (6.3.2), Proclaim, FreeShow (with alpha, audio, groups, 1 fps when no receiver), SongShow Ultra, ZionWorx, WorshipTools (2026.1), OpenSong (since 3.4), SongBeamer (per-object NDI settings, separate max lines for NDI), Holyrics (text layer), Church Presenter, Crater, Praisenter (no audio), SoftPresenter (with sound, only while watched), G-Presenter (Pro), OpenWorship-inno8, LyricDisplay (separate download).
- **Runtime handling:** bundled (G-Presenter, OpenSong Windows/Linux), loaded dynamically from NDI Tools (Crater, OpenWorship-inno8, Church Presenter), installed from inside the app (SoftPresenter), downloaded companion (LyricDisplay, 128–144 MB, verified SHA-256).
- **Implementation:** offscreen render + readback (Crater QQuickRenderControl async readback; FreeShow `osr-capture`; LyricDisplay one offscreen Electron worker per NDI output, auto-restart, converts premultiplied to straight alpha, switches to BGRX when opaque for 1 s, resends static frames, Live/Degraded/No Signal badges).
- **Without NDI:** MediaShout and Worship Him use NDI Screen Capture or window capture plus chroma key; VideoPsalm, Quelea, Worship.net rely on OBS window capture.

### Alpha and key/fill
- **SDI key/fill:** ProPresenter, Proclaim, FreeShow (DeckLink via `macadam`), Church Presenter (DeckLink + ATEM upstream key), SoftPresenter (Keyer Off / Fill+key / Over input), SongShow (DeckLink).
- **Separate fill and key display outputs:** EasyWorship (for ATEM, Magewell, AJA).
- **Chroma key colour mode:** PraiseBase (lime/green/blue), SongBeamer key colour, SoftProjector coloured rectangle, OpenWorship-inno8 docs recommend #00FF00.
- **Premultiplied vs straight alpha** is a documented support topic (ProPresenter articles, Crater 0.7.14, LyricDisplay).

### Browser source / text output for OBS
- **Transparent HTML pages:** Holyrics plugin (white treated as transparent), LyricDisplay (`/output1`…`/preview`), G-Presenter (URL carries only the PIN), Church Presenter, every Electron/web app.
- **Auto-creating the OBS source:** LyricDisplay OBS Source Creator (WebSocket v5); LyricDisplay **Dock mode** runs headless inside an OBS custom dock.
- **Text files:** OpenSong (`OpenSongSlide.txt`, `VMixOpenSong.xml`), SongBeamer (text file + SubRip `.srt` rewritten per slide).
- **OBS scene control:** FreeShow, Church Presenter (per content-type scene mapping), OpenLP plugin, Holyrics, EmetPro.

### Other video I/O
- **Syphon (Mac):** ProPresenter. **OMT:** FreeShow, Church Presenter. **ATEM media pool upload:** Church Presenter.
- **Direct streaming:** ProPresenter (RTMP one destination, Resi), FreeShow (RTMP multi-destination with hardware encoders, WebRTC WHIP, Icecast audio), Proclaim (RTMP beta 2020, dropped).
- **Recording outputs:** ProPresenter (H.264/ProRes with alpha), FreeShow, ZionWorx, Proclaim (audio + slide timing for sermons).
- **Hardware:** ProPresenter Lyric Banner LED by Formetco.

### Lower-third output shape
- **Dedicated strip:** OpenWorship-inno8 sends 1920×360 "Lower Third" NDI frames.
- **Per-output max lines / templates:** FreeShow (2-line stream style, `[_VB]` virtual breaks skipped), SongBeamer NDI max lines, WorshipTools overrides, Crater dual output mode.
- **Designer:** G-Presenter 16 lower-third styles with in/out animations.

## Decision summary

| Decision | Options | Notes |
|---|---|---|
| Output count | fixed roles · numbered typed windows · unlimited with looks/profiles · any browser device | Market moved to unlimited + per-output look |
| Per-output content | same · layer filter · language/translation · independent | Language/translation per screen is a growing ask |
| Layers | none (black/logo only) · 4–8 fixed layers with clears | Fixed layers + per-layer clear keys + restore |
| Broadcast | none/window capture · NDI · SDI key/fill · browser source · RTMP | NDI with true alpha is now table stakes; SDI in pro tier |
