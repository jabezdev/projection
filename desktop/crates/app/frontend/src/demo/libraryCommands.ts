import type { UiOnlyEngine } from './engine';
import { newId, type MediaFile, type Song } from '../api/models';
import { saveUiOnlyStore } from './store';
import { refresh, writeSong, type Handled } from './records';

export function runLibraryCommand(engine: UiOnlyEngine, command: string, args: Record<string, unknown> | undefined): Handled {
  const id = String(args?.id ?? '');
  switch (command) {
    case 'list_media': return { done: true, value: engine.store.media };
    case 'create_media': {
      const media: MediaFile = { id: newId(), title: String(args?.title || ''), kind: args?.kind as MediaFile['kind'], path: String(args?.path || '') };
      engine.store.media = [...engine.store.media, media]; saveUiOnlyStore(engine.store); return { done: true, value: media };
    }
    case 'delete_media': {
      const path = engine.store.media.find(m => m.id === id)?.path;
      const usedBySong = Object.values(engine.store.songs).some(song => song.current.background === id);
      const usedByService = Object.values(engine.store.services).some(service => service.items.some(item => {
        const c = item.content;
        return item.background === id || (c.kind === 'media' && c.mediaId === id) || (c.kind === 'presentation' && (c.mediaId === id || !!path && c.slides.includes(path))) || (c.kind === 'song' && !!c.versionId && engine.store.versions[c.versionId]?.background === id);
      }));
      if (usedBySong || usedByService) throw new Error('This file is used by a service or song. Remove those references before deleting it from the library.');
      engine.store.media = engine.store.media.filter(m => m.id !== id); saveUiOnlyStore(engine.store); return { done: true };
    }
    case 'rename_media': {
      const title = String(args?.title ?? '').trim();
      if (!title) throw new Error('Enter a title.');
      engine.store.media = engine.store.media.map(m => m.id === id ? { ...m, title } : m);
      saveUiOnlyStore(engine.store); return { done: true };
    }
    case 'update_media': {
      const title = String(args?.title ?? '').trim();
      if (!title) throw new Error('Enter a title.');
      const tags = [...new Set(((args?.tags as string[] | undefined) ?? []).map(t => t.trim()).filter(Boolean))];
      const defaults = (args?.defaults as MediaFile['defaults'] | null | undefined) ?? undefined;
      engine.store.media = engine.store.media.map(m => m.id === id ? { ...m, title, tags: tags.length ? tags : undefined, defaults } : m);
      saveUiOnlyStore(engine.store);
      return { done: true, value: engine.store.media.find(m => m.id === id) };
    }
    case 'import_media_files': return { done: true, value: [] };
    case 'get_watch_folders': case 'add_watch_folder': case 'remove_watch_folder': return { done: true, value: [] };
    case 'scan_watch_folders': return { done: true, value: { imported: 0, folders: 0, relinked: 0, unreachable: [] } };
    case 'get_stock_keys': case 'set_stock_keys': return { done: true, value: { pexels: '', pixabay: '' } };
    case 'search_stock_media': return { done: true, value: { items: [], hasMore: false } };

    case 'list_songs': return { done: true, value: Object.values(engine.store.songs).filter(s => args?.includeArchived || !s.archived).sort((a, b) => a.title.localeCompare(b.title)) };
    case 'get_song': {
      const song = engine.store.songs[id];
      if (!song) throw new Error('Song not found');
      return { done: true, value: structuredClone(song) };
    }
    case 'get_song_version': {
      const version = engine.store.versions[id] ?? Object.values(engine.store.songs).find(s => s.current.id === id)?.current;
      if (!version) throw new Error('Song version not found');
      return { done: true, value: structuredClone(version) };
    }
    case 'create_song': {
      const draft = args?.song as Song;
      const song: Song = { ...draft, id: newId(), current: { ...draft.current, id: newId(), number: 1 } };
      engine.store.songs[song.id] = song;
      saveUiOnlyStore(engine.store);
      return { done: true, value: song };
    }
    case 'update_song': {
      const song = writeSong(engine, args?.song as Song);
      refresh(engine);
      return { done: true, value: song };
    }
    case 'archive_song': {
      const song = engine.store.songs[id];
      if (song) writeSong(engine, { ...song, archived: Boolean(args?.archived) });
      refresh(engine); return { done: true };
    }
    default: return { done: false };
  }
}
