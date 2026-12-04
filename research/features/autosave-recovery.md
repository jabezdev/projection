# Autosave and crash recovery

Saving automatically, recovering after crashes.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): SQLite written atomically with retries for antivirus locks; corruption dialog offers restore, reset or quit.
- **MediaShout** ([mediashout.md](../mediashout.md)): Autosave (off by default); script backup system (7.5.2).
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): Auto-save of programs.
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): Autosave; automatic backup after abnormal exit; last 10 playlists.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Autosave and crash recovery.
- **Bible_Presenter (Tamil Nadu)** ([bible-presenter-tn.md](../indie/bible-presenter-tn.md)): localStorage autosave; `.prsn` export with collision comparison.
- **BibleTime presenter** ([bibletime-presenter.md](../indie/bibletime-presenter.md)): Autosave ~2 s after edits bound to a file with visible saved/failed state.
- **ClearStage** ([clearstage.md](../indie/clearstage.md)): Autosave; reopens on the same slide after crash and resumes media. After a crash reopens on the same slide and resumes video and music.
- **Crater** ([crater.md](../indie/crater.md)): Autosave plus last 10 versions in `.history`; clean quit empties working schedule, crash keeps it. Autosave seconds after change with 10 versions in .history; crash keeps working schedule.
- **GottesdienstRegie** ([gottesdienst-regie.md](../indie/gottesdienst-regie.md)): Crash-recovery checkpoints.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): Self-saving schedule; editor drafts recover prompt.
- **Lentera Worship** ([lentera-worship.md](../indie/lentera-worship.md)): 30-second autosave.
- **Lumen Presenter (blue-tj01)** ([lumen-presenter.md](../indie/lumen-presenter.md)): Live state persisted so restart never blanks the projector.
- **Reuna Presenter** ([reuna-presenter.md](../indie/reuna-presenter.md)): Autosave.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Every change saved as made; failed saves retry with backoff into "Not saved" folder. Unreadable settings kept as "(could not be read).json" and app starts with defaults; library tidies itself daily.
- **SolideoWorship** ([solideoworship.md](../indie/solideoworship.md)): Dirty schedule mirrored to recovery.sdw and restored after crash.
- **Worship Presentation Assistant** ([worship-presentation-assistant.md](../indie/worship-presentation-assistant.md)): Auto-save with retention 1 day to forever.
- **Worship Studio** ([worship-studio.md](../indie/worship-studio.md)): Browser autosave with newest-wins timestamp against the HTML snapshot.
