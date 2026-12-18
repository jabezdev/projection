# Branch group-08-interface-languages

Status: done. Base: `main` at `874aa06` (0.5.0).

## Goal

Roadmap group 8: move every word of the control window into translatable strings, add a language picker with Tagalog as the second language, and make right-to-left text (Arabic, Hebrew, Persian) come out right on the projection and confidence screens. The change is mechanical on purpose: string lookups replace literals, nothing is restyled or moved, so the other group branches still merge.

## Features covered

- [Interface languages](research/features/interface-languages.md): built. English plus Tagalog, a picker in Settings → System → Language, 1351 strings.
- [Right-to-left text](research/features/rtl-text.md): built for the native outputs and for lyric text in the control window. Not built: a mirrored control layout (no right-to-left interface language ships).

## What was built

Strings (`desktop/crates/app/frontend/src/i18n/`):
- `translate.ts`: `t("English text", { vars })`, `tp(count, "{n} slide", "{n} slides", vars)` and `N_("text")` (marks a string that is also used as an id; the display site calls `t(value)`). No imports, so the node-run tests can load it.
- `language.ts`, `languages.ts`: the language list, the saved choice (`localStorage` key `palto.language`, default from the system language list), `startLanguage()` before the app loads, `setLanguage()` which reloads the window.
- `catalogs/tl.ts` and `catalogs/tl/{shell,rundown,panes,modals,editors,library,settings,motion}.ts`: Tagalog, loaded on demand (English loads nothing).
- `direction.css`: lyric lines, part names and text areas use `unicode-bidi: plaintext` and `text-align: start`, so Arabic and Hebrew lyrics read correctly while typing and in the lyric stream. `SlidePreview` does the same for its sample.
- `screens/settings/system/LanguageSettings.tsx`: the picker, one fieldset at the top of the existing System tab.
- Every `.tsx` and the label tables in `.ts` files under `src/` now call `t(...)`. `main.tsx` waits for the language, then imports the app.

Tools (`desktop/crates/app/frontend/scripts/`, run with `bun run i18n <command>` in the frontend folder):
- `wrap [--write] [files]`: finds JSX text, `title`, `aria-label`, `placeholder`, `alt`, `label` and similar props, and wraps them in `t(...)`, turning `Delete {name}?` into `t("Delete {name}?", { name })` and keeping spacing. Without `--write` it only lists. Template strings it cannot make safe are printed as `manual`.
- `imports`: adds or removes the `import { t, tp, N_, locale }` lines.
- `report [--missing] [--unused] [--strict] [--language=tl]`: how many strings each catalog has, which are missing, unused, or have the wrong `{placeholders}`.

Tests: `src/i18n/i18n.test.mjs` (lookup, plurals, language detection, Tagalog placeholders and no stale entries, the wrapper). It is in `bun run test`.

Right-to-left on the outputs (`desktop/crates/render_engine/src/text/layout.rs`): cosmic-text already shapes and orders bidirectional text per paragraph; what was missing is alignment. A paragraph whose first strong letter is right-to-left now treats `Left` as "start" and begins on the right. Centre and explicit right stay as set. Tests in `text/tests.rs`: Hebrew starts at the right edge, Latin still starts at the left, letters run right to left in logical order, centred and right-aligned text are unchanged.

I checked the English interface did not change by rendering the whole app in happy-dom (initial view, every Settings tab, the library) on `main` and on this branch and diffing every text node and `title`, `aria-label` and `placeholder`: identical except the new Language fieldset and "9 items" now being one text node.

## Decisions and assumptions

- English text is the key (gettext style). Why: wrapping is mechanical, no ids to invent, and files added by other branches only need `t("...")`; an untranslated string simply shows English. Not taken: dotted ids (`rundown.add_item`) as in i18next, which need a name for each of 1351 strings and a lookup file every time.
- Changing language reloads the control window. Why: labels live in module-level tables and memoised components, so a live re-render would leave stale text, and reloading lets `t()` be called anywhere, including module level. The engine keeps running because outputs and state live in Rust. The cost: the Settings dialog closes when you switch. Not taken: remounting the React tree on change.
- The language is per computer, kept in `localStorage`, not in the synced settings. The default follows the system language list (`fil` and `tl` both pick Tagalog).
- Plurals use `tp` with `Intl.PluralRules`. A catalog gives `[one, other]` for a plural; Tagalog uses "mga" for the plural. Languages with more than two forms are not supported yet.
- Persisted defaults stay English: the built-in look names (`Lower third`), Bible look names, the seeded demo service and sample lyrics. They are data the user can edit, not interface. New things the operator creates take the current language at that moment ("New section", "My look", "Untitled").
- Keyboard key names, font names, OSC addresses, example text in placeholders and `Ctrl+K` style hints stay as written.
- Tagalog was written by the model with common Filipino church wording (Taglish for tech words: slide, lyrics, output, look, theme, template, sync). Treat it as a first draft for a Tagalog speaker to review.
- Right-to-left direction is automatic per paragraph, not a flag per song or Bible version. Why: it needs no new field in the song model (group 5) or in Convex, and mixed lines work. Not taken: SoftProjector's per-version flag and Big Screen's per-song flag.
- With `Left` meaning start, a right-to-left paragraph can no longer be pinned to the physical left. Explicit `Right` stays right for every script.
- The interface is not mirrored for right-to-left languages. `lang` and `dir` are set on `<html>` from the language list, but no right-to-left interface language ships, so the columns were not reworked.
- Fonts: Geist has no Arabic or Hebrew, so those scripts use the system fallback fonts (Segoe UI, Arial and Tahoma carry both on Windows). No font was bundled, to keep the install light.
- The five modules that the node tests load directly (`song/song.ts`, `song/sheet.ts`, `service/schedule.ts`, `service/templates.ts`, `api/serviceSave.ts`) import `../i18n/translate.ts` with the extension; everything else imports `../i18n`.

## Not done and follow-ups

- Not translated: the web library (`web/`), the phone remote page, the OBS plugin, messages that come from the Rust side (startup warnings, errors shown as they arrive), the browser demo data in `src/demo/`, and English ordinals ("1st time only").
- OBS draws lyrics with its own text source: GDI+ on Windows handles right-to-left, FreeType on Linux does not.
- A mirrored control layout and a right-to-left interface language (Arabic, Hebrew).
- A Tagalog review by a native speaker; more languages (copy `catalogs/tl.ts`, add the language to `languages.ts` and `loaders` in `language.ts`).
- Output text directions are tested with the fonts of the build machine; Arabic shaping with the church PC fonts is not.
- Remember the Settings dialog closes after a language switch; reopening it is one click.

## How to test by hand on the church PC

1. Settings → System → Language: choose Tagalog. The window reloads in Tagalog; open the rundown, a song, the Bible dialog, the library and every Settings tab and look for English leftovers or clipped text (Tagalog runs longer).
2. Choose English again and confirm nothing changed from 0.5.0.
3. Make a song with Arabic lines (`السلام عليكم`) and a Hebrew line (`שלום עולם`), then show them. Check on the projection and the confidence screen: letters join and run right to left, a left-aligned look starts on the right, centred stays centred, a long line wraps at the right edge. Check a mixed line such as `Amen آمين`.
4. Pick a look with a shadow or outline and confirm Arabic still draws cleanly.
5. In the song editor, type Arabic in a lyrics box: the caret and the line align to the right while English text in other boxes stays left.

## Merge notes

Base `main` (0.5.0). Nearly every `.tsx` under `desktop/crates/app/frontend/src` changed, mostly single lines, so expect text conflicts wherever another group edits a label or a line with a label. Other files: `main.tsx`, `styles/index.css` (one import at the end), `package.json` (test list and an `i18n` script), `screens/settings/SettingsScreen.tsx` (picker), `render_engine/src/text/layout.rs` and `tests.rs`, `ROADMAP.md`, `ARCHITECTURE.md`.

To bring in files from other branches after they merge, in `desktop/crates/app/frontend`:
1. On a conflict, take the other branch's version of the line, then wrap it again.
2. `bun run i18n wrap` lists what is still bare (it is safe to run on everything: wrapped text is skipped). Add `--write` and the file names to apply. It handles JSX text and the usual props.
3. Fix what it prints as `manual` by hand: template strings become `t("Added {name}", { name })`, counts become `tp(n, "{n} item", "{n} items")`, and label tables in `.ts` files get `t("Label")` around the label only (never around ids, keys, class names or values that are compared). A string that is both an id and a label stays plain in the table as `N_("Fit")` and the screen shows `t(value)`.
4. `bun run i18n imports` fixes the `import { t } from '.../i18n'` lines.
5. `bun run i18n report --missing` lists strings without a Tagalog entry; add them to the matching file in `src/i18n/catalogs/tl/`. Missing entries only show English, so this can wait; `bun run test` fails only on wrong placeholders or entries nobody uses.
6. Never name a local variable `t` in a file that calls `t()`; `tsc` reports it as "not callable".
7. `bun run check`.
