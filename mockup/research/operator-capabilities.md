# PALTO operator: what it can do

Everything the desktop control panel can do today, from `desktop/crates/app/frontend/src` and the Tauri commands. Use it as the checklist for every mockup: a layout must have a place for each **Live** action, and a way to reach every other one.

**Live** = needed during a service, often under time pressure. **Prep** = before the service. **Setup** = rarely.

## 1. State the operator must always see

| State | Values |
| --- | --- |
| Loaded service | title, date and time, leader, past or upcoming |
| What is on air | item, slide or step, its section (Verse 1, Chorus…) and colour |
| What is next | next slide, next item |
| Display mode | Live, Logo, Black, Words cleared |
| Layers | Words, Background, Audio, Messages, Graphics: each on or off |
| Freeze | frozen or not; while frozen, what is cued and waiting |
| Restore | whether the last clear can be undone |
| Screens | Projection and Confidence: shown or hidden, which display, disconnected, loading |
| Media playing | title, position, remaining, paused, volume, muted, looping, errors |
| Graphics | which emphasis graphic is on air |
| Stage | timer (running, paused, amber under 2 min, red when over), stage message shown or not |
| Sync | up to date, syncing, offline, needs attention |
| Errors | engine errors, missing media, capture problems |

Tally colours: yellow = selected, orange = on air, outlined = next.

## 2. Schedule (left column)

| Action | Kind | Where today |
| --- | --- | --- |
| Switch service, search services (upcoming and past) | Prep | service name dropdown |
| New service (blank or from a template, pick this week's parts) | Prep | dropdown, service menu |
| Service details: name, date and time, leader, notes | Prep | service menu |
| Duplicate, rename, delete, end service, save as template, manage templates | Prep | service menu, row menu |
| Add the bundled demo service | Setup | dropdown foot |
| Cue an item (click = on air) | Live | item row |
| Cue a song part (V1, C, B…) | Live | part keys under the song |
| Cue a text slide or presentation slide | Live | slide keys under the item |
| Add item: song, media, text slides, Bible passage, screen capture, slides from PDF or images, new song | Prep | "Add item", "Insert here" gaps |
| Reorder items and sections (drag, move earlier or later) | Prep | grip, item menu |
| Duplicate, remove, edit for this service | Prep | item menu |
| Edit a song part's words for this service | Prep | right-click part key |
| Edit graphics for this service | Prep | item menu, graphics chip |
| Sections: new, collapse, expand, collapse all, remove (with or without items), remove empty, add a missing template part | Prep | section header, schedule options |
| Undo and redo service edits | Prep | schedule options, Ctrl+Z |
| Jump to the item on air | Live | jump button |

Item kinds: song, text slides, Bible passage, image, video, audio, presentation (PDF or images), screen or window capture, section header.

## 3. Slides (middle column)

| Action | Kind |
| --- | --- |
| See every line of the service as one stream, or as a grid (2–6 per row) | Live |
| Click a line or tile to put it on air | Live |
| Image, video, audio, capture tiles with their options (loops, on confidence, start and end, speed, volume) | Live |
| Fire an emphasis graphic under its lyric line; click again to take it out; auto-out after N seconds | Live |
| Now playing: play, pause, stop, seek, volume, mute, fade out (2 s), next item | Live |

## 4. Outputs (right column)

| Action | Key | Kind |
| --- | --- | --- |
| Projection preview, Confidence preview (collapsible), resizable split | | Live |
| Logo on or off | L | Live |
| Black on or off | B | Live |
| Clear all (keeps messages) | F1 | Live |
| Restore last clear | Shift+F1 | Live |
| Clear one layer: Words, Background, Audio, Messages, Graphics | F2–F6 | Live |
| Freeze and unfreeze | F8 | Live |
| Show or hide each screen | | Live |
| Screen settings: display, fullscreen or window size, aspect or letterbox | | Setup |
| Stage timer: presets 1–60 min, custom minutes, pause, resume, adjust, clear | | Live |
| Stage message: type, show, hide, clear | | Live |

Navigation keys: next, previous, next item, previous item, play or pause, stop. Every action can be bound to a key, MIDI or a Stream Deck button.

## 5. Tools and screens (opened from the footer or shortcuts)

| Screen | What it does | Kind |
| --- | --- | --- |
| Quick search (Ctrl+K) | find a song or media file, add it to the service | Live |
| Bible (Ctrl+B) | reference or word search, translation, side by side, "Show now" or add to the end | Live |
| Library | songs and media, search titles and lyrics, filter by type, import files, import OpenLyrics, relink missing files, rename, delete, see where used, add to service | Prep |
| Song editor | title, lyrics in parts, arrangement order, key, background, authors, copyright, CCLI, publisher, year, undo history | Prep |
| Item editor | per kind: text slides, scripture, media options, presentation slides, capture source and fit, section name, song key and per-service lyrics | Prep |
| Graphics (cues) | per song: look (theme), text fields, tied to a line, auto-out seconds | Prep |
| Themes | list, new, duplicate, rename, delete, preview on hover, open the motion editor | Prep |
| Motion editor | layers, timeline, keyframes, animators, effects, masks, in, hold and out regions | Prep |
| Settings: Projection | font, weight, size, caps, colours, outline, glow, shadow, box, placement, transition | Setup |
| Settings: Confidence | lyrics font, top bar, clock, song part tape, video | Setup |
| Settings: Backgrounds | default backgrounds, animated backgrounds, logo media | Setup |
| Settings: Controls | keys, MIDI and Stream Deck learn and reset | Setup |
| Settings: Remote | phone remote pairing, OSC, OBS lyrics feed | Setup |
| Settings: Cloud sync | pair, sync now, work offline, conflicts and compare | Setup |
| Settings: Bible | installed Bibles, import | Setup |
| Settings: System | video decoder, autoplay, capture method, updates, backups, logs | Setup |

## 6. Questions the mockups should answer

1. Do the three columns stay, or does the live surface get one big "now and next" view?
2. Where do the emergency keys live (Black, Logo, Clear, Freeze) so they are always one click away?
3. How does the operator see "what is cued" versus "what is on air" while frozen?
4. Where do media controls sit when a video plays under lyrics?
5. How are Prep actions kept out of the way during Live?
6. Do stage timer and message deserve permanent space?
