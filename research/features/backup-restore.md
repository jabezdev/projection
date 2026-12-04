# Backup and restore

Backups, auto-backup.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Automatic backup on every start (last five + one older), lockable; full `.gpbackup` ZIP64 with media and Bibles; import with skip/override/keep both.
- **FreeShow** ([freeshow.md](../freeshow.md)): "Backup everything" ZIP; weekly auto backups on by default, pruned; bundle all media.
- **Proclaim** ([proclaim.md](../proclaim.md)): `.prs` presentation backup and restore.
- **MediaShout** ([mediashout.md](../mediashout.md)): Script backups and Lyrics database backup/restore.
- **Holyrics** ([holyrics.md](../holyrics.md)): `.hbac` backups; Google Drive backup; copy the folder.
- **VideoPsalm** ([videopsalm.md](../videopsalm.md)): Backup songbooks, Bibles, media, settings; restore renames existing files to .ignore.
- **EasiSlides** ([easislides.md](../easislides.md)): Manual copy of data folder.
- **OpenLP** ([openlp.md](../openlp.md)): Copy data folder; backup prompt on upgrade.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): `.owadata.tar` export with optional password (OWAENC); settings export with credentials only in protected file.
- **Open Worship (Inno8)** ([openworship-inno8.md](../openworship-inno8.md)): JSON backup export; no restore.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Settings export/import (passwords excluded).
- **ProjectOn** ([projecton.md](../projecton.md)): Zip backup/restore; pre-migration DB backup.
- **AnchorCast** ([anchorcast.md](../indie/anchorcast.md)): Backup and restore.
- **BaryMusic** ([barymusic.md](../indie/barymusic.md)): Full server backup/restore; first-run restore instead of creating admin. Native archive with SHA-256 checksums verified on import.
- **CEFLYRICS** ([ceflyrics.md](../indie/ceflyrics.md)): Single-stream `.ceflyrics` backup with SHA-256 verified import in one transaction. .ceflyrics export with SHA-256 validation in one SQLite transaction.
- **ClearStage** ([clearstage.md](../indie/clearstage.md)): Daily and 30-minute backups untouched by factory reset; reversible reset; whole setup export/import. Uninstall offers app only or everything with Desktop backup.
- **Crater** ([crater.md](../indie/crater.md)): Copy data folder; atomic settings; pre-migration DB backups. Copy data folder; schedule .history copies; atomic settings; pre-migration DB backup.
- **Diatár** ([diatar.md](../indie/diatar.md)): ZIP backup/restore; USB-stick sync (DiaSync) with mirror and dry run.
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Nightly backups on server installs.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): Daily verified DB backups with restore offer.
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): Daily backups (VACUUM INTO); crash recovery.
- **Lumen Presenter (blue-tj01)** ([lumen-presenter.md](../indie/lumen-presenter.md)): 10-minute backups and before every import/restore. Replaced library kept as backup so restore is undoable; START OVER typed to reset.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Reset leaves lyric folders untouched. .ldset keeps .bak; factory reset leaves external lyric folders.
- **Omni Presenter** ([omni-presenter.md](../indie/omni-presenter.md)): ZIP backup with mandatory recovery snapshot before restore.
- **OpenAdoration** ([open-adoration.md](../indie/open-adoration.md)): `.oabak` with optional password encryption; pre-migration snapshot.
- **Open Sacred Music** ([open-sacred-music.md](../indie/open-sacred-music.md)): ZIP backup; OneDrive library location.
- **OpenPresenter (open-mission)** ([openpresenter-open-mission.md](../indie/openpresenter-open-mission.md)): `.opbackup`.
- **OpenWorship (Jay Cho)** ([openworship-jaycho.md](../indie/openworship-jaycho.md)): Self-healing migrations.
- **LouvorJA PIANO** ([piano-louvor-ja.md](../indie/piano-louvor-ja.md)): Backup/restore incl. Bible content.
- **Praisenter** ([praisenter.md](../indie/praisenter.md)): Atomic saving with copy-before-write; export/import between workspaces.
- **RAMEDIA** ([ramedia.md](../indie/ramedia.md)): Full ZIP of database plus media, auto-relaunch; pre-migration SQLite snapshots.
- **Scripture Pod** ([scripture-pod.md](../indie/scripture-pod.md)): One-file JSON backup with Bibles, media and settings; scheduled backups to cloud folder.
- **SDB2** ([sdb2.md](../indie/sdb2.md)): Dated backups, verified before use; never saves empty DB.
- **Sermon** ([sermon.md](../indie/sermon.md)): Manual and automatic backups; library export/import.
- **SoftProjector** ([softprojector.md](../indie/softprojector.md)): Single SQLite file copied as backup.
- **SongPro** ([songpro.md](../indie/songpro.md)): Incremental backup of DB, plans, media and settings; merge databases.
- **U-Control** ([u-control.md](../indie/u-control.md)): Full backup; state saved so server restart keeps owners.
- **WorshipDeck** ([worship-deck.md](../indie/worship-deck.md)): Factory reset.
- **Worship Him** ([worship-him.md](../indie/worship-him.md)): Automatic and manual backups.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): Daily backups; .wpmove one-file move.
- **Worship Q** ([worship-q.md](../indie/worship-q.md)): .worshipq backup, automatic before joining a church.
- **WorshipFlow Presenter** ([worshipflow-presenter.md](../indie/worshipflow-presenter.md)): JSON export/import.
- **Lentera Worship** ([lentera-worship.md](../indie/lentera-worship.md)): Export workspace, backgrounds or both, with limits on entry count, size and unsafe paths.
- **VisioBible** ([visiobible.md](../indie/visiobible.md)): Saving keeps previous songbook as _vbm.old.
