# NDI output

Send outputs as NDI sources (e.g. to OBS, vMix).

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Pro. Sends audience output, a transparent overlay and each stage screen; per-source name, 720p/1080p/4K, 25/30/50/60 fps, receiver status, 1 fps when idle, optional video sound; NDI runtime bundled.
- **FreeShow** ([freeshow.md](../freeshow.md)): `grandiose` NDI 6.3.1 bindings; multiple sources named `FreeShow NDI - <name>`, up to 60 fps (default 30, 1 fps when no receiver), alpha, NDI groups, 48 kHz stereo audio; Windows/macOS/Linux; frames captured via Chromium offscreen rendering + native `osr-capture` GPU readback on a worker thread.
- **ProPresenter** ([propresenter.md](../propresenter.md)): NDI output and virtual NDI screens with custom resolution and embedded audio; no HDR.
- **EasyWorship** ([easyworship.md](../easyworship.md)): NDI output for Main, Alternate or Foldback (NDI 6.3.2; HX3 listed).
- **Proclaim** ([proclaim.md](../proclaim.md)): NDI from any virtual screen with true transparency by default, frame-rate choice, 60 Hz, low-bandwidth option; no NDI audio on Mac. NDI with transparency and low-bandwidth mode (Mac audio limitation).
- **MediaShout** ([mediashout.md](../mediashout.md)): Claimed "without additional hardware"; vendor how-to uses NDI Tools Screen Capture of Main/Stage.
- **WorshipTools Presenter** ([worshiptools-presenter.md](../worshiptools-presenter.md)): NDI output type (2026.1.0) with transparent backgrounds (2026.1.11); "live-stream lyrics output".
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): NDI video output with transparency (Ultra; video only). NDI output.
- **Holyrics** ([holyrics.md](../holyrics.md)): NDI of the text layer only, not video (2.29.0); NDI settings via API. NDI text layer output (2.29.0).
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): NDI with options for video, Bible, chords, reduced bandwidth, PowerPoint (no animations), PDF, images, continuous sending, key colour, separate font size/max lines, top layer. CPU-composited frames sent continuously; videos over NDI use much RAM.
- **ZionWorx** ([zionworx.md](../zionworx.md)): Multiple independent NDI text overlay outputs with alpha for OBS/vMix. Several independent NDI outputs with alpha.
- **OpenSong** ([opensong.md](../opensong.md)): 1920×1080 NDI source in any mode plus dedicated NDI mode; NDI runtime bundled (Win/Linux), separate on macOS; removing the DLL removes NDI. Soft-declared NDI SDK sender at 1920×1080; libraries added per platform.
- **Open Worship (Inno8)** ([openworship-inno8.md](../openworship-inno8.md)): Windows-only NDI via koffi FFI: OffscreenCanvas render, getImageData readback, RGBA→BGRA at 29.97 fps, re-rendered only on slide change; mock mode when runtime missing. koffi FFI to installed NDI Runtime (Windows DLL only; mock mode elsewhere); frames drawn on OffscreenCanvas and sent over IPC.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): NDI with true alpha, fill-only or discrete fill+key; needs NDI Runtime; offscreen Skia render path.
- **AnchorCast** ([anchorcast.md](../indie/anchorcast.md)): C++ NDI 6 addon polling `capturePage` of the projection window at 1080p; MJPEG fallback stream.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): Mac NDI off the main thread.
- **Bible Song Pro (Studio)** ([bible-song-pro.md](../indie/bible-song-pro.md)): Native NDI via koffi FFI: full-screen program feed plus lower-third feed. NDI output.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): Tauri host with bundled Electron offscreen helper; Live, Stage, Slides sources; 1 fps idle; "NDI only when live". Renderer-tab audio only; 1 fps with no receivers; "NDI only when I go live"; GPU readback.
- **Crater** ([crater.md](../indie/crater.md)): Runtime loaded dynamically; BGRA/BGRX/UYVY; 1080p/720p 60 fps; headless QRhi renderer without projector window; on-demand rendering; status icon shows receiver on preview/program; no audio. Frame-rate cap to 30 fps; Dual output mode with own themes; Hide pictures and video; NDI icon shows sending/receiver states; reminder after five minutes.
- **eucaly** ([eucaly.md](../indie/eucaly.md)): Each NDI/OMT destination in its own helper process; Metal-composed UYVY/UYVA frames with alpha; no screen capture.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): NDI of the projector with app audio via its libmpv engine process. --ndi-send with captured system audio; Windows routes video through it to avoid Chromium stall (60→30 fps limit).
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): Experimental, untested against real runtime. NDI loaded at run time from user's runtime, avoiding per-frame GPU read-back.
- **Lumen Presenter (blue-tj01)** ([lumen-presenter.md](../indie/lumen-presenter.md)): NDI via koffi at 720p–4K, 25–60 fps, rendered without an output window.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Downloadable NDI companion: one offscreen Electron worker per output, straight-alpha BGRA, BGRX when opaque, resends static frames, health badges. NDI Companion downloaded on demand (SHA-256 verified); one offscreen worker per output; straight-alpha BGRA, BGRX when opaque, re-sends static frames, Live/Degraded/No Signal badges.
- **Pewbeam** ([pewbeam.md](../indie/pewbeam.md)): Multiple independent NDI senders with alpha.
- **Praisenter** ([praisenter.md](../indie/praisenter.md)): NDI displays (video only, JavaFX) with frame rate and size; render optimisations skip static frames. Scene snapshots at configured FPS; render optimizations skip static frames; no audio over NDI.
- **RAMEDIA** ([ramedia.md](../indie/ramedia.md)): Hidden offscreen BrowserWindow paint hook piped as BGRA to a small C++ NDI helper over stdin; 720p/1080p 30/60. stdin drain backpressure; prebuilt helper only for darwin-arm64.
- **Reuna Presenter** ([reuna-presenter.md](../indie/reuna-presenter.md)): NDI in desktop app (beta).
- **Slovo** ([slovo.md](../indie/slovo.md)): NDI with transparent background plus "Slovo Wi-Fi" second source.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): NDI output.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Any screen with audio, sent only when watched, per-screen frame rate; in-app NDI installer.
- **TajiCast** ([tajicast.md](../indie/tajicast.md)): NDI on all plans; separate sources for presentations and captions.
- **Perez (VideoPsalm GPUI)** ([videopsalm-gpui.md](../indie/videopsalm-gpui.md)): Stub: frames to custom TCP on 127.0.0.1:5959, not real NDI.
- **VisioBible** ([visiobible.md](../indie/visiobible.md)): NDI with transparent background.
- **Worship Presentation Assistant** ([worship-presentation-assistant.md](../indie/worship-presentation-assistant.md)): NDI program output with audio mix via worker process.
