# Native presentation import

Parsing PPTX/Keynote into editable or animated slides.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): `pptToShow` imports text, shapes and text shadows into editable shows.
- **ProPresenter** ([propresenter.md](../propresenter.md)): Native .pptx importer (21/22) to editable presentations with text, objects, media, notes, simple animations, transitions, builds; no PowerPoint install needed; no .ppt.
- **MediaShout** ([mediashout.md](../mediashout.md)): Import as native MediaShout cues.
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): PowerPoint slide shows convertible to native slide shows for every output.
- **Quelea** ([quelea.md](../quelea.md)): Apache POI static rendering without Office. Apache POI renders PPT/PPTX; VBScript/AppleScript/UNO drive native slideshows.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): Cloud conversion via PowerPoint for the web plays animations, transitions, Morph, builds and embedded video; offline still images on Windows with PowerPoint; Linked PowerPoint updates on save. Own PowerPoint renderer (timeline, transitions, morph) built from PowerPoint for the web captures; LibreOffice unoserver conversion.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): pptx and docx converted to HTML (pptx-to-html-conv, LibreOffice); Omit Background; export slide documents to PPTX. Own src/ms-office layer edits PPTX/DOCX XML; pptx/docx to HTML; LibreOffice convert.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Opens pptx/ppt/key/pdf in the JVM without Office; plays entrance/emphasis/exit effects, builds, motion paths, transitions; embedded video via VLC. In-JVM presentation engine for PPTX/PPT/Keynote animation via POI.
- **ClearStage** ([clearstage.md](../indie/clearstage.md)): "Editable" import via hand-written PPTX parser into native slides. Editable import with caveat; reversible per item.
- **EpicWorship** ([epicworship.md](../indie/epicworship.md)): .ppt text extracted into a song (POI).
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Rust DeckCraft helper renders every build step to JPEG, no Office needed. Deckcraft: PPTX per-shape layers moved by CSS or Core Animation (few decks tested).
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): Reads ppt/pptx/pps/ppsx/odp itself (magic-byte reader), no Office or conversion. Own PPT/PPTX/ODP parsers to per-slide models, no PowerPoint or LibreOffice; dropped earlier live-PowerPoint control.
- **Cantica / Lumen Presenter (gowthamrajum)** ([lumen-presenter-gowtham.md](../indie/lumen-presenter-gowtham.md)): PPTX import of text and backgrounds (custom reader).
- **Slovo** ([slovo.md](../indie/slovo.md)): Own PPTX renderer: transitions, morph, animations, embedded EOT fonts, charts, SmartArt, 3D GLB models. Measured silhouette IoU 0.998–0.999 vs PowerPoint; morph frame 96→14 ms Windows, 252→43 ms Mac; ~30 fps effects.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): .pptx/.ppsx read as editable slides.
- **U-Control** ([u-control.md](../indie/u-control.md)): PowerPoint via LibreOffice to SVG with synchronised animation-step players per screen.
- **WorshipDeck** ([worship-deck.md](../indie/worship-deck.md)): PPTX layout import extracts geometry, colours, embedded fonts.
- **Worship Presentation Assistant** ([worship-presentation-assistant.md](../indie/worship-presentation-assistant.md)): PPTX import via pptx-glimpse.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): Own Rust PPTX reader/renderer; hymn PPT folders.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): PowerPoint/Keynote import Mac-only.
