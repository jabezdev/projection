# Branch group-26-platforms

Status: done for what this Linux machine can prove. `bun run check` and `bun run test:rust` are green. Nothing on this branch has run on macOS, native Wayland, Android, a TV or ARM hardware; see "Compile checks" for exactly what was and was not checked.

## Goal

Take PALTO past Windows without touching Windows: macOS, native Wayland outputs, a phone app, the phone as a presenter, Android TV and Fire TV, and ARM. Windows 10/11 on the church PC stays the only supported target; everything else is built from the same code and marked untested until someone runs it.

## Features covered

| Feature | Research | State |
| --- | --- | --- |
| macOS build | [macos](research/features/macos.md) | partial: code, bundle config, build script and manual CI job; screen capture missing |
| Native Wayland outputs | [linux](research/features/linux.md) | built, opt-in (Settings, System) |
| Native phone app | [remote-native-app](research/features/remote-native-app.md) | built for Android (Tauri mobile shell); iOS config only |
| Phone as the presenter | [mobile-presenter](research/features/mobile-presenter.md) | partial: Present mode in the phone remote; a phone running the whole service alone is skipped |
| TV apps | [tv-apps](research/features/tv-apps.md) | partial: the Android app installs on Android TV and Fire TV; no tvOS, webOS, Tizen or Roku, no TV as an output |
| ARM (Raspberry Pi) | [raspberry-pi-arm](research/features/raspberry-pi-arm.md) | partial: pure-Rust crates checked for aarch64; manual CI job for the packages; nothing run |
| Displays on two GPUs | (ROADMAP: only if a venue needs it) | skipped |

## What was built

Native Wayland (`desktop/crates/app`)
- `output/linux_display.rs`: picks X11/XWayland (default) or Wayland before GTK starts, from `PALTO_DISPLAY_SYSTEM` (`x11` or `wayland`) or the saved setting `linux_display` in `app-config.json`. Wayland is only honoured inside a Wayland session. Exposes `get_display_system` and `set_display_system`.
- `output/displays/placement.rs`: on Wayland a fullscreen output is sent to its display with `set_fullscreen_on_monitor` (tao calls `gtk_window_fullscreen_on_monitor`), because Wayland ignores window positions. macOS uses simple fullscreen so outputs do not open a Space.
- `output/mod.rs`: the re-fullscreen-on-map workaround is skipped on Wayland (it would send the window to whichever output the compositor likes).
- `frontend/src/screens/settings/system/DisplaySystemSettings.tsx`: a "Linux display system" section in Settings, System. Shown only in a Wayland session. Says a restart is needed.
- Live monitors (child windows over the control window) are X11 only, so on Wayland they already fall back to still previews through the existing `failed` path.

macOS
- `system/awake.rs`: keeps the displays awake with `caffeinate -d -i -w <pid>` (exits with PALTO even after a crash).
- `crates/app/tauri.macos.conf.json` (app and dmg, macOS 13, ad-hoc signed) and `crates/app/Info.plist` (local network and Bonjour usage for the phone remote and OBS).
- `desktop/tools/build-macos.sh`: builds on a Mac with Homebrew FFmpeg, bundles the FFmpeg dylibs with `dylibbundler`, ad-hoc signs, makes a dmg.

Phone app (`desktop/crates/mobile`, new workspace crate)
- A thin Tauri mobile shell. Its page (`page/`, plain HTML, no build) finds PALTO, then opens PALTO's own remote page in the app window, so the remote UI always matches the PALTO version on the church computer and cannot go stale.
- `src/discover.rs`: mDNS browse for `_palto._tcp`, then a probe of `/api/check` on every address of the phone's /24 networks if mDNS finds nothing (Android drops multicast on many phones). `src/address.rs` parses a typed address.
- `gen/android`: the generated Android Studio project, committed as Tauri recommends, with changes: screen stays on, volume keys send PageUp and PageDown to the page (the remote already turns those into back and next), cleartext HTTP allowed (PALTO serves its remote over HTTP on the LAN), a TV banner, no touchscreen required (Android TV and Fire TV launch it from the TV home screen and drive it with the D-pad).
- `Info.ios.plist`: local network, Bonjour and ATS entries for iOS. No iOS project was generated (needs a Mac).

Phone as presenter (`desktop/crates/network_server/remote`)
- A Present button in the remote's header opens `presenter.js` and `presenter.css`: a full-screen view of the current slide and the next one, tap the left third for back and the rest for next, swipe, Black, Exit, Enter or arrows from a clicker, the screen kept awake, browser fullscreen. It reads the text the Live tab already rendered, so it adds no wire traffic.
- `:focus-visible` outlines so a TV remote can see where it is.

Packages
- `.github/workflows/platforms.yml`: manual only (`workflow_dispatch`), three jobs: macOS dmg, Linux ARM64 deb and AppImage (Debian testing container on an arm64 runner), Android APK. The normal CI is unchanged.

## Compile checks

Run on this Linux x86_64 machine (`~/.cargo/bin` first on PATH, slot-a, 3 jobs).

| Target | What | Result |
| --- | --- | --- |
| x86_64-unknown-linux-gnu | `bun run check` (types, lint, clippy `-D warnings`, builds, UI, web and mockup tests) and `bun run test:rust` | passed, zero warnings |
| x86_64-pc-windows-msvc | `cargo xwin check --target x86_64-pc-windows-msvc -p app` (with `FFMPEG_DIR` set to the BtbN 9.1 build and an empty `crates/app/windows/ffmpeg`) | passed, zero warnings |
| aarch64-linux-android | `cargo check -p mobile` | passed, zero warnings |
| aarch64-apple-darwin | `cargo check -p protocol -p core_engine -p network_server -p bible -p motion -p render_engine`, plus `system/awake.rs` alone (check and clippy `-D warnings`) with `CC_aarch64_apple_darwin=clang` | passed |
| aarch64-apple-darwin | `cargo check -p app` | not possible here: `ring` and `objc2` build C and Objective-C against the macOS SDK. The macOS-only code in `app` (caffeinate, simple fullscreen, Info.plist) is therefore unbuilt as a whole |
| aarch64-unknown-linux-gnu | `cargo check` of protocol, core_engine, network_server, bible, motion, render_engine | passed |
| aarch64-unknown-linux-gnu | persistence, media_engine, app, mobile | not possible here: they need an arm64 sysroot with SQLite, FFmpeg, GTK and PipeWire |
| Android Gradle build and the Kotlin, iOS, tvOS, macOS app, Wayland, ARM hardware | not run | untested |

The Present view has a bun test (`frontend/src/remote/presenter.test.mjs`) that loads the real remote page in happy-dom, so the markup, script order and key handling are covered. The Wayland choice, the address parser and the subnet list have Rust unit tests.

Rust targets added with `rustup` (std only): aarch64-apple-darwin, aarch64-unknown-linux-gnu, aarch64-linux-android, and from `tauri android init` armv7-linux-androideabi, i686-linux-android, x86_64-linux-android. No other tools were installed.

## Decisions and assumptions

- Wayland stays opt-in. The XWayland path is the one that has run on a real projector; native Wayland changes how GTK, wgpu and the compositor place windows, and nobody has watched it on a church projector. The alternative, switching to Wayland whenever a session is Wayland, would have changed what works today.
- The phone app wraps PALTO's web remote instead of rebuilding the remote natively. One remote UI to maintain, updates arrive with PALTO, and the research (CEFLYRICS, theopenpresenter, G-Presenter) shows this works. The cost is that the remote is plain HTTP on the LAN, which is why the app allows cleartext. The alternative, a React Native or second Tauri frontend, was rejected as a second copy of the remote.
- Android discovery falls back to a subnet probe because Android filters multicast unless an app holds a multicast lock (a Kotlin change this branch avoided). The probe is 253 short TCP connections, 48 at a time, on the phone's own private networks only.
- "Phone as the presenter" means the phone drives the service from the room (Present mode), not that the phone renders outputs. Outputs are native wgpu windows (decision 1); a phone-rendered output or an HDMI/AirPlay/Cast presenter would break that rule and is skipped.
- TV apps are the same Android app. A TV output (a confidence or stage screen on a TV) needs outputs without a window (ROADMAP 2) and phones in the room (24); building a webview output now would break decision 1.
- macOS has no screen capture backend yet (ScreenCaptureKit). The capture list is empty and Settings already says no method is available. macOS also has no self-update: the updater artifacts are only produced for Windows.
- macOS ad-hoc signing (`signingIdentity: "-"`) keeps Apple Silicon from calling the app damaged; the first launch needs right-click, Open. Real signing and notarisation need an Apple developer account.
- ARM: no code differences were needed. The packages build natively on an arm64 machine; the Debian testing container in the manual job is a guess at where FFmpeg new enough for `ffmpeg-next 9.1` exists. A Raspberry Pi 5 on Raspberry Pi OS is Wayland by default, which is the reason the Wayland switch exists.
- `mobile` is in the desktop workspace so the normal CI lints and tests it on Linux (the address and discovery logic is unit tested).

## Not done and follow-ups

- Run everything marked untested. In order: Linux Wayland on the church projector setup, an Android phone against a real PALTO, the phone on an Android TV or Fire TV stick, a Mac, a Raspberry Pi 5.
- Android: `tauri android build` was not run here (Gradle and an NDK build were too heavy for the shared machine). The Kotlin in `MainActivity.kt` and the manifest edits are unbuilt. Add a signing config before publishing an APK, and put it on the site's download page.
- iOS and iPadOS: `tauri ios init` on a Mac, then test `Info.ios.plist`. tvOS, webOS, Tizen, Roku: not started.
- macOS: ScreenCaptureKit capture, notarisation, an updater feed, Metal check of the render path, FFmpeg version pin (Homebrew's FFmpeg must be the major version `ffmpeg-next 9.1` expects).
- Wayland: live monitors need a `wl_subsurface` child; hide-cursor and fullscreen-on-hotplug behaviour unchecked.
- Linux packaging: no rpm or Flatpak (research shows both are common).
- Volume keys as clicker work only in the Android app; a browser page cannot see them.
- Two GPUs for two displays: skipped until a venue needs it.

## How to test by hand on the church PC

Windows is the primary target and should behave exactly as in 0.5.0:
1. Install and open PALTO, run Settings, System: the new Linux display system section must not appear.
2. Open the phone remote in a phone browser (Settings, Remote). Tap Present: the slide fills the screen, tapping the right side advances the projector, the left side goes back, a left swipe advances, Black blanks the projector, Exit returns. Rotate the phone. Leave it idle: the screen should stay on.
3. Close PALTO: no process remains.

Other platforms, when a machine is available:
- Linux Wayland: set Settings, System, Linux display system to Wayland, restart, show projection and confidence on two displays, check each lands on the chosen display; switch back if not. `PALTO_DISPLAY_SYSTEM=x11` overrides the setting.
- Android: `cd desktop/crates/mobile && ../app/node_modules/.bin/tauri android build --apk --target aarch64` (needs `ANDROID_HOME`, `NDK_HOME`, Java 17), install the APK, open it on the church Wi-Fi with PALTO's network access on. It should list the computer; tap it, pair with the code, tap Present, press the volume buttons.
- Android TV or Fire TV: sideload the same APK; it appears on the TV home screen. Pairing needs the code typed with the TV remote.
- macOS: `desktop/tools/build-macos.sh`, open the dmg, right-click, Open; check both outputs on two displays and that the display does not sleep.
- ARM: run the "Platform builds" workflow, or `bunx tauri build --bundles deb,appimage` in `desktop/crates/app` on the Pi.

## Merge notes

- Base: `main` at 0.5.0.
- Files likely to conflict with other groups: `desktop/crates/app/src/settings.rs` (a new `AppConfig` field), `desktop/crates/app/src/commands/mod.rs` (two handlers), `desktop/crates/app/src/output/mod.rs` and `output/displays/placement.rs` (output groups 1 and 2), `desktop/crates/app/frontend/src/screens/settings/system/SystemSettings.tsx` (one line), `desktop/crates/network_server/remote/index.html`, `remote.js` and `src/http.rs` (anything else that edits the phone remote), `desktop/Cargo.toml` (workspace member), `ROADMAP.md` and `ARCHITECTURE.md`.
- `desktop/Cargo.lock` gains the `mobile` crate; its dependencies were already in the lock.
