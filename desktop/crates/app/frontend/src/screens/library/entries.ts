import type { MediaFile, MediaKind, Service, Song } from '../../api/models';
import { t } from '../../i18n';

export type Entry = { kind: 'song'; song: Song } | { kind: 'media'; media: MediaFile };

export const key = (entry: Entry) => entry.kind === 'song' ? `s${entry.song.id}` : `m${entry.media.id}`;
export const titleOf = (entry: Entry) => entry.kind === 'song' ? entry.song.title : entry.media.title;
export const tagsOf = (entry: Entry) => (entry.kind === 'song' ? entry.song.tags : entry.media.tags) ?? [];

export const kindName: Record<MediaKind, string> = { image: t("Image"), video: t("Video"), audio: t("Audio"), presentation: t("Slides") };

export function usesOf(entry: Entry, services: Service[]): Service[] {
  return services.filter(service => service.items.some(item => {
    const content = item.content;
    if (entry.kind === 'song') return content.kind === 'song' && content.songId === entry.song.id;
    const id = entry.media.id;
    const path = entry.media.path;
    return (content.kind === 'media' && content.mediaId === id) || (content.kind === 'presentation' && (content.mediaId === id || !!path && content.slides.includes(path))) || item.background === id;
  }));
}
