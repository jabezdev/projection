# Display unplug/replug handling

Remembering and recovering projectors.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Remembers the projector across unplug and renumbering; steps aside on unplug and returns on reconnect; a newly connected screen never takes over a live output; "Detect displays" explains Windows mirroring.
- **VideoPsalm** ([videopsalm.md](../videopsalm.md)): Presentation screen chosen in Options with instant switch (1.27).
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): Targets stored by screen device ID, EDID monitor names; output returns to its monitor; extended desktop enabled/disabled automatically.
- **OpenLP** ([openlp.md](../openlp.md)): Live is hidden when screen setup changes.
- **OpenSong** ([opensong.md](../opensong.md)): Window-position memory when monitor reconnects; animations disabled to reduce flicker.
- **Quelea** ([quelea.md](../quelea.md)): Auto-extend to new display option.
- **AnchorCast** ([anchorcast.md](../indie/anchorcast.md)): Projection window survives projector disconnects.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): Secondary display auto-detect and hotplug.
- **Crater** ([crater.md](../indie/crater.md)): Output remembered by display name; drops to small preview when unplugged and returns.
- **Diatár** ([diatar.md](../indie/diatar.md)): Losing LAN connection blanks the receiver; reconnect resends slide.
- **eucaly** ([eucaly.md](../indie/eucaly.md)): Fail closed: assignments by display UUID; disconnected or mirrored monitor stops projection; explicit Show to resume. Reconnecting needs an explicit Show; monitors keep numbers and names like "Front Left TV".
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Outputs switch on automatically when a presentation starts or a display is plugged in, remembered by name.
- **GottesdienstRegie** ([gottesdienst-regie.md](../indie/gottesdienst-regie.md)): Spare-monitor switch moves MAIN while ON AIR carrying the slide over.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): Auto-reconnect when projector unplugged; windows replay last output after crash.
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): Detached renderers survive UI crash; screen setup by large on-screen numbers remembered per monitor set.
- **LuxPresenter** ([luxpresenter.md](../indie/luxpresenter.md)): Unplugged projector drops output behind control window; restored on replug.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Project Output assigns feeds to monitors; toasts if a cable disconnects. Persists if a cable disconnects; Escape closes projected windows.
- **MessageFlow Media** ([messageflow-media.md](../indie/messageflow-media.md)): Debounced display changes; output drops to a window if projector unplugged.
- **Pewbeam** ([pewbeam.md](../indie/pewbeam.md)): Projector unplug hides output instead of jumping to laptop; restores and remembers. Output restored to its display after unplug and remembered per output.
- **PraiseBase Presenter** ([praisebase-presenter.md](../indie/praisebase-presenter.md)): Rescans on Windows display changes; rescan menu. DisplaySettingsChanged handling plus manual Rescan screens.
- **SDB2** ([sdb2.md](../indie/sdb2.md)): Displays re-detected; missing display remembered across restarts.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Hides when projector goes off and returns with it.
- **TopPresenter** ([top-presenter.md](../indie/top-presenter.md)): Newly attached display prompts instead of silently moving a running output.
- **LouvorJA PIANO** ([piano-louvor-ja.md](../indie/piano-louvor-ja.md)): Monitor hot-plug handling across screens and Palco TVs.
