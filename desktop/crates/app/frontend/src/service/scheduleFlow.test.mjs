import { test, expect } from 'bun:test';
import { UiOnlyEngine } from '../demo/engine';
import { insertItems, moveItems, replaceItem } from './schedule';
import { songItem, withPartLyrics } from './serviceItems';

function engine() {
  const storage = new Map();
  Object.assign(globalThis, { window: Object.assign(new EventTarget(), { localStorage: { getItem: key => storage.get(key) ?? null, setItem: (key, value) => storage.set(key, value) } }) });
  return new UiOnlyEngine();
}

test('schedule insertion, reorder and undo preserve the active media session', async () => {
  const e = engine();
  const service = e.live().service;
  const video = e.items().find(item => item.kind.kind === 'video');
  await e.invoke('cue', { itemId: video.id, index: 0 });
  const sessionId = e.playback.session_id;
  const added = { id: 'new-text', title: 'Announcement', content: { kind: 'text', steps: ['After worship'] } };
  const inserted = insertItems(service.items, [added], service.items.at(-1).id);
  const items = moveItems(inserted, added.id, service.items[0].id, true);
  await e.invoke('save_service', { service: { ...service, items } });
  expect(e.store.program_state.active_item_id).toBe(video.id);
  expect(e.playback.session_id).toBe(sessionId);
  await e.invoke('undo_edit', { record: 'service', id: service.id });
  expect(e.live().service.items.some(item => item.id === added.id)).toBe(false);
  expect(e.playback.session_id).toBe(sessionId);
});

test('saving a service song draft changes its output and leaves the Library song untouched', async () => {
  const e = engine();
  const service = e.live().service;
  const original = service.items.find(item => item.content.kind === 'song');
  const song = e.store.songs[original.content.songId];
  const before = structuredClone(song);
  await e.invoke('cue', { itemId: original.id, index: 0 });
  const draft = { ...original, content: { ...withPartLyrics(original.content, song.current, 0, 'Words for this service'), kind: 'song' } };
  expect(e.store.songs[song.id]).toEqual(before);
  const items = replaceItem(service.items, draft, original);
  await e.invoke('save_service', { service: { ...service, items } });
  expect(e.store.program_state.active_text).toBe('Words for this service');
  expect(e.store.songs[song.id]).toEqual(before);
});

test('new Library songs are inserted by their saved ID and used media cannot be deleted', async () => {
  const e = engine();
  const service = e.live().service;
  const song = structuredClone(Object.values(e.store.songs)[0]);
  song.id = 'draft-id';
  const saved = await e.invoke('create_song', { song });
  expect(saved.id).not.toBe(song.id);
  await e.invoke('save_service', { service: { ...service, items: insertItems(service.items, [songItem(saved)], null) } });
  expect(e.live().service.items[0].content.songId).toBe(saved.id);
  expect(e.items()[0].song.song_id).toBe(saved.id);
  const used = service.items.find(item => item.content.kind === 'media');
  await expect(e.invoke('delete_media', { id: used.content.mediaId })).rejects.toThrow('used by a service or song');
});
