# 6. Media, presentations and live inputs

## 6.1 Media library model

| Model | Products |
|---|---|
| Link files in place (watch folders) | FreeShow (watched folders, auto-relocate missing files across registered folders), G-Presenter (linked local folders, new files appear), Church Presenter (point at a folder → thumbnail grid), ProPresenter Smart Playlists, SoftPresenter (media playlist can follow a folder), Lyricue (sub-folders = categories; empty `<colour>.bg` file = solid colour) |
| Copy into app storage | Crater (copied into `media`, confirm >200 files, up to 4 GB each), LyricDisplay (1,000 files, 200 MB each), Praisenter (copies originals; transcodes), OpenWorship-inno8 (UUID files) |
| Transcode on import | Praisenter (bundled FFmpeg 8.1 → mp4/m4a, loudness normalised to target dB), WorshipTools (codec conversion on import 2026), Big Screen (server converts to AVIF / AV1 / WebM with alpha, per-location encoding profiles), OpenWorship-inno8 (PNG 1920×1080 + auto 1920×360 lower-third crop) |
| Cloud media | Proclaim (600 MB cap per cloud video), Big Screen (auto-expiring uploads per location; used-in-theme never expires), WorshipTools, theopenpresenter (tus resumable uploads, HLS video) |

- **Missing media handling:** SoftPresenter "Missing" + Locate…, MediaShout Missing Media dialog, ProPresenter search paths, Crater media follows the data folder.
- **Rename inside app updates references:** Holyrics, Praisenter.
- **Indexing/search:** SongShow colour indexing + Azure Computer Vision; Proclaim facets, ratings, usage counts, colour search; EasyWorship Premium hex colour search; ZionWorx wildcards.
- **Built-in editing:** Holyrics (trim audio/video, change bitrate, extract audio, crop), SongBeamer image crop/rotate, Crater crop (16:9 or free), SongShow scanner import.

## 6.2 Backgrounds

- **Kinds:** colour, gradient (G-Presenter linear/radial/conic 2–4 stops; ZionWorx 23 styles), image, looping video, camera, web page, transparent, CSS loops (G-Presenter 24 + 66 downloadable), GLSL shaders and CSS animations in 57 occasion categories exportable as PNG/MP4 (OpenWorship), MilkDrop/Butterchurn visualiser (LyricDisplay, 26 presets incl. audio-reactive), Effects layer with mesh gradients (FreeShow).
- **Where set:** global default; per content type (Church Presenter separate defaults for full, lower third, Bible, songs); per song; per section/verse (SongBeamer, OpenSong, SongPro different image per verse, Holyrics per paragraph); per output; per service (Holyrics wallpaper per service/event/screen).
- **Persistence across slides:** FreeShow "ghost background" carries until replaced; video background keeps playing while text changes (Praisenter animates only placeholders).
- **Active vs passive background:** SoftProjector (one while text shows, another when hidden).
- **Adjustments:** dim/blur/opacity (Church Presenter), brightness/contrast/saturation/hue (G-Presenter, ZionWorx, Big Screen variations incl. sepia/invert/zoom/flip), blur-fill for aspect mismatch (FreeShow, Holyrics, ProPresenter Scale and Blur).
- **Rules:** Holyrics changes background when text contains a word (e.g. "fire").
- **Fit modes:** Fit/Fill/Stretch (+ Tile in ZionWorx/Praisenter, crop position in FreeShow).

## 6.3 Video playback features
- In/out points, loop, speed, mute, volume, start-at time, end action (stop/loop/next), markers (ProPresenter, FreeShow), hardware decode toggle.
- Operator transport: Crater shortcuts (Ctrl+P, Alt+←/→ ±10 s, Ctrl+M), VideoPsalm I/O keys and F5, SoftPresenter Start Over / +10 s / scrub.
- Warnings: G-Presenter warns when a video can't keep up (HEVC, >1080p30); Holyrics FAQ: >5000 kbps 1080p can overload, bundled VLC has no H.265.
- **Audio of background video** vs song audio conflicts: OpenLP 3.0 couldn't do both.
- **Alpha video:** EasyWorship WebM alpha (7.1.1), Crater transparent WebM (makes a transparent copy), ProPresenter ProRes 4444/HAP Alpha, Big Screen ProRes alpha.
- **Codecs advertised:** ProPresenter (H.264/H.265/ProRes/HAP, RGB only, ≤30 Mbps HD), FreeShow 13 video extensions, ZionWorx 30+ via FFmpeg, MediaShout (no ProRes on Windows).
- **Streams:** ProPresenter HLS `.m3u8` (no in/out), Church Presenter HTTP/RTSP via VLC, FreeShow HTTP audio streams and internet radio.
- **Online video:** YouTube/Vimeo embeds (FreeShow with offline download, Big Screen with start time and captions, SongShow, WorshipTools, PraiseBase), yt-dlp download (OpenWorship). Holyrics refuses YouTube citing policy.
- **Subtitles:** Church Presenter SRT/WebVTT styled per output.

## 6.4 Audio
- **Background/walk-in playlists:** SoftPresenter (crossfade up to 10 s, shuffle each track once, 150% volume), FreeShow (playlists, crossfade, audio routing matrix with effects, sidechaining, de-esser), Proclaim (per-section audio, shuffle, fade), WorshipTools, MediaShout audio objects.
- **Audio attached to items:** ZionWorx (drop audio on any item, can span consecutive items, mix or replace video audio, travels in package), OpenLP linked audio per song, VideoPsalm MP3 per song "for churches that have no musicians", ProjectOn audio on custom slides, Holyrics linked audio.
- **Recording:** Quelea sermon recorder (WAV/MP3), Proclaim sermon recording with slide timing, Cecylia MP3.
- **Output device choice:** SongBeamer, Church Presenter, OpenLP 4 (separate live/preview audio device).
- **Accompaniment engines:** EmetPro (stem separation, ±6 semitones, band members remove their own stem), isingworship (SATT format, pitch/tempo), MultiTracks/Loop Community integrations.

## 6.5 Stock and bundled media
| Source | Products |
|---|---|
| Own paid store/subscription | EasyWorship Premium (51,700+), ProPresenter ProContent ($199/yr), Proclaim (1,000 free; Pro 18,000; Partner 70,000+; unlicensed media watermarked On Air), WorshipTools Pro Plus, MediaShout Starter Pack ($59), SongShow via Shift Worship |
| Free stock APIs | Pexels (Church Presenter, G-Presenter Pro), Pixabay (FreeShow, Church Presenter, MediaShout), Unsplash (FreeShow, MediaShout) |
| Bundled packs | SongPro 300+ images + 18 videos, Worship Him 88 videos + 140 stills, SoftProjector 20, EpicWorship 14, SoftPresenter 7, ProjectOn 5 |
| Smart templates | Proclaim Smart Media (type text, template reformats; remembers church name/socials) |
| Canva | FreeShow (OAuth), theopenpresenter, SoftPresenter Canva Sync keeps an announcement video fresh |

## 6.6 PowerPoint, Keynote, PDF

### Option A: drive the installed PowerPoint/Keynote
- **Who:** EasiSlides (local drive only, preloads all), ZionWorx (2013+, crossfades in/out, hides Presenter View, refreshes thumbnails on external edit), SongBeamer (2003–2019 + Viewer; Mac can't jump to slide), VideoPsalm, Holyrics, OpenSong External slide, OpenLP (COM, UNO for Impress, AppleScript for Keynote), Quelea (VBScript / AppleScript), FreeShow external controller (suspends always-on-top output during playback), SongPro, Proclaim "Transfer control to PowerPoint", WorshipTools "Launch with PowerPoint".
- **Pros:** full fidelity, animations. **Cons:** needs Office; window focus fights; no stage/NDI integration unless images captured; antivirus false positives (FreeShow #865).

### Option B: convert to images
- **Who:** Proclaim (speaker notes kept, animations lost), WorshipTools, MediaShout (without Office), Worship Him, Lyricue (unoconv + ImageMagick), Datasoul (OpenOffice → JPG), FreeShow (via LibreOffice or PowerPoint to PDF), SoftPresenter (Keynote/ODP via Mac apps), ProPresenter "as Images".
- Works on every output incl. NDI and stage; loses builds.

### Option C: native parsing into editable slides
- **Who:** ProPresenter 21+ (text, objects, media, notes, simple animations; no .ppt), Church Presenter (in-JVM engine plays entrance/emphasis/exit, motion paths, builds, transitions; Keynote too), SoftPresenter (`.pptx` in milliseconds; "Check" tag on slides that may need review), FreeShow (`pptToShow` text/shapes), Quelea (POI static), MediaShout (native cues), LyricDisplay (pptx text → songs), Gospel Presenter (Rust DeckCraft crate).

### Option D: cloud conversion
- **theopenpresenter:** PowerPoint for the web converts with animations, transitions and Morph (needs internet once); Google Slides keeps animations and video; Canva as stills; **Linked PowerPoint** updates when the file is saved; guest upload links.
- **WorshipTools:** Google Slides via Drive picker with resync.

### PDF
- Native: FreeShow (pdf.js, next-slide timers), Church Presenter, Quelea (PDFBox), Crater (page = slide; drag a rectangle to show part of a page), Cantara, OpenLP (mupdf/ghostscript; also epub/cbz), SongBeamer (+ XPS), VideoPsalm (fit to width), OpenWorship.
- Not supported: ProPresenter, Proclaim (no PDF import), EasyWorship, MediaShout, SongShow.

### Window capture instead of import
- ZionWorx **App Cloning**: drag any running window (PDF reader, Zoom call) into the playlist, with crop.
- ProPresenter AirCast receiver; SoftPresenter AirPlay mirror helper.

## 6.7 Built-in slide editor depth
- **Full canvas editors:** ProPresenter (8 layers, linked text boxes, data-driven text, masks, text animations by char/word/line, scrolling text tempo-matched), EasyWorship 8 (Format/Animate/Presentation tools, shape masks, slide master), Proclaim Slide Canvas (layers, QR codes, snapping), Praisenter (components, placeholders make templates, snap, layers), SoftPresenter (shapes, NDI/AirPlay boxes, Linked Text for clock/next words/copyright, builds), OpenWorship (blend modes, AI can edit pptx/docx), WorshipTools (rebuilt 2026), SongShow Slide Show Builder/Artisan.
- **Structured deck builders:** Crater Presentations tab (title, subtitle, picture, body, two columns, notes; designs Title, Section, Content, Two columns, Quote, Picture, Blank).
- **Teaching reveals:** Proclaim `++` fade-in lines, `_word_` fill-in-the-blank, Power Reveals.
- **QR codes on slides:** Proclaim (URL, Wi-Fi, phone, email; Bible QR to ref.ly).

## 6.8 Web pages
- Full-screen web items: EasyWorship One-Click Web Display (subscription), Holyrics (needs Chrome/Edge), ProjectOn (embedded Chromium with WebGL), Quelea (JavaFX WebView with click forwarding from preview), FreeShow (interactive, persistent across clears), Proclaim Web Page item (Google Slides, YouTube), SongBeamer (WebView), EpicWorship HTML item.

## 6.9 Live inputs
| Capability | Products |
|---|---|
| Webcam/capture as background | EasiSlides, Datasoul, Lyricue (V4L2), VideoPsalm (button hidden option to avoid showing operator's face), SongPro (requires GTX 10+), SongBeamer (DirectShow, Elgato HD60 S), Worship Him Power, Proclaim (layer behind backgrounds; transparent items reveal it) |
| Named feeds with device settings | EasyWorship (device type, colour space YUY2/MJPG, NTSC/PAL, aspect; verified Magewell, AJA U-TAP, Cam Link, HD60 Pro, Intensity Pro) |
| NDI in | ProPresenter (discovery, static IPs, groups), EasyWorship, MediaShout NDI object, FreeShow (NDI 6.3 + HX, OMT), Church Presenter (NDI, OMT, DeckLink, screen and web as Canvas layers), SoftPresenter (NDI box in a slide) |
| SDI in | ProPresenter, FreeShow, Church Presenter |
| Phone as camera | Big Screen (QR, unlimited devices, keys 1–9 toggle), Cloud of Worship (WebRTC; on-device "main character echo" effect with BodyPix) |
| Screen/app capture | ZionWorx App Cloning, FreeShow, Church Presenter, theopenpresenter screen share |
| Vision mixing | ZionWorx (switch between multiple live inputs) |
| None | Crater, LyricDisplay (do compositing in OBS), Praisenter, SDB2, SoftProjector, Quelea 2024 (dropped `.vlcarg` regression), OpenWorship-inno8 |

## Decision summary

| Decision | Options | Notes |
|---|---|---|
| Library | link in place · copy in · transcode in · cloud | Link-in-place + relocate is friendliest; transcode fixes codec support calls |
| Video engine features | basic loop · in/out, markers, speed · alpha | Alpha video and in/out are expected in mid-tier |
| PowerPoint | drive Office · images · native parse · cloud convert | Native parse is the new bar (ProPresenter 21, Church Presenter) |
| PDF | none · page images | Cheap to add, absent from several commercial apps |
| Stock media | none · free APIs · paid store | Paid store is a recurring revenue line |
| Live input | none · webcam · NDI/SDI · phone cameras | NDI in is the mid-tier expectation |
