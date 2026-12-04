# Auto-fit text

Shrink or grow text to fit.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): shrinkToFit/growToFit with max font size.
- **Proclaim** ([proclaim.md](../proclaim.md)): Shrink-to-fit or fixed size with wrapping (4.18).
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): Automatic best font size (max 100 pt); max lines per slide separately for projection and NDI.
- **ZionWorx** ([zionworx.md](../zionworx.md)): "Intelligent text layout engine" reflows text across slides when font size changes; Ctrl+[ / Ctrl+] font size on presenter.
- **OpenLP** ([openlp.md](../openlp.md)): textFit.js in the QtWebEngine display.
- **Quelea** ([quelea.md](../quelea.md)): Uniform size across item or per-slide fit; max font size; max characters per line.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): Layout engine text fitting incl. column fit.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Auto-fits each slide.
- **ProjectOn** ([projecton.md](../projecton.md)): Long segments split in half by measuring render.
- **phyto (acts2-phyto)** ([acts2-phyto.md](../indie/acts2-phyto.md)): 1920×1080 stage scaled everywhere; overflow fixed by a second CSS transform, not font size. Shared slide-fit so every view agrees.
- **BaryMusic** ([barymusic.md](../indie/barymusic.md)): Each screen binary-searches the largest font that fits. Each screen binary-searches largest font inside percentage paddings.
- **Bible_Presenter (Tamil Nadu)** ([bible-presenter-tn.md](../indie/bible-presenter-tn.md)): Auto-fit and paging of long verses.
- **CEFLYRICS** ([ceflyrics.md](../indie/ceflyrics.md)): `em` geometry and 7-step binary-search fit; previews use stills to save RAM.
- **Chrome Bible Utilities** ([chrome-bible-utilities.md](../indie/chrome-bible-utilities.md)): Font auto-shrinks to fit.
- **Church-Projector (DE)** ([church-projector-de.md](../indie/church-projector-de.md)): Size searched per zone within min/max; overflow flagged with an error icon on the thumbnail.
- **Crater** ([crater.md](../indie/crater.md)): Long sections auto-shrink in theme box.
- **EpicWorship** ([epicworship.md](../indie/epicworship.md)): 1000-unit virtual canvas scaled to output; text shrunk to fit. Neo reduces font 5 px at a time until it fits (lesson from v1); shadow layers.
- **eucaly** ([eucaly.md](../indie/eucaly.md)): "Small projected text" warnings on operator cards when text can't fit at 32 points.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): Every slide of a song at one common font size.
- **Kinak** ([kinak.md](../indie/kinak.md)): Automatic font fitting per verse with vertical and bottom overscan reserves.
- **Cantica / Lumen Presenter (gowthamrajum)** ([lumen-presenter-gowtham.md](../indie/lumen-presenter-gowtham.md)): Smart rows split long lines at sung pauses; size band ±15% of median per song; spacing first then size. Smart rows cap slide size at 15% above median so text size doesn't jump.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Max Lines autosizer with minimum font size per output.
- **MessageFlow Media** ([messageflow-media.md](../indie/messageflow-media.md)): Auto-fit with readable floor; continuation pages at sentence boundaries; widest-word check; exhaustive fit verification. A+/A-/Auto with each section resetting to its own best fit; 161,216 layout checks with 0 failures.
- **Orthodox Presenter** ([orthodox-presenter.md](../indie/orthodox-presenter.md)): Text scale slider 50–250%.
- **Praisenter** ([praisenter.md](../indie/praisenter.md)): None / Reduce size only / Best fit.
- **ProyecThor** ([proyecthor.md](../indie/proyecthor.md)): Auto-shrink or auto-split text that does not fit.
- **Sermon** ([sermon.md](../indie/sermon.md)): Size set from longest slide so it stays constant; even-half wrapping.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Long lines shrink to fit.
- **SoftProjector** ([softprojector.md](../indie/softprojector.md)): Text rendered to an image per slide and shrunk to fit.
- **VerseCAST** ([versecast.md](../indie/versecast.md)): Template engine auto-fits text.
- **Vista** ([vista-presenter.md](../indie/vista-presenter.md)): Largest font between min and max that fits, with outline and shadow.
- **VerseVIEW** ([verseview.md](../indie/verseview.md)): Web outputs fit text client-side with textFit.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): Lines split into balanced halves to keep words large.
- **PraiseBase Presenter** ([praisebase-presenter.md](../indie/praisebase-presenter.md)): "Downscale fonts" auto-shrinks; master formatting unless overridden.
- **Cantara** ([cantara.md](../indie/cantara.md)): Automatic page break of long slides; justify with hyphenation.
