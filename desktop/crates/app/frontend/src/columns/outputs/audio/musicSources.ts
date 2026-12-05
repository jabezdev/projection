import type { MediaFile, SessionItem } from '../../../api/models';
import type { MusicSource, PlaybackState } from '../../../api/playback';

export type MusicChoice = { key: string; label: string; source: MusicSource; group: 'service' | 'library' };

const fileName = (path: string) => path.split(/[\\/]/).pop() || path;
export const musicKey = (music: PlaybackState) => music.item_id ? `item:${music.item_id}` : `file:${music.path}`;

export function musicChoices(items: SessionItem[] | undefined, media: MediaFile[], music: PlaybackState | null): MusicChoice[] {
  const service: MusicChoice[] = (items ?? []).flatMap(item => item.kind.kind === 'audio'
    ? [{ key: `item:${item.id}`, label: item.title || fileName(item.kind.data.path), source: { type: 'item', item_id: item.id }, group: 'service' }] : []);
  const inService = new Set((items ?? []).flatMap(item => item.kind.kind === 'audio' ? [item.kind.data.path] : []));
  const library: MusicChoice[] = media.flatMap(file => file.kind === 'audio' && file.path && !inService.has(file.path)
    ? [{ key: `file:${file.path}`, label: file.title || fileName(file.path), source: { type: 'file', path: file.path }, group: 'library' }] : []);
  const choices = [...service, ...library];
  if (music && !choices.some(choice => choice.key === musicKey(music))) {
    const source: MusicSource = music.item_id ? { type: 'item', item_id: music.item_id } : { type: 'file', path: music.path };
    choices.unshift({ key: musicKey(music), label: fileName(music.path), source, group: music.item_id ? 'service' : 'library' });
  }
  return choices;
}
