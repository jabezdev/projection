import { invoke } from '../../api/tauri';
import type { Service, ServiceItem, Song } from '../../api/models';
import type { NewSong } from './build';

export async function commitPlan(title: string, scheduledAtMs: number, items: ServiceItem[], newSongs: NewSong[]): Promise<Service> {
  const ids = new Map<string, string>();
  for (const { itemId, song } of newSongs) ids.set(itemId, (await invoke<Song>('create_song', { song })).id);
  const filled = items.map(item => ids.has(item.id) && item.content.kind === 'song' ? { ...item, content: { ...item.content, songId: ids.get(item.id)! } } : item);
  const created = await invoke<Service>('create_service', { title, scheduledAtMs });
  const service = { ...created, items: filled };
  if (filled.length) await invoke('save_service', { service });
  return service;
}
