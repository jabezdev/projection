# PowerPoint/Keynote control

Driving the installed Office or Keynote.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): PowerPoint opened via COM to export; LibreOffice fallback (three export strategies).
- **FreeShow** ([freeshow.md](../freeshow.md)): Drives installed PowerPoint (Win/Mac) and Keynote (Mac) via `slideshow` connector, suspending always-on-top output during playback.
- **EasyWorship** ([easyworship.md](../easyworship.md)): Direct PowerPoint display needs PowerPoint installed (2013–365 per KB); hidden-slide fix in 8.1.
- **Proclaim** ([proclaim.md](../proclaim.md)): "Transfer control to PowerPoint" on Windows keeps transitions.
- **WorshipTools Presenter** ([worshiptools-presenter.md](../worshiptools-presenter.md)): "Launch with PowerPoint" on Windows. PowerPoint/Keynote via host automation; slides become images; "Launch with PowerPoint" on Windows.
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): PowerPoint playback on primary display, step by step or as video.
- **Holyrics** ([holyrics.md](../holyrics.md)): Windows: runs ppt/pptx via installed PowerPoint, progress on return screen.
- **VideoPsalm** ([videopsalm.md](../videopsalm.md)): Drives installed PowerPoint: Next steps animations, thumbnails, looping, fast load of huge decks, X toggles slide visibility. Drives installed PowerPoint 2010+ (viewer-only 2013 trial worked).
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): Via PowerPoint or PowerPoint Viewer (2003–2019) and LibreOffice Impress; clicking advances animations; stage/NDI follow PowerPoint's next-page event; Mac only in background. Drives installed PowerPoint or Viewer; LibreOffice Impress since 6.04.
- **ZionWorx** ([zionworx.md](../zionworx.md)): Drives installed PowerPoint 2013+: thumbnails, loop, start slide, timings, hidden slides, refresh on external edit, crossfade in/out of PowerPoint, Presenter View disabled; "behind the curtain" pre-start.
- **EasiSlides** ([easislides.md](../easislides.md)): PowerPoint 5.1+ via interop; local drive only; all preloaded; arrows step slides and animations; calibrate display size. PowerPoint dropped in v5 (WinForms), back in 5.1 via Office interop needing full PowerPoint.
- **OpenLP** ([openlp.md](../openlp.md)): Presentation plugin drives PowerPoint (COM), LibreOffice Impress (UNO), PowerPoint for Mac and Keynote (AppleScript); "Present using" override; notes parsed; thumbnails. PowerPoint via win32com, Impress via LibreOffice server, Keynote/PowerPoint Mac via AppleScript.
- **OpenSong** ([opensong.md](../opensong.md)): External slide runs PowerPoint/Viewer or Impress under live control with preview; Space steps animations. PowerPoint and PPTView hosts; Impress via OOo slideshow listener.
- **Quelea** ([quelea.md](../quelea.md)): Native PowerPoint slideshow control via VBScript (Win) or AppleScript (Mac); experimental Impress via UNO.
- **Church-Projector (DE)** ([church-projector-de.md](../indie/church-projector-de.md)): PowerPoint in a Windows sidecar process over named pipes: exports PNG thumbnails, runs real slideshow on output monitor. Exports slides to PNG for the grid, then runs the real slideshow on the output monitor, syncing changes back.
- **ClearStage** ([clearstage.md](../indie/clearstage.md)): "Exact" import drives installed PowerPoint via PowerShell COM to rasterise slides.
- **FreeWorship** ([freeworship.md](../indie/freeworship.md)): PowerPoint via installed Office (NetOffice).
- **GottesdienstRegie** ([gottesdienst-regie.md](../indie/gottesdienst-regie.md)): Original PowerPoint playback via native C# host feeding MAIN and preview frames; NEXT steps animations.
- **LouvorJA PIANO** ([piano-louvor-ja.md](../indie/piano-louvor-ja.md)): PowerPoint/LibreOffice slideshows mirrored to audience screens.
- **SongPro** ([songpro.md](../indie/songpro.md)): Optional PowerPoint integration with preview, loop, slide ranges (needs PowerPoint). "End with black slide" setting; embedded files kept in a PowerPoint folder.
