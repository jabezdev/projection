import type { MediaFile, MediaKind, Song } from '../../api/models';

export type Entry = { kind: 'song'; song: Song } | { kind: 'media'; media: MediaFile };

export const key = (entry: Entry) => entry.kind === 'song' ? `s${entry.song.id}` : `m${entry.media.id}`;

export const kindName: Record<MediaKind, string> = { image: 'Image', video: 'Video', audio: 'Audio', presentation: 'Slides' };
