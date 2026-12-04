# Output recording

Record outputs to video files.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): Records outputs via the shared FFmpeg encoder (encode once for stream+record); multiple outputs at once; screen recorder to `Documents/FreeShow/Recordings`.
- **ProPresenter** ([propresenter.md](../propresenter.md)): Capture records to H.264/ProRes file (alpha depending on hardware).
- **ZionWorx** ([zionworx.md](../zionworx.md)): Records live output to video (optionally with system audio) or screenshots. Recording requires Screen Display on.
- **OpenSong** ([opensong.md](../opensong.md)): Snapshot export saves each presented slide as an image with filename pattern and metadata XML.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): Smart Recorder in 1-second chunks, native Rust WAV, named from service flow.
- **ZionCast** ([zioncast.md](../indie/zioncast.md)): Records audience window via compositor source with mic input. Chunks written every second so long services survive crashes.
