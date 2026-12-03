# Vista (Pipeline Youth Media)

Vista is a small, open-source Windows desktop worship presentation app that the GitLab project describes as an "Alternative Software to EasyWorship". It is built by Steven Ondieki (GitLab `sondieki`) under the `pipeline-youth/media` group. The app is local-first: you search a song library, preview its slides, and send them to a separate output window on a second screen. It is Windows-only and distributed as an Inno Setup installer (`VistaInstaller.exe`) plus a PyInstaller exe. The licence is Apache-2.0 and there is no price. The only release is **v1.0 (2026-06-29)**, and the last repository activity was 2026-11-30. The project is tiny: 0 stars, 0 forks, 7 commits on `master`, about 1,000 lines of Python. The shipped song library is a Swahili hymnal ("Nyimbo za Kristo").

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-06-28 | initial commits | Repo created, `requirements.txt`, default lyrics ("Nyimbo za Kristo"), settings page, controller-window styling |
| 2026-06-28 | `application/2026.06.28.Vista.exe` | A prebuilt exe was committed to the repo |
| 2026-06-29 | v1.0 | The only release. It has no notes, and its asset is `VistaInstaller.exe` in the package registry. `installer.iss` is versioned `1.0.0` |
| 2026-07-04 | (docs) | Static landing page and docs added under `docs/` (Jekyll-style `_config.yml`, `index.html`, `faq.md`, `features.md`, `user-guide.md`, `getting-started.md`) |
| 2026-11-30 | (activity) | Last recorded project activity. The commit list I fetched shows nothing newer than 2026-07-04, so this was probably a non-commit change |

## Features (current version)

- **Song library**
  - Loads `lyrics.json`, a JSON array of `{title, number, lyrics}` objects. A user copy in `%LOCALAPPDATA%\Vista\lyrics.json` takes priority over the copy bundled with the app (`load_library`).
  - Song count label and a live filter box that matches title or lyrics.
- **Preview**
  - Selecting a song shows its slide list and a slide count.
  - A preview pane renders the selected slide before it goes live.
- **Navigation**
  - Space or PageDown goes to the next slide, Backspace or PageUp to the previous, Home to the first, End to the last (these work while the slide list has focus).
- **Output window**
  - A separate output window fed from the controller.
  - It can be transparent (the default) or a solid colour.
  - Font size scales automatically between a minimum and a maximum.
- **Output settings page**
  - Width, height, minimum and maximum font size, a transparent-output toggle, and a colour picker for the background.
  - Defaults are 1500×250 with a font range of 12–120 and a black background.
  - Settings are saved to `%LOCALAPPDATA%\Vista\settings.json` and clamped on load (`normalize_settings`, `clamp_int`).
- **Offline**
  - No account and no network. The FAQ states this explicitly.
- **Packaging**
  - One-file windowed PyInstaller build, then an Inno Setup wizard (admin, x64, optional desktop icon, Apache licence page).
- **Not present** (verified from the file tree and docs): scripture, media/video, image backgrounds, song editor or import UI, remote control, and NDI or other video output.

## Innovative ideas

Vista is a very small project, so little of it is new in absolute terms. These are the few distinctive design choices, each with evidence.

1. **A lower-third-shaped output by default.** The default output window is 1500×250 and *transparent* (`app_settings.DEFAULT_SETTINGS`). That is a strip a few lines tall, not a full 16:9 slide. It suits being keyed or overlaid onto a camera or stream feed, or onto a narrow LED or projector strip. Most worship software defaults to full-screen slides, so this shows the author expects Vista to be used for captions or lyrics overlays. This is inferred from the defaults, and the docs do not say it.
2. **Output sized by explicit pixels, not by display.** Output width and height are plain settings, and the docs describe a "dedicated output window" that the user sizes and places. Display auto-detection is not the primary model, because the output is just a resizable window. This also lets it work with capture and window-share tools, although the docs do not claim that use.
3. **Fit-to-box text rendering with outline and shadow.** `helpers.PresentationRenderer` is a custom `QWidget` painted with `QPainter`. It searches for the largest font between the min and max settings that fits the box (`find_best_font`, using `QFontMetrics`). It draws text through a `QPainterPath` outline (5 px black) plus an offset translucent drop shadow. The result is readable lyrics over any background, or over nothing when the window is transparent, and no separate image or video layer is needed. Both the preview and the live output use the same renderer.
4. **Chorus auto-expansion at the data layer.** `insert_chorus_after_each_verse` rewrites a hymn at import time so the `CHORUS:` stanza is repeated after every verse, and `clean_song_file` strips the title out of the body. This is the common hymnal convention where the refrain is printed once. Many apps need a manual arrangement or a section order, and here the repetition is baked into the stored lyrics. The cost is that arrangement information is lost, so this is a pragmatic shortcut and not a data model.
5. **Slides come from blank-line stanzas in a flat JSON file.** A song is `{title, number, lyrics}` and slides are the `\n\n`-separated stanzas. Bundled data with a per-user override in `%LOCALAPPDATA%` gives trivially portable libraries that can be edited in any text editor. It is minimal, but it is easy to hand-edit and diff.
6. **Bundled regional hymnal as the default content.** The shipped library is a Swahili hymnal numbered "1 - U Mtakatifu…", and the author's email and commit style point to East Africa (Kenya). This is relevant context for lyrics and number-based song lookup: songs have a `number` field and titles are prefixed with the number. Locale-specific content and not generic CCLI-style licensing is the selling point.

> [!NOTE]
> Most of the "innovation" is the author's use of defaults and a minimal scope, and the project is explicit about being a "lightweight EasyWorship alternative". There is no sync, AI, remote control, or database.

## Tech stack

**Confirmed**
- Python with PySide6 6.11.1 (Qt for Python) for both windows, from `requirements.txt` and the imports in `main.py`, `controller_window.py` and `output.py`.
- BeautifulSoup4 (`html_to_text`, which converts `<br>` and HTML lyrics to text).
- PyInstaller 6.21 (`--onefile --windowed`, `Vista.spec`), with `pyinstaller-hooks-contrib` and `pywin32-ctypes`.
- Inno Setup (`installer.iss`: lzma2, x64, admin install, modern wizard).
- Storage in JSON (`lyrics.json`, `settings.json`) under `%LOCALAPPDATA%\Vista`.
- Apache-2.0 licence (`LICENSE.txt`).
- Docs are a static Jekyll or GitHub-Pages-style site (`docs/_config.yml`).
- Source layout: `main.py` (20 lines), `controller_window.py` (587), `output.py` (69), `helpers.py` (268), `app_settings.py` (76).

**Inferred**
- The output window is a frameless, always-on-top, optionally translucent top-level window (`QWidget` plus `Qt` flags). I did not read the window flags in detail.
- Windows-only is a consequence of the `LOCALAPPDATA` path and the installer. Qt itself would port to Linux or macOS.
- There is no test suite or CI (none in the tree).

## Sources

- https://gitlab.com/pipeline-youth/media/vista (repo, description "Alternative Software to EasyWorship")
- https://gitlab.com/api/v4/projects/pipeline-youth%2Fmedia%2Fvista (project metadata)
- https://gitlab.com/api/v4/projects/pipeline-youth%2Fmedia%2Fvista/releases (v1.0, 2026-06-29)
- https://gitlab.com/api/v4/projects/pipeline-youth%2Fmedia%2Fvista/repository/commits (commit history)
- Raw files on `master`: `README.md`, `docs/features.md`, `docs/user-guide.md`, `docs/faq.md`, `installer.iss`, `requirements.txt`, `app_settings.py`, `helpers.py`, `controller_window.py`, `main.py`, `output.py`, `lyrics.json`, `LICENSE.txt`
- Local starting context: `research/indie-presenters.md` and `research/indie/_candidates.md`
