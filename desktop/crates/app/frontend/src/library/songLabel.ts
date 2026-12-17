import type { Song } from '../api/models';

export function bookLabel(song: Song): string {
  const { songbook, number } = song.credits;
  if (number) return songbook ? `${songbook} ${number}` : `No. ${number}`;
  return songbook ?? '';
}
