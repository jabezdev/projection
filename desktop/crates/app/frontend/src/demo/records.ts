import type { UiOnlyEngine } from './engine';
import { newId, type Song } from '../api/models';
import { saveUiOnlyStore } from './store';
import { recordSong } from './history';

export type Handled = { done: boolean; value?: unknown };

export function refresh(engine: UiOnlyEngine) {
  engine.bumpVersion();
  saveUiOnlyStore(engine.store);
  engine.setActiveItem(engine.store.program_state.active_item_id, engine.store.program_state.active_step_index ?? 0);
  engine.persistAndBroadcast();
}

export function writeSong(engine: UiOnlyEngine, song: Song, track = true): Song {
  const old = engine.store.songs[song.id];
  if (!old) throw new Error('Song not found');
  let current = { ...song.current, id: old.current.id, number: old.current.number };
  const sameContent = JSON.stringify([current.sections, current.arrangement, current.background]) === JSON.stringify([old.current.sections, old.current.arrangement, old.current.background]);
  if (!sameContent && pinned(engine, old.current.id)) { engine.store.versions[old.current.id] = old.current; current = { ...current, id: newId(), number: old.current.number + 1 }; }
  engine.store.songs[song.id] = { ...song, current };
  if (track) recordSong(old, engine.store.songs[song.id]);
  return engine.store.songs[song.id];
}

function pinned(engine: UiOnlyEngine, versionId: string) {
  return Object.values(engine.store.services).some(s => s.items.some(i => i.content.kind === 'song' && i.content.versionId === versionId));
}
