# Browser source output

Output served as a web page for OBS/vMix.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): OBS/vMix browser-source overlay URL that carries only the PIN (old URLs keep working); Multi Display link usable as browser input with `&audio=1` for sound.
- **FreeShow** ([freeshow.md](../freeshow.md)): OutputShow (port 5513) streams output video + Opus audio to browsers.
- **Holyrics** ([holyrics.md](../holyrics.md)): Holyrics Plugin HTTP server links for browsers/OBS; white treated as transparent so no chroma key needed; custom CSS templates on GitHub; third-party "Holyrics Finder" OBS plugin re-finds the PC's IP. HTML 1/2/3 outputs served by built-in HTTP server with plugin CSS templates.
- **Quelea** ([quelea.md](../quelea.md)): CORS-enabled Mobile Lyrics endpoints used for OBS overlays (community Quelea2OBS).
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Transparent Browser Source page with true alpha, per-output resolution/fps, crossfaded mode switching. Browser Source page served by Ktor from off-screen Compose scenes.
- **Arabic Church Assistant** ([arabic-church-assistant.md](../indie/arabic-church-assistant.md)): `/display` with `?layout=lower&bg=transparent` for OBS lower thirds and `?bg=green` chroma key.
- **Bible Song Pro (Studio)** ([bible-song-pro.md](../indie/bible-song-pro.md)): OBS/browser display page with parity to slide editor.
- **GospelSlides** ([gospelslides.md](../indie/gospelslides.md)): vMix/OBS overlay mode: transparent page with outlined lyrics.
- **Live Church Captions (Church Cap)** ([live-church-captions.md](../indie/live-church-captions.md)): `/obs` transparent overlay and `/display` room screen with `?lang=`.
- **Cantica / Lumen Presenter (gowthamrajum)** ([lumen-presenter-gowtham.md](../indie/lumen-presenter-gowtham.md)): OBS browser-source lower third choosing one language per content type, two lines, repeat marks stripped.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Transparent routes `/output1`–`/output6`, `/stage`, `/time`, `/preview` on port 4000. Express/Socket.IO on port 4000: /output1–/output6, /stage, /time, /preview.
- **Omni Presenter** ([omni-presenter.md](../indie/omni-presenter.md)): Transparent OBS and lower-third virtual screens.
- **OpenPresenter (open-mission)** ([openpresenter-open-mission.md](../indie/openpresenter-open-mission.md)): `/lower-third` with four styles and transparent alpha for OBS/vMix.
- **ProyecThor** ([proyecthor.md](../indie/proyecthor.md)): LAN browser output as MJPEG, polled JPEG or fixed-rate, with alpha mode for OBS.
- **RAMEDIA** ([ramedia.md](../indie/ramedia.md)): Paired browser/OBS receiver with SSE state rendered in DOM plus LAN WebRTC for live capture.
- **Reuna Presenter** ([reuna-presenter.md](../indie/reuna-presenter.md)): Transparent OBS browser-source overlay.
- **Scripture Pod** ([scripture-pod.md](../indie/scripture-pod.md)): OBS Browser Source URL on the LAN.
- **Sermon** ([sermon.md](../indie/sermon.md)): OBS Browser Source page long-polling /state on port 8090.
- **Slovo** ([slovo.md](../indie/slovo.md)): Web pages for OBS and foyer monitors.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): Web Output browser source.
- **SoftProjector** ([softprojector.md](../indie/softprojector.md)): Unmerged PR adds web server for OBS browser source; another for vMix XML.
- **U-Control** ([u-control.md](../indie/u-control.md)): OBS page.
- **VerseCAST** ([versecast.md](../indie/versecast.md)): Copyable URLs for OBS, vMix or Prism Live.
- **VerseVIEW** ([verseview.md](../indie/verseview.md)): Web stage views and lower thirds for OBS, vMix, Wirecast; pages poll every 200 ms.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): /outputs/main, /overlay, /stage.
- **Worship Q** ([worship-q.md](../indie/worship-q.md)): Browser slideshow and subtitle overlay pages for OBS.
- **ZionCast** ([zioncast.md](../indie/zioncast.md)): /lower-thirds transparent overlay for OBS/vMix.
- **VisioBible** ([visiobible.md](../indie/visiobible.md)): Ready-made HTML pages for OBS captions, minister stage screen, lobby.
- **OpenLP** ([openlp.md](../openlp.md)): Main view page served for OBS.
