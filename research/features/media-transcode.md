# Transcoding on import

Converting media to supported formats.

## Products
- **WorshipTools Presenter** ([worshiptools-presenter.md](../worshiptools-presenter.md)): Automatic video codec conversion to MP4 on import (2026). Non-H.264 formats converted on import.
- **Big Screen** ([big-screen.md](../indie/big-screen.md)): Server converts images to AVIF, video to AV1 or WebM with alpha; per-location encoding profiles.
- **CEFLYRICS** ([ceflyrics.md](../indie/ceflyrics.md)): Background FFmpeg conversion to TV-safe H.264 1080p30 MP4. Non-compliant videos transcoded to H.264 yuv420p ≤1080p30 faststart via ffmpeg.
- **EmetPro** ([emetpro.md](../indie/emetpro.md)): Offer to convert unplayable HEVC with avconvert/ffmpeg keeping original.
- **Praisenter** ([praisenter.md](../indie/praisenter.md)): Bundled FFmpeg transcodes video/audio to mp4/m4a with loudness normalisation; editable commands. FFmpeg transcodes with volume normalised toward target dB; thumbnails 10 frames at 2 fps.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): FFmpeg decodes MKV, WebM, AVI. Minimal FFmpeg build run as separate process; Windows copy fetched with pinned SHA-256.
- **EasyWorship** ([easyworship.md](../easyworship.md)): FFmpeg playback default since 7.2.1; Helper process imports media and downloads Premium Media.
- **VideoPsalm** ([videopsalm.md](../videopsalm.md)): Integrated codecs since 1.26.
- **OpenLP** ([openlp.md](../openlp.md)): VLC through 3.x; 4.0 uses QtMultimedia.
- **ZionWorx** ([zionworx.md](../zionworx.md)): Bundled FFmpeg libraries.
- **ProPresenter** ([propresenter.md](../propresenter.md)): H.264/H.265 hardware decode; ProRes and HAP.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): HLS for uploaded video; ffmpeg/ffprobe on server.
