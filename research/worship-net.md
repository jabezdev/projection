# Worship.NET

Worship.NET is a free, open-source desktop church presentation application for projecting song lyrics, Bible scripture, images, and videos onto a secondary display. It was created by solo developer Brandon Woolcock (full name Brandon Cheng Woolcock, online handle `bobowk`, contact `brwck@yahoo.com` and `me@bobowk.me`), an engineer based in Melbourne, Australia who also built the website for Connect City Church in Australia; there is no company behind the project. The software is completely free with no paid tiers, subscriptions, or commercial add-ons, and is licensed under the Creative Commons Attribution 3.0 Unported (CC BY 3.0) license (`LICENSE.md/LICENSE.md` in the GitHub repository). It runs exclusively on Microsoft Windows (.NET Framework 4.7.2 / Windows Forms). Worship.NET was first released in **2020** (`v1.0.0` on **2020-07-15**), and its current and final public release is **1.0.5** (installer version `1.0.5`, assembly version `1.0.5.0`, ClickOnce manifest version `1.0.5.1`), published on **2020-07-23**. Researched on 2026-12-03 from the SourceForge project (`worship-net` REST API, activity log, RSS feed, project summary, wiki, screenshots, and the v1.0.5 `worshipNETSetup.exe` installer), the GitHub repository (`bobowk/Worship.NET` commits, release metadata, and the v1.0.0 `worshipNETSetup.exe` asset), CIL bytecode disassembly and PDB debug symbol inspection of the unpacked v1.0.0 and v1.0.5 executables, the official `WorshipNET` YouTube channel (`@worshipnet3968`), the developer's portfolio repository (`bobowk/bobowk.github.io`), Internet Archive Wayback Machine captures, and web searches.

## Development history

All public development of Worship.NET occurred over an eleven-day window in July 2020. Because every SourceForge installer upload reused the unversioned filename `/worshipNETSetup.exe` (overwriting prior installers) and the three source archives uploaded in July 2020 were later deleted from SourceForge, only two binary installers survive publicly: `v1.0.0` (`1.0.0.1`) on GitHub Releases and `v1.0.5` (`1.0.5.0` / `1.0.5.1`) on SourceForge. Intermediate dates below come from the SourceForge REST Activity API, internal Windows `FILETIME` build stamps inside both Inno Setup archives, GitHub commit/release metadata, and YouTube upload metadata (Melbourne local time is `UTC+10` AEST).

| When | Version | What landed |
|---|---|---|
| 2020-07-13 (20:12–21:18 AEST) | (pre-release) | Earliest file build timestamps preserved inside the Inno Setup manifest (recorded in developer local time, `UTC+10` AEST): `Worship.NET.exe.config` (`20:12:42 AEST`, default font `Arial, 15.75pt, style=Bold`, `shadowText = False`) and the three bundled XML Bible files: `Bibles\KJV` (`21:12:20 AEST`), `Bibles\NKJV` (`21:12:20 AEST`), and `Bibles\NIV` (`21:18:50 AEST`). |
| 2020-07-14 (18:03–21:02 AEST) | (pre-release) | Windows Media Player ActiveX interop assemblies generated (`Interop.WMPLib.dll` at `18:03:50 AEST`, `AxInterop.WMPLib.dll` at `18:03:52 AEST`), followed by a Visual Studio XML documentation temp file (`vsC27.tmp` at `21:02:12 AEST`) showing the initial 22-icon resource set. |
| 2020-07-15 06:55–07:05 UTC | v1.0.0 (`1.0.0.1`) | `Worship.NET.exe` (`1.0.0.0`) compiled at `16:57:22 AEST` (`06:57:22 UTC`). GitHub repository `bobowk/Worship.NET` created (`06:55:56 UTC`, commits stamped `+1000`). Four commits added `LICENSE.md/LICENSE.md` (CC BY 3.0 Unported), a 2-line `README.md`, and an empty `source` file deleted 18 seconds later (`07:00:06 UTC`). Release `v1.0.0` ("Worship.NET 1.0.0") published at `07:05:08 UTC` with `worshipNETSetup.exe` (`6,818,882` bytes, MD5 `7fcd341bbd7768984891ebd7206e5f6f`). Included `Current Set:` (`ListBox`) and `Slide Rack:` (`ListView`), a `View` menu toggling `Song List Panel` and `Verse Lookup Panel`, `<verse>`-delimited `.txt` songs with line-count and blank-line generators, NIV scripture lookup, image/video/custom slide projection, optional drop-shadow text, `File → Save Slide` PNG capture, and song printing. |
| 2020-07-15 07:43–09:40 UTC | 1.0.0 / early updates | SourceForge project `worship-net` registered (`2020-07-15`). Four uploads of `/worshipNETSetup.exe` pushed in two hours (`07:43:02`, `08:10:03`, `09:21:02`, and `09:35:03 UTC`), the `Home` wiki page touched (`08:53:16 UTC`, saved with empty body), and two source code archives published under `/Source/`: `worshipNETSource.zip` (`08:59:05 UTC`) and `worshipNET_ChurchPres_Source.rar` (`09:40:03 UTC`). |
| 2020-07-16 08:23:02 UTC | (unnumbered, 1.0.1–1.0.4 range) | Updated `/worshipNETSetup.exe` released on SourceForge. No separate release notes survive. |
| 2020-07-17 11:11–11:20 UTC | (unnumbered, 1.0.1–1.0.4 range) | Updated `/worshipNETSetup.exe` released on SourceForge (`11:11:03 UTC`), followed nine minutes later by a root-level source archive `/source.rar` (`11:20:02 UTC`). |
| 2020-07-18 15:55–15:57 UTC | (unnumbered, 1.0.1–1.0.4 range) | Updated `/worshipNETSetup.exe` (`15:55:04 UTC`) and `/source.rar` (`15:57:02 UTC`) released on SourceForge (early morning `2020-07-19 01:55–01:57 AEST`). |
| 2020-07-19 08:15:43 UTC | (tutorial video) | Official 4:11 walkthrough video *"Worship.NET Tutorial \| Free Lyric and Slide Projection Software"* uploaded to the `WorshipNET` YouTube channel (`@worshipnet3968`), demonstrating the pre-1.0.5 interface. |
| 2020-07-20 – 2020-07-21 (AEST) | (1.0.5 build prep) | Internal file timestamps inside the v1.0.5 installer show `Worship.NET.exe.config` updated (`2020-07-20 23:01:46 AEST`, raising default font to `Arial, 20pt, style=Bold`, setting `fontColour = White`, and enabling `shadowText = True` by default) and WMP interop DLLs regenerated (`2020-07-21 22:12:02–22:12:04 AEST`). |
| 2020-07-23 10:50–10:54 UTC | v1.0.5 (`1.0.5.0` / `1.0.5.1`) | `Worship.NET.exe` (`1.0.5.0`) compiled at `20:51:10 AEST` (`10:51:10 UTC`) and uploaded as the final public release of `/worshipNETSetup.exe` on SourceForge (`6,834,464` bytes, MD5 `2df945d76caa97cd1d1f0a279e93b9e3`, project icon refreshed `10:50:18 UTC`, file published `10:53:41 UTC`). Changelog posted in project description: UI overhaul replacing `Current Set` and toggleable panels with `Schedule:` (`ListView` with drag-and-drop reordering), `Output Rack:`, and a bottom 3-tab `TabControl` (`Songs`, `Scripture`, and a new `Images` thumbnail browser); right-click context menu on `Songs`; secondary-screen missing warning message; fix for multi-verse scripture selection using `¶` delimiters on button click and double-click; and a continuous 5 ms screen-capture timer (`Timer2`). |
| 2020-07-23 → 2026-12-03 | none | No further releases, commits, wiki edits, or YouTube uploads. Before 2022-09-22 (confirmed by Wayback Machine HTTP 301 error flash cookies), `/source.rar`, `/Source/worshipNET_ChurchPres_Source.rar`, and `/Source/worshipNETSource.zip` were removed from SourceForge, leaving only `worshipNETSetup.exe` (3,130 cumulative downloads on SourceForge and 10 on GitHub at research time). On 2024-03-12 the author briefly added a Worship.NET project card to his portfolio (`bobowk.github.io`) before removing it in a subsequent redesign. |

Patterns
- **Release cadence:** An intense nine-day sprint (2020-07-15 to 2020-07-23) produced one GitHub release (`v1.0.0`), eight SourceForge installer uploads, three source-archive uploads, and one YouTube tutorial, advancing from `1.0.0` to `1.0.5`. Despite the v1.0.5 changelog promising *"New tutorial video coming soon"* and *"More to come soon!"*, development stopped permanently after 2020-07-23.
- **Beta channels:** None. Every build was uploaded directly as the main Windows installer.
- **Source code availability:** Although billed as open-source on both GitHub and SourceForge, the GitHub repository (`bobowk/Worship.NET`) never held source code (its `source` file was blank and deleted before tagging `v1.0.0`), and all three `.zip`/`.rar` source archives on SourceForge were deleted prior to September 2022. However, both surviving installers ship un-obfuscated .NET MSIL assemblies alongside full PDB debug symbol files (`Worship.NET.pdb`) and VB XML documentation (`Worship.NET.xml`), preserving the complete class, method, control, and file structure (`C:\Users\brwck\source\repos\church presentation software\`).
- **Direction of development:** Focused on turning a minimal dual-list prototype (`Current Set` + `Slide Rack` with collapsible bottom panels in v1.0.0) into a cleaner, unified multi-pane church presenter (`Schedule` + `Output Rack` + `Songs`/`Scripture`/`Images` tabs in v1.0.5) with mouse drag-and-drop, keyboard shortcuts, and media management.
- **Recurring themes in fixes and unfinished edges:** Most v1.0.0 → v1.0.5 changes targeted UI ergonomics, display error handling, and list indexing bugs. Because v1.0.5 refactored the schedule and tab controls quickly and received no follow-up patch, several rough edges remain in the final binary:
  - Custom slides (`Add Slide`) are added to `Schedule:` with `Tag = "slide"`, whereas `addToSlideRack` only handles `"scripture"`, `"video"`, `"image"`, and `"song"`, preventing custom slides from loading into the Output Rack in v1.0.5 (in v1.0.0 they were inserted directly into `lyricChanger`).
  - The multi-verse selection bug noted in the v1.0.5 changelog was fixed in `Button18_Click` (`Add Verse/s To Schedule`) and `verseLookup_MouseDoubleClick`, but `verseLookup_KeyDown` (`Enter` key) still loops over `verseLookup.Items(0 .. SelectedItems.Count - 1)` instead of `SelectedItems`.
  - The `Images` tab `Refresh` button (`refreshMediaBTN_Click`) is wired to an empty `nop; ret` handler.
  - `Settings → General Settings` (`GeneralSettingsToolStripMenuItem`) is present in the menu bar with an icon, but disabled (`Enabled = False`) with no click handler.
  - `File → Print` in `View Song` calls `PrintDialog1.ShowDialog()` twice back-to-back before printing.
  - `SplashScreen` changed its version format string from `"Version {0}.{1:00}"` (v1.0.0) to `"Version {0}.{1:05}"` (v1.0.5) while passing `Version.Major` (`1`) and `Version.Minor` (`0`), rendering `"Version 1.00000"` at startup.
- **Ownership, pricing, and controversies:** None. Worship.NET has always been a solo, non-commercial freeware/open-source project with zero reviews or support tickets on SourceForge and no community disputes. (Unrelated similarly named software exists online, notably the commercial Windows shareware at `sundayworship.net` and various "OpenWorship" projects; none are connected to Brandon Woolcock's Worship.NET.)

## Features (current version)

All details below reflect **Worship.NET 1.0.5** (`1.0.5.0`), verified against the unpacked application files, WinForms designer initialization code, CIL method bodies, and official SourceForge screenshots. There are no Pro or paid-tier-only features; every capability is included in the single free build.

### Service planning / playlist
- **Two-stage live workflow (`Schedule` → `Output Rack`):**
  - Left pane: **Schedule** (`scheduleListBox`, a 2-column `ListView` with columns `Name` and `Contents`), holding ordered service items tagged internally as `song`, `scripture`, `image`, `video`, or `slide`.
  - Center pane: **Output Rack** (`lyricChanger`, a 2-column `ListView` with columns `Name` and `Contents`, header `Output Rack: <Item Name>`), displaying the individual slides/verses of whichever Schedule item is currently loaded.
- **Loading items to Output Rack:** Double-clicking an item in Schedule or pressing `Enter` invokes `addToSlideRack`, clearing `lyricChanger` and populating it with the item's slides. Every loaded item is automatically bracketed by two empty light-grey (`Color.Gainsboro`) padding rows — one at index `0` (selected initially) and one at the bottom — so operators can step cleanly onto or off a blank background slide without clearing the rack.
- **Reordering:** Drag-and-drop reordering within Schedule (`AllowDrop = True`, `DragDropEffects.Move` via `scheduleListBox_ItemDrag`, `DragEnter`, and `DragDrop`, inserting a cloned `ListViewItem` at the hovered row index or appending to the end if dropped on whitespace).
- **Schedule toolbar buttons (2×3 grid below Schedule):** `Edit`, `Remove`, `View`, `Add Image`, `Add Video`, and `Add Slide`. (`Timer1` enables `Edit` only when a `song` item is focused in Schedule.)
- **Removing items:** Clicking `Remove` or pressing `Delete` in Schedule prompts `"Removing an item from the schedule list will clear the output rack. Do you wish to continue?"` (`MessageBoxButtons.YesNoCancel`); confirming removes the Schedule row and clears both the Output Rack and live lyric text.
- **No persistent schedule files:** Service schedules exist only in memory for the current session; there is no Save Schedule or Open Schedule command.

### Songs and lyrics
- **File-per-song library:** Songs are stored as plain UTF-8 `.txt` files in `%USERPROFILE%\Documents\worshipNET\Songs\<Song Title>.txt`. On startup (`mainForm_Load`), Worship.NET creates this folder if missing and populates the `Songs` tab (`songListBox`) with every `.txt` filename (without extension).
- **Songs tab (`TabPage1`):**
  - Search bar (`Search:`): prefix lookup via `ListBox.FindString` as the user types, jumping selection to the matching song title (clearing the text box resets `SelectedIndex` to `-1`).
  - Action buttons: `Add Song` (appends song to Schedule), `Delete Song` (prompts `"Are you sure you want to delete this song?"` and permanently deletes `<Title>.txt` from `Documents\worshipNET\Songs\`), `New Song`, and `Edit Song`.
  - Keyboard and mouse shortcuts on song list: double-click or `Enter` adds the selected song to Schedule; `Delete` deletes the song file after confirmation; right-click opens `songlistContextMenuStrip` (`Edit Song`, `New Song`, `Delete Song`, `Add Song`).
- **Song Editor (`newSong`, `541×441` modal window, opened via `New Song`, `Edit Song`, Schedule `Edit`, or `File → Create New Song` / `Ctrl+N`):**
  - Fields: `Song Title:` (`TextBox1`) and main lyrics editor (`songTextbox`, `RichTextBox`). There are no author, copyright, CCLI number, key, tempo, or verse-order fields.
  - Slide delimiter: slides are separated by the literal tag `<verse>` on its own line (split via `String.Split({"<verse>"}, StringSplitOptions.RemoveEmptyEntries)`). Named section headers (`[Chorus]`, `[Bridge]`, etc.) are not parsed; if typed into lyrics, they project on screen as literal text.
  - Manual slide break button: `Add new verse` appends `<verse>` followed by a newline.
  - Built-in slide generators:
    - **Line-count generator:** `Add a verse every [N] lines.` (`NumericUpDown1`, range `1` to `6`, default `2`) + `Generate` button — removes empty lines and inserts `<verse>` before every `N`th line.
    - **Paragraph generator:** `Generate from Line Breaks` button — splits pasted lyrics into `<verse>` blocks wherever a blank line appears.
  - Saving: `Save Song` button or `File → Save` (`Ctrl+S`) strips empty lines, writes `%USERPROFILE%\Documents\worshipNET\Songs\<Title>.txt`, reloads `songListBox`, and closes the editor.
- **Lyric Viewer and Printing (`viewSong`, `363×545` dialog, opened via Schedule `View` button):**
  - Concatenates `"--- <Song Title> ---"` and all `<verse>` blocks into a `RichTextBox`.
  - `File → Print Preview` opens `PrintPreviewDialog`; `File → Print` (`Ctrl+P`) prints via `System.Drawing.Printing.PrintDocument` (handling portrait/landscape orientation and word-wrap pagination, though a duplicate `ShowDialog()` call opens the Windows `PrintDialog` twice before printing). `File → Close` (`Alt+F4`) closes the viewer.

### Chords and music
- Not supported. Worship.NET has no chord chart storage, ChordPro/OpenSong chord parsing, key transposition, sheet music rendering, or audio track player.

### Bible / Scripture
- **Bundled translations:** The installer writes three complete 66-book Protestant Bibles (`1,189` chapters and `31,102` verses each, Genesis through Revelation, encoded as `ISO-8859-1` XML with `<bible><b n="Book"><c n="1"><v n="1">`) to `{app}\Bibles\KJV` (`4,616,420` bytes), `{app}\Bibles\NIV` (`4,292,833` bytes), and `{app}\Bibles\NKJV` (`4,504,794` bytes).
- **UI translation lock:** In the `Scripture` tab (`TabPage2`), the translation `ComboBox` (`bibleVersion`) is disabled in designer code (`Enabled = False`) and populated only with `"NIV"`. At startup, `XDocument.Load("Bibles\NIV")` loads all `31,102` verses into the 2-column `Bible` `ListView` (`Verse`, `Text`, `MultiSelect = True`). Switching to the bundled `KJV` or `NKJV` files is not exposed in the UI without manually renaming files in `{app}\Bibles\`.
- **Search modes:**
  - `Verse Lookup` (watermarked `"Eg. John 3:16"`, triggered by `Enter` or search button): case-insensitive `StartsWith` match against `"<Book> <Chapter>:<Verse> "`, selecting all matching rows (e.g., an entire chapter `"John 3:"` or single verse `"John 3:16"`) and scrolling the first match into view via `EnsureVisible`.
  - `Text Lookup` (watermarked `"Eg. For God so loved the world, that he gave his only begotten Son, that whosoever believeth on him should not perish, but have eternal life."`, triggered by `Enter` or search button): case-insensitive substring match (`Contains`) across all `31,102` verse texts, selecting every matching verse and scrolling to the first hit.
- **Adding and projecting passages:**
  - Selecting one or multiple rows and clicking `Add Verse/s To Schedule` or double-clicking joins the selected verse texts with a pilcrow delimiter (`¶`) and formats a combined title (`"<Book> <StartChapter>:<StartVerse>-<EndVerse>"`). Selecting verses across two different books displays `"Please select verses from the same book only."` (Pressing `Enter` in the verse list triggers an older handler that erroneously reads from `Items(0)` upward rather than `SelectedItems`.)
  - In the Output Rack, each `¶`-delimited verse becomes an individual slide whose projected text consists of the verse body followed by a newline and the passage reference.

### Slides and presentations (PowerPoint / PDF / Keynote)
- PowerPoint (`.ppt`/`.pptx`), PDF, Keynote, OpenDocument, and HTML presentations cannot be imported or controlled.
- **Custom text slides (`Slide Editor`):** Clicking `Add Slide` opens a `424×215` dialog (`addSlide`) with `Slide Name:` and `Slide Text:` fields (rejecting empty inputs with `"You have left a field/s blank"`). In v1.0.5, `Add Slide` adds a Schedule entry with `Tag = "slide"`, which is non-functional when double-clicked because `addToSlideRack` lacks a `"slide"` branch.

### Media (images, video, audio, backgrounds)
- **Supported media formats:**
  - Images: `.jpg` and `.png` (`Image files (*.jpg, *.png) | *.jpg; *.png`).
  - Videos: `.mp4`, `.avi`, and `.mov` (`Video files (*.mp4, *.avi, *.mov) | *.mp4; *.avi;*.mov`), plus any codec decodable by the host system's Windows Media Player engine.
  - Standalone audio: none.
- **Images tab (`TabPage3`, added in v1.0.5):**
  - Displays thumbnails (`mediaListView` with `LargeImageList`) of all files in `%USERPROFILE%\Documents\worshipNET\Images\`.
  - Controls: `Add to Schedule` (or double-clicking a thumbnail) queues the image as a standalone slide item; `Add Image` copies a chosen `.jpg`/`.png` into `Documents\worshipNET\Images\` and rebuilds the thumbnail view; `Set as Background` immediately applies the selected image as the global lyric background and saves it to settings; `Open File Location` opens `Documents\worshipNET\Images\` in Windows Explorer; `Refresh` is present in the UI but has an empty click handler.
  - Standalone images can also be added from any directory (defaulting to `MyPictures`) via Schedule `Add Image`, and inspected in a `375×305` `View Image` window (`imageView`) via Schedule `View` (when the item path contains `C:\` and `.png`/`.PNG`/`.jpg`/`.JPG`).
- **Video projection:**
  - Added via Schedule `Add Video` (defaulting to `MyPictures`) and loaded into the Output Rack between two blank padding rows.
  - Clicking the video row hides lyric text boxes and plays the file simultaneously in two `AxWindowsMediaPlayer` controls: `mainForm.mdiaPlayer` (with transport bar, seek slider, volume slider, elapsed time, and bitrate readout) and `lyricOutput.mdiaPlayer` (chromeless `uiMode = "none"`, docked full-window, and forced to `settings.mute = True` on `Timer1` so audio is not doubled). Play, pause, stop, and scrubber position changes on the operator player are mirrored to the audience player via `PlayStateChange` and `PositionChange` events. Videos cannot loop automatically or act as motion backgrounds behind lyrics.

### Live input (cameras, NDI, capture)
- Not supported. Worship.NET cannot ingest webcams, capture cards, or NDI video feeds.

### Text styling and themes / templates
- **Global styling only:** Configured in `Settings → Presentation Settings` (`presentationSettings`, `471×240` modal dialog) with a live preview box (`Panel1` + `Label1`). There are no per-song themes, per-slide overrides, or saved style templates.
- **Typography:**
  - `Change Font` opens the standard Windows `FontDialog` (any installed system font family, point size, and `Bold`/`Italic`/`Underline`/`Strikeout` style). Default in v1.0.5 is `Arial, 20pt, style=Bold`.
  - Font color swatch (`Button6`) opens `ColorDialog` (default `White`).
  - `Text Shadow` (`CheckBox1`, default `True` in v1.0.5): toggles a black duplicate `TransparentRichTextBox` (`shadowLyricPreview`, `ForeColor = Color.Black`) layered directly behind the foreground text at `X + 2` pixels and slightly lower vertical center (`(panelHeight - textHeight) / 1.95` vs `/ 2.0`).
  - Alignment: always horizontally and vertically centered within the preview panel; no left/right/top/bottom/lower-third alignment, text outlines, or margin controls.
- **Background styling:**
  - `Colour:` swatch (`Button2`) sets the solid background color via `ColorDialog` (default `Black`).
  - `Image:` button (`Button3`) selects a `.jpg`/`.png` global background (copied to `Documents\worshipNET\Images\` and stretched to fill the panel via `BackgroundImageLayout.Stretch`); `Clear Image` (`Button4`) removes the background image and reverts to the solid color. Quick background swaps are also available from the main window's `Change Background` button and `Options → Presentation Options → Change Background`.

### Transitions and animations
- Not supported. All slide changes, background switches, text hide/show toggles, and black/white blackouts cut instantaneously.

### Audience output and multiple screens
- **Dual-screen presentation (`lyricOutput`):**
  - Started via `Present [F5]` button or `Options → Present` (`F5`); closed via `Stop Presenting [F6]` button or `Options → Stop Presenting` (`F6`).
  - Requires at least two displays configured in Windows Extended Desktop mode: Worship.NET indexes `Screen.AllScreens(1)` directly, places `lyricOutput` (`FormBorderStyle.None`, `BackColor = Color.Black`) at `Screen.AllScreens(1).Bounds.Location + (100, 100)`, and maximizes it (`FormWindowState.Maximized`) on load. If `Screen.AllScreens(1)` does not exist, Worship.NET catches the exception and displays `"Secondary screen not detected! Check your display settings and try again."` There is no display picker for systems with three or more monitors.
- **Live control buttons (`Presentation Options:` panel on the right):**
  - `Normal [F1]` (`F1` / `Options → Presentation Options → Normal Text`): shows lyric text (and shadow if enabled), hides the blackout/whiteout overlay, and restores video visibility if a video is loaded.
  - `Hide Text [F2]` (`F2` / `Options → Presentation Options → Hide Text`): hides foreground and shadow lyric text while keeping the current background image or solid color projected.
  - `Black` (`blackBTN`): stops and hides video players, hides lyric text, and covers the output with a solid black panel (`blackoutPanel`).
  - `White` (`whtieBTN`): stops and hides video players, hides lyric text, and covers the output with a solid white panel (`blackoutPanel`).
  - `Clear Slide Rack`: confirms `"Are you sure you want to clear the slide rack?"`, clears `lyricChanger` and lyric text, stops video, and resets to the default background.

### Stage / confidence display
- Not supported. Only one audience output window (`lyricOutput`) exists, with no stage display, confidence monitor, chord/lyric view, or speaker notes.

### Remote control and mobile apps
- Not supported. Worship.NET opens no network sockets and has no web remote or iOS/Android companion app.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- No NDI output, SDI/DeckLink hardware key/fill, Spout, RTMP streaming, or lower-third broadcast mode is built in. (A `500 ms` timer in `lyricOutput` calls `Bitmap.MakeTransparent(bmp.GetPixel(0, 0))` on `PictureBox1`'s bitmap, which only exposes `PictureBox1`'s own black `BackColor`; external streaming software such as OBS must use Window/Display Capture with color or chroma keying against a chosen solid background color.)

### Timers and messages
- Not supported. There are no countdown timers, clocks, or stage/nursery alert messages.

### Integrations
- None. There are no integrations with Planning Center, CCLI SongSelect, MIDI, DMX/Art-Net, Elgato Stream Deck, OBS WebSocket, or external APIs.

### Cloud, sync and collaboration
- Not supported. All application data is stored strictly in local user folders on the Windows machine.

### Import / export and backup
- **Import:** Plain `.txt` song files placed in `%USERPROFILE%\Documents\worshipNET\Songs\` (using `<verse>` slide separators) and `.jpg`/`.png` images placed in `%USERPROFILE%\Documents\worshipNET\Images\` are loaded automatically at launch. No third-party song or Bible file importers exist.
- **Export:**
  - `File → Save Slide` captures the current `lyricPreviewPanel` via `TakeScreenShot` and saves a `.png` image with a random 10-character alphanumeric name to `%USERPROFILE%\Documents\worshipNET\Saved Slides\<10chars>.png`, showing `"Slide has been saved @ <path>"`.
  - Songs can be printed from `View Song` (`Ctrl+P`).
  - There is no database backup/restore archive or schedule export.

### App, settings and languages
- **Windowing:** Main window (`mainForm`) starts maximized (`WindowState = Maximized`) with a `1100×600` minimum size (`ClientSize = 1084×561`), preceded by a borderless `496×303` startup `SplashScreen` and accompanied by `Help → About` (`AboutBox1`, `414×276`).
- **Menu bar structure (`mainForm.MenuStrip1`):**
  - `File`: `Create New Song` (`Ctrl+N`), `Save Slide`, `Exit` (`Alt+F4`).
  - `Options`: `Present` (`F5`), `Stop Presenting` (`F6`), and submenu `Presentation Options` → `Normal Text` (`F1`), `Hide Text` (`F2`), `Change Background`.
  - `Settings`: `General Settings` (greyed out, `Enabled = False`), `Presentation Settings`.
  - `Help`: `About`.
  - Note: v1.0.0 also had a top-level `View` menu (`Song List Panel` and `Verse Lookup Panel` checkable items), which was removed in v1.0.5 when the bottom `TabControl` (`Songs`, `Scripture`, `Images`) was introduced.
- **Settings persistence:** `Settings → Presentation Settings` saves five active settings (`Font`, `fontColour`, `backColour`, `backgroundImage`, and `shadowText`, plus two unused defaults `backgroundColourBool` and `backgroundColourFont`) via `.NET` `ApplicationSettingsBase` (`worship_net.Settings` in `%LOCALAPPDATA%`).
- **Keyboard shortcuts:**

| Shortcut | Scope | Action |
|---|---|---|
| `F1` | Main window (`Options → Presentation Options`) | `Normal Text` — show lyrics / clear blackout or whiteout |
| `F2` | Main window (`Options → Presentation Options`) | `Hide Text` — hide lyrics while keeping background visible |
| `F5` | Main window (`Options → Present`) | Open audience output window on secondary monitor |
| `F6` | Main window (`Options → Stop Presenting`) | Close audience output window |
| `Ctrl+N` | Main window (`File → Create New Song`) | Open blank `Song Editor` dialog |
| `Ctrl+S` | `Song Editor` (`File → Save`) | Save `.txt` song file to `Documents\worshipNET\Songs\` |
| `Ctrl+P` | `View Song` (`File → Print`) | Print song lyrics via Windows print dialog |
| `Alt+F4` | Main window / `View Song` | Exit Worship.NET / close `View Song` dialog |
| `Up` / `Down` | `Output Rack` (`lyricChanger`) | Step to previous / next slide live |
| `Enter` | `Schedule`, `Songs`, `Verse Lookup`, `Text Lookup` | Load schedule item to Output Rack, add song to Schedule, or run scripture search |
| `Delete` | `Schedule`, `Songs` | Remove selected schedule item or delete `.txt` song from disk (with confirmation) |

- **Languages:** English (`en`) UI only.

### Licensing and pricing
- **License:** Creative Commons Attribution 3.0 Unported (`CC BY 3.0`), committed in `LICENSE.md/LICENSE.md` in `bobowk/Worship.NET`.
- **Pricing:** Free (`$0` USD/AUD as of 2026-12-03), with no registration, watermark, ads, donations, or commercial edition.

## Tech stack

### Confirmed
Established directly from the unpacked `v1.0.0` (`6,818,882` bytes) and `v1.0.5` (`6,834,464` bytes) Inno Setup installers, `Worship.NET.exe` ECMA-335 CLR metadata and CIL disassembly, `Worship.NET.pdb`, `Worship.NET.exe.config`, and `Worship.NET.exe.manifest`:

- **Language and runtime:** **Visual Basic .NET (VB.NET)** targeting **.NET Framework 4.7.2** (`CLR v4.0.30319`, `processorArchitecture="msil"`). Confirmed by `Microsoft.VisualBasic 10.0.0.0` assembly reference, VB `My` namespace classes (`worship_net.My.MyApplication`, `MyProject`, `MySettings`), `<supportedRuntime version="v4.0" sku=".NETFramework,Version=v4.7.2" />` in `Worship.NET.exe.config`, and `.vb` source paths in `Worship.NET.pdb` (`AboutBox1.vb`, `addSlide.vb`, `DoubleBufferedPanel.vb`, `imageView.vb`, `lyricOutput.vb`, `mainForm.vb`, `newSong.vb`, `presentationSettings.vb`, `SplashScreen.vb`, `TransparentRichTextBox.vb`, `viewSong.vb`).
- **UI framework:** **Windows Forms (`System.Windows.Forms 4.0.0.0`)** and **GDI+ (`System.Drawing 4.0.0.0`)**, supplemented by:
  - `worship_net.DoubleBufferedPanel`: `System.Windows.Forms.Panel` subclass setting `DoubleBuffered = True` for `lyricPreviewPanel`.
  - `worship_net.TransparentRichTextBox`: `System.Windows.Forms.RichTextBox` subclass P/Invoking `kernel32.dll!LoadLibraryW("msftedit.dll")` and overriding `CreateParams` to use the Win32 `RICHEDIT50W` class with `ExStyle |= 0x20` (`WS_EX_TRANSPARENT`) so lyrics and drop-shadow text render transparently over background images.
  - `worship_net.lyricOutput`: P/Invokes `user32.dll!HideCaret`.
  - `ChreneLib.dll` (`1.0.0.0`, `.NET Framework 4.0`, 7,680 bytes, built 2012-01-25 from `C:\Users\Croell\Desktop\ChreneLib\...`): third-party WinForms control library providing `ChreneLib.Controls.TextBoxes.CTextBox` for watermarked scripture search boxes (`verseLookupTextBox` and `TextLookupTextBox`).
- **Audience output rendering engine (screen-capture pipeline):** Rather than rendering text and backgrounds independently on the secondary form, `mainForm.TakeScreenShot` allocates a `System.Drawing.Bitmap` matching `lyricPreviewPanel`'s pixel size (`446×251` at default window dimensions, `Anchor = None`) and calls `System.Drawing.Graphics.CopyFromScreen(lyricPreviewPanel.PointToScreen(New Point(0, 0)), ...)` to scrape the operator's preview panel straight from the desktop framebuffer. In v1.0.5, `Timer2` (`Interval = 5` ms, `Enabled = True`) continuously copies `lyricPreviewPanel` into `lyricOutput.PictureBox1.Image` (`PictureBoxSizeMode.StretchImage`), supplemented by one-shot `LyricScreenshotTimer` (`50` ms) and `lyricScreenshotTimer2` (`135` ms). Consequently, output resolution equals the on-screen pixel size of `lyricPreviewPanel` stretched to the projector, and any window overlapping `lyricPreviewPanel` on the primary monitor is captured onto the audience screen.
- **Video playback engine:** **Windows Media Player ActiveX control** (`wmp.dll`) via generated COM interop wrappers `AxInterop.WMPLib.dll` (`1.0.0.0`, 53,760 bytes) and `Interop.WMPLib.dll` (`1.0.0.0`, 330,752 bytes), instantiating `AxWMPLib.AxWindowsMediaPlayer` on both `mainForm` and `lyricOutput`.
- **Database and local storage:** File-based with no database engine:
  - Songs: plain-text `.txt` files with `<verse>` delimiters in `%USERPROFILE%\Documents\worshipNET\Songs\`.
  - Images & Saved Slides: `.jpg`/`.png` files in `%USERPROFILE%\Documents\worshipNET\Images\` and `%USERPROFILE%\Documents\worshipNET\Saved Slides\`.
  - Bibles: XML files (`{app}\Bibles\NIV`, `KJV`, `NKJV`) parsed via LINQ to XML (`System.Xml.Linq.XDocument`). All three XML files (`13.41 MB` combined) are also embedded as manifest resources (`worship_net.NIV`, `worship_net.KJV`, `worship_net.NKJV`) inside `Worship.NET.exe` (`14,886,400` bytes), even though runtime code loads them from the `Bibles\` folder on disk.
  - Settings: `.NET` user-scoped XML configuration (`System.Configuration.ClientSettingsSection` / `worship_net.Settings`).
- **Networking and cloud backend:** None. No HTTP, TCP, UDP, or WebSocket APIs are referenced anywhere in the assembly.
- **Packaging and updater:** Packaged with **Inno Setup 6.0.0 (Unicode)** (`Inno Setup Setup Data (6.0.0) (u)`, `AppId = {{AF7FCC7C-32BC-42A1-8B0A-5E774BFEFF28}`, solid LZMA1 compression with x86 `E8`/`E9` call filtering, default path `{autopf}\Worship.NET`, optional desktop shortcut). The installer bundles the raw Visual Studio build/publish output directory — including ClickOnce manifests (`Worship.NET.application`, `Worship.NET.exe.manifest`), debug symbols (`Worship.NET.pdb`), XML docs (`Worship.NET.xml`), and temp file `vsC27.tmp`. There is no auto-update mechanism.
- **VB.NET project structure (from `Worship.NET.pdb`):** Solution directory `C:\Users\brwck\source\repos\church presentation software\church presentation software\`, root namespace `worship_net`, assembly GUID `796fdae8-e223-4a3b-ba02-001900c24b0a`, containing 11 custom classes/forms:
  - `mainForm` (`mainForm.vb` / `.Designer.vb`): primary operator interface, schedule, tabs, preview, WMP host, and screen-capture timers.
  - `lyricOutput` (`lyricOutput.vb` / `.Designer.vb`): borderless secondary-screen audience window (`PictureBox1` + muted `AxWindowsMediaPlayer`).
  - `newSong` (`newSong.vb` / `.Designer.vb`): `Song Editor` modal with `<verse>` tag insertion and line/paragraph generators.
  - `viewSong` (`viewSong.vb` / `.Designer.vb`): `View Song` modal with `PrintDocument` / `PrintPreviewDialog` support.
  - `addSlide` (`addSlide.vb` / `.Designer.vb`): `Slide Editor` modal for custom text slides.
  - `imageView` (`imageView.vb` / `.Designer.vb`): `View Image` modal previewer.
  - `presentationSettings` (`presentationSettings.vb` / `.Designer.vb`): font, color, text-shadow, and background settings dialog.
  - `SplashScreen` (`SplashScreen.vb` / `.Designer.vb`) and `AboutBox1` (`AboutBox1.vb` / `.Designer.vb`): startup splash and About box.
  - `DoubleBufferedPanel` (`DoubleBufferedPanel.vb`) and `TransparentRichTextBox` (`TransparentRichTextBox.vb`): custom flicker-free panel and Win32 `RICHEDIT50W` transparent text controls.
- **Installed file manifest (Worship.NET 1.0.5 `worshipNETSetup.exe`, `28,927,670` bytes uncompressed):**

| Installed path | Size (bytes) | Build timestamp (`AEST`) | SHA-1 | Role |
|---|---:|---|---|---|
| `{app}\Worship.NET.exe` | 14,886,400 | 2020-07-23 20:51:10 | `c9152c2dae75f074b4f87b0130cc55cd17674cd3` | Main VB.NET executable (`1.0.5.0`) + 13.4 MB embedded Bible resources |
| `{app}\Bibles\KJV` | 4,616,420 | 2020-07-13 21:12:20 | `b0d6a8547c1374f22d3bc938e89174545d8ce2f6` | King James Version XML Bible (66 books, 31,102 verses; unused in UI) |
| `{app}\Bibles\NIV` | 4,292,833 | 2020-07-13 21:18:50 | `35160e63cff14d9aafea0571099f44c61e6824fe` | New International Version XML Bible (66 books, 31,102 verses; active) |
| `{app}\Bibles\NKJV` | 4,504,794 | 2020-07-13 21:12:20 | `2225fdd87f0b5bc6196d1701feae371731f98a5e` | New King James Version XML Bible (66 books, 31,102 verses; unused in UI) |
| `{app}\Interop.WMPLib.dll` | 330,752 | 2020-07-21 22:12:02 | `307980f715248a9cc5ab8290f9a94f1958a03455` | COM interop assembly for Windows Media Player (`WMPLib`) |
| `{app}\Worship.NET.pdb` | 214,528 | 2020-07-23 20:51:10 | `844e04eee7a6e7eccd3d1416ef3e4a930e346478` | Microsoft PDB v7.00 debug symbols |
| `{app}\AxInterop.WMPLib.dll` | 53,760 | 2020-07-21 22:12:04 | `239a4e01a0a529f0f116698782a5e22675297051` | WinForms ActiveX wrapper (`AxWindowsMediaPlayer`) |
| `{app}\ChreneLib.dll` | 7,680 | 2012-01-25 17:53:06 | `f2e27db9818380d9d66a53cee94934fb1d754d47` | Third-party `CTextBox` watermark textbox control |
| `{app}\Worship.NET.exe.manifest` | 7,014 | 2020-07-23 20:51:10 | `96b6195f7e4e153a117e46e3b38214606b2df0b9` | ClickOnce application manifest (`1.0.5.1`) |
| `{app}\Worship.NET.xml` | 4,783 | 2020-07-23 20:51:10 | `754b8954d7009fc431362e877762294e7afc31a6` | VB compiler XML documentation file |
| `{app}\vsC27.tmp` | 4,115 | 2020-07-14 21:02:12 | `62daf7965199a584ea82573556c960ff90be8d45` | Leftover Visual Studio XML doc temp file from pre-release build |
| `{app}\Worship.NET.exe.config` | 2,750 | 2020-07-20 23:01:46 | `a2ce21ff32facc71a3e75e444b3602e6beb04b67` | `.NET Framework 4.7.2` runtime and default user settings XML |
| `{app}\Worship.NET.application` | 1,841 | 2020-07-23 20:51:10 | `2ff08e038b883e66da35280b42dc792c492de81e` | ClickOnce deployment manifest (`1.0.5.1`) |

- **OS and hardware requirements:** Windows 7 SP1 or later (required by `.NET Framework 4.7.2`, although `Worship.NET.exe.manifest` leaves the default Visual Studio `osVersionInfo` stub `5.1.2600.0`), Windows Media Player component installed for video playback, `1100×600` minimum primary display resolution, and a second monitor (`Screen.AllScreens[1]`) required to activate `Present [F5]`.

### Inferred
- **IDE and build environment:** **Microsoft Visual Studio 2019 (v16.5)** on Windows 10, inferred from `GeneratedCodeAttribute` tool versions embedded in `Worship.NET.exe` (`StronglyTypedResourceBuilder 16.0.0.0` and `Microsoft.VisualStudio.Editors.SettingsDesigner.SettingsSingleFileGenerator 16.5.0.0`), the default Visual Studio 2019 repository path `C:\Users\brwck\source\repos\church presentation software\`, and Windows 10 window chrome in the developer's screenshots.
- **UI icon set:** **Yusuke Kamiyamane's Fugue Icons** (16×16 pixel icons), inferred from exact resource property names in `Worship.NET.xml` matching Fugue Icons filenames verbatim (`application-split-vertical`, `arrow-circle-double-135`, `document--plus`, `edit-style`, `image-sunset.png`, `music--plus`, `music-beam.png`, `printer-monochrome`, `script-text.png`, `slide--minus`, `slide--plus`).
- **Bible XML corpus origin:** Publicly circulated **OpenSong / XML Bible** files (`<bible><b n="..."><c n="..."><v n="...">` in `ISO-8859-1`), inferred from the identical three-letter element/attribute schema (`b`/`c`/`v` with `@n`).

## Sources

- SourceForge project page: https://sourceforge.net/projects/worship-net/
- SourceForge external homepage alias: https://worship-net.sourceforge.io
- SourceForge REST project metadata API: https://sourceforge.net/rest/p/worship-net
- SourceForge REST activity timeline API: https://sourceforge.net/rest/p/worship-net/activity?limit=200
- SourceForge REST wiki API: https://sourceforge.net/rest/p/worship-net/wiki/Home
- SourceForge files directory and v1.0.5 installer (`worshipNETSetup.exe`): https://sourceforge.net/projects/worship-net/files/
- SourceForge files RSS feed: https://sourceforge.net/projects/worship-net/rss
- SourceForge screenshots: https://sourceforge.net/p/worship-net/screenshot/sc2.png, https://sourceforge.net/p/worship-net/screenshot/sc3.png, https://sourceforge.net/p/worship-net/screenshot/sc4.png, https://sourceforge.net/p/worship-net/screenshot/sc5.png
- SourceForge developer profile (`bobowk` / Brandon Woolcock): https://sourceforge.net/u/bobowk/profile/
- GitHub repository (`bobowk/Worship.NET`): https://github.com/bobowk/Worship.NET
- GitHub repository API & v1.0.0 release metadata (`worshipNETSetup.exe`): https://api.github.com/repos/bobowk/Worship.NET and https://api.github.com/repos/bobowk/Worship.NET/releases
- Official YouTube channel (`WorshipNET`): https://www.youtube.com/@worshipnet3968
- Official YouTube tutorial video (*"Worship.NET Tutorial | Free Lyric and Slide Projection Software"*, uploaded 2020-07-19): https://www.youtube.com/watch?v=Y3OP3hd6twA
- Developer personal portfolio repository (`bobowk/bobowk.github.io`, including commit `72346dd` referencing Worship.NET and Melbourne bio): https://github.com/bobowk/bobowk.github.io
- Connect City Church website (crediting site creator Brandon Woolcock in Australia): https://connectcity.church
- Internet Archive Wayback Machine CDX and archived SourceForge file snapshots (2022-09-22 and 2022-10-20): https://web.archive.org/web/20220922063103/https://sourceforge.net/projects/worship-net/files/
