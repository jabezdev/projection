# Low-end hardware support

Stated budgets or modes for weak computers.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Warns when a video can't keep up (HEVC phone video, >1080p30); stage display moved to its own process so stage video doesn't stall the projector.
- **EasiSlides** ([easislides.md](../easislides.md)): SSD "essential" with multiple monitors, dual regions or slide shows.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): "Stop rendering preview" for slow computers. "Stop rendering preview" switch and CSS-only animations for low-spec PCs.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): Background indexing pinned to efficiency cores; NDI off main thread; damaged files quarantined.
- **BaryMusic** ([barymusic.md](../indie/barymusic.md)): Benchmarks frame times and disables blur on slow devices.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): Lite mode (device-local) removes blur, freezes preview, caps cameras at 720p; NDI tiers greyed on low thread counts.
- **Crater** ([crater.md](../indie/crater.md)): Budgets: cold start < 1.5 s, < 150 MB RAM, Bible lookup < 1 ms; on-demand NDI rendering for slow laptops.
- **EmetPro** ([emetpro.md](../indie/emetpro.md)): Heavy dependencies (LibreOffice, Whisper, htdemucs, ONNX) download on demand, pinned by SHA-256, removable; compact mode under 800 px height.
- **FreeWorship** ([freeworship.md](../indie/freeworship.md)): Slider chooses where video plays (preview, live, output) for weak PCs.
- **LuxPresenter** ([luxpresenter.md](../indie/luxpresenter.md)): Bilinear scalers for weak iGPUs; tested on old i3. Muted backgrounds skip audio decode, bilinear scalers for weak iGPUs, tested on 5th-gen i3.
- **ProyecThor** ([proyecthor.md](../indie/proyecthor.md)): Upscaler choice (FSR 1, NIS, Lanczos), video FPS cap; old code had frame-time governor and memory trimmer.
- **SolideoWorship** ([solideoworship.md](../indie/solideoworship.md)): Written rules: never load whole library, Arc decks, borrowed text, byte-capped image cache. Measured ~56 ms CPU per slide change for Psalm 119's 176 slides; lazy/responsive rejected after 86% idle CPU.
- **Worship Presentation Assistant** ([worship-presentation-assistant.md](../indie/worship-presentation-assistant.md)): Heavy work in worker processes with performance monitor.
- **TopPresenter** ([top-presenter.md](../indie/top-presenter.md)): Column-query indexes handle 40,000+ songs.
- **Worship Studio** ([worship-studio.md](../indie/worship-studio.md)): Skips drawing when hidden or blacked out, caps canvas resolution, sprite caching.
- **VideoPsalm** ([videopsalm.md](../videopsalm.md)): Reduces text resolution on very high-res screens; disable hardware acceleration option.
