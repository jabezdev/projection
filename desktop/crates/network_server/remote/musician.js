'use strict';

const MUSIC = 'palto.music';
const music = { nashville: false, capo: 'off', size: 18, sound: true, offsets: {}, tempos: {} };
try { Object.assign(music, JSON.parse(storage.get(MUSIC) || '{}')); } catch {}
const saveMusic = () => storage.set(MUSIC, JSON.stringify(music));
let lastSection = null;

function activeSong() {
  const item = items().find(i => i.id === state.program?.active_item_id) ?? items().find(i => i.song?.sections?.length);
  return item?.song?.sections?.length ? { item, song: item.song } : null;
}

function songPlan(song) {
  const offset = music.offsets[song.song_id] ?? 0;
  const playKey = ChordMath.parseKey(song.key);
  const shifted = playKey ? ChordMath.keyName(ChordMath.shiftKey(playKey, offset), ChordMath.prefersFlats(ChordMath.shiftKey(playKey, offset))) : null;
  const capo = music.capo === 'song' ? song.music?.capo ?? 0 : music.capo === 'off' ? 0 : Number(music.capo);
  const style = music.nashville ? 'nashville' : capo > 0 ? 'shapes' : 'letters';
  const first = ChordMath.firstChordOf(song.sections.flatMap(s => ChordMath.markedSlides(s).flat(2).flatMap(l => l.marks.map(m => m.chord))));
  return { plan: ChordMath.plan(style, song.source_key, shifted, capo, first), offset, shifted, capo, style, playKey };
}

function renderChords() {
  const active = activeSong();
  const body = $('chords-body');
  if (!active) { $('chords-title').textContent = 'No song on screen'; body.replaceChildren(); $('chords-tools').hidden = true; return; }
  const { item, song } = active;
  const view = songPlan(song);
  $('chords-tools').hidden = false;
  $('chords-title').textContent = titleOf(item);
  $('key-name').textContent = view.style === 'nashville' ? 'Numbers' : view.style === 'shapes' && view.playKey ? `${view.shifted} capo ${view.capo}` : view.shifted || 'No key';
  $('key-reset').hidden = !view.offset;
  $('capo-select').value = String(music.capo);
  $('nashville').setAttribute('aria-pressed', String(music.nashville));
  const step = (state.program?.active_step_index ?? 0) - (song.has_title_slide ? 1 : 0);
  let cursor = 0;
  let current = null;
  body.style.fontSize = `${music.size}px`;
  body.replaceChildren(...song.sections.map((section, index) => {
    const slides = ChordMath.markedSlides(section);
    const here = step >= cursor && step < cursor + slides.length;
    cursor += slides.length;
    if (here) current = index;
    const info = sectionInfo(section);
    return el('section', { class: `chords-part${here ? ' now' : ''}`, 'data-index': index, style: `--c:${info.color}` },
      el('h3', {}, el('span', { class: 'code' }, info.code), info.name),
      slides.map(lines => el('div', { class: 'chords-slide' }, lines.map(line => {
        const row = ChordMath.chordLine(line.text, line.marks.map(m => ({ column: m.column, chord: view.plan.apply(m.chord) })));
        return el('div', { class: 'chords-line' }, row.chords ? el('pre', { class: 'cc' }, row.chords) : null, el('pre', { class: 'cy' }, row.lyric || ' '));
      }))));
  }));
  if (current !== null && current !== lastSection && !$('view-chords').hidden) {
    requestAnimationFrame(() => body.querySelector('.chords-part.now')?.scrollIntoView({ block: 'center', behavior: 'smooth' }));
  }
  lastSection = current;
  renderMetronome(song);
}

function tempoOf(song) {
  return music.tempos[song.song_id] ?? song.music?.bpm ?? 0;
}

function metronomeConfig(song) {
  return { bpm: tempoOf(song) || 72, beats: meterBeats(song.music?.meter), sound: music.sound, onBeat: flashBeat };
}

function renderMetronome(song) {
  const bpm = tempoOf(song);
  $('metro-bpm').textContent = bpm ? `${bpm} BPM` : 'Set tempo';
  $('metro-sound').checked = music.sound;
  $('metro-toggle').setAttribute('aria-pressed', String(Metronome.running));
  if (Metronome.running) Metronome.update(metronomeConfig(song));
}

function flashBeat(accent) {
  const dot = $('metro-dot');
  dot.classList.toggle('accent', accent);
  dot.classList.add('on');
  setTimeout(() => dot.classList.remove('on'), 90);
}

function changeKey(delta) {
  const song = activeSong()?.song;
  if (!song) return;
  music.offsets[song.song_id] = ((music.offsets[song.song_id] ?? 0) + delta + 12) % 12;
  if (!music.offsets[song.song_id]) delete music.offsets[song.song_id];
  saveMusic(); renderChords();
}

function changeTempo(delta) {
  const song = activeSong()?.song;
  if (!song) return;
  music.tempos[song.song_id] = Math.max(30, Math.min(300, (tempoOf(song) || 72) + delta));
  saveMusic(); renderChords();
}

$('key-down').addEventListener('click', () => changeKey(-1));
$('key-up').addEventListener('click', () => changeKey(1));
$('key-reset').addEventListener('click', () => { const song = activeSong()?.song; if (song) { delete music.offsets[song.song_id]; saveMusic(); renderChords(); } });
$('capo-select').addEventListener('change', event => { music.capo = event.target.value; saveMusic(); renderChords(); });
$('nashville').addEventListener('click', () => { music.nashville = !music.nashville; saveMusic(); renderChords(); });
$('size-down').addEventListener('click', () => { music.size = Math.max(12, music.size - 2); saveMusic(); renderChords(); });
$('size-up').addEventListener('click', () => { music.size = Math.min(40, music.size + 2); saveMusic(); renderChords(); });
$('metro-down').addEventListener('click', () => changeTempo(-1));
$('metro-up').addEventListener('click', () => changeTempo(1));
$('metro-sound').addEventListener('change', event => { music.sound = event.target.checked; saveMusic(); renderChords(); });
$('metro-toggle').addEventListener('click', () => {
  const song = activeSong()?.song;
  if (!song) return;
  if (Metronome.running) Metronome.stop(); else Metronome.start(metronomeConfig(song));
  renderChords();
});
