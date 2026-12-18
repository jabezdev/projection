import { defaultCaptureOptions, defaultVideoOptions, newId, type CaptureSource, type MediaFile, type ServiceItem, type Song, type SongItem, type SongVersion } from '../api/models';
import { entriesOf } from '../song/song';
import { newWidget } from './widgets';

export const songItem = (song: Song): ServiceItem => ({ id: newId(), content: { kind: 'song', songId: song.id } });
export const mediaItem = (media: MediaFile): ServiceItem => ({ id: newId(), title: media.title, content: { kind: 'media', mediaId: media.id, options: { ...defaultVideoOptions, ...media.defaults } } });
export const captureItem = (source: CaptureSource): ServiceItem => ({ id: newId(), title: source.name, content: { kind: 'capture', source, options: defaultCaptureOptions } });
export const headerItem = (title: string): ServiceItem => ({ id: newId(), title, content: { kind: 'header' } });
export const textItem = (): ServiceItem => ({ id: newId(), title: 'Text', content: { kind: 'text', steps: [] } });
export const widgetItem = (): ServiceItem => ({ id: newId(), content: { kind: 'widget', widget: newWidget('quiz') } });
export const scriptureItem = (reference: string, translation: string, parallel?: string, look?: string, background?: string): ServiceItem => ({ id: newId(), ...(background ? { background } : {}), content: { kind: 'scripture', reference, translation, ...(parallel ? { parallel } : {}), ...(look ? { look } : {}) } });

export function withPartLyrics(song: SongItem, version: SongVersion, occurrence: number, lyrics: string): SongItem {
  const entries = entriesOf(song, version);
  const target = entries[occurrence];
  if (!target) return song;
  const same = (e: typeof target) => target.sectionId ? e.sectionId === target.sectionId : e.id === target.id;
  return { ...song, arrangement: entries.map(e => same(e) ? { ...e, variation: { ...e.variation, lyrics } } : e) };
}

export function copyItem(item: ServiceItem): ServiceItem {
  return { ...structuredClone(item), id: newId() };
}
