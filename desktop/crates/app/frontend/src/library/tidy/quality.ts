import type { Song } from '../../api/models';
import { slides } from '../../song/song.ts';

export type Problem = { id: string; label: string; test: (song: Song) => boolean };

export const problems: Problem[] = [
  { id: 'no-lyrics', label: 'No lyrics', test: s => !s.current.arrangement.length || s.current.sections.every(section => !slides(section).length) },
  { id: 'no-credit', label: 'No copyright and no CCLI number', test: s => !s.credits.copyright?.trim() && !s.credits.ccli?.trim() },
  { id: 'no-author', label: 'No author', test: s => !s.credits.authors?.length },
  { id: 'long-slides', label: 'Slides with more than 6 lines', test: s => s.current.sections.some(section => slides(section).some(slide => slide.split('\n').length > 6)) },
];

export const withProblem = (songs: Song[], id: string) => songs.filter(problems.find(p => p.id === id)!.test);
