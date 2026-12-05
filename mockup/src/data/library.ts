export type PartKind = 'Verse' | 'Pre-chorus' | 'Chorus' | 'Bridge' | 'Intro' | 'Outro' | 'Tag' | 'Other';
export type SongPart = { code: string; name: string; kind: PartKind; lyrics: string };
export type Cue = { label: string; part: string; slide: number; look: string; out?: number };
export type LibSong = {
  id: string; title: string; key: string; authors: string; ccli: string; copyright: string; publisher: string; year: string;
  parts: SongPart[]; order: string[]; background: string; cues: Cue[]; usedIn: string[]; lastUsed: string; tags: string[];
};
export type MediaKind = 'Video' | 'Image' | 'Audio';
export type LibMedia = { id: string; title: string; kind: MediaKind; file: string; length?: string; usedIn: string[]; missing?: boolean; tags: string[] };
export type Entry = { type: 'song'; song: LibSong } | { type: 'media'; media: LibMedia };

export const partKinds: PartKind[] = ['Verse', 'Pre-chorus', 'Chorus', 'Bridge', 'Intro', 'Outro', 'Tag', 'Other'];

const p = (code: string, name: string, kind: PartKind, lyrics: string): SongPart => ({ code, name, kind, lyrics });

export const songs: LibSong[] = [
  {
    id: 'morning', title: 'Morning Light', key: 'G', authors: 'A. Rivera (words, music)', ccli: '7012345', copyright: '© 2021 Open Hands Music', publisher: 'Open Hands', year: '2021',
    parts: [
      p('V1', 'Verse 1', 'Verse', 'Morning light is breaking through\nEvery shadow made new\n\nHere we stand with open hands\nWaiting on the One who stands'),
      p('C', 'Chorus', 'Chorus', 'Rise, rise, the dawn has come\nSing, sing to the Holy One'),
      p('V2', 'Verse 2', 'Verse', 'Every burden laid to rest\nIn Your mercy we are blessed'),
      p('B', 'Bridge', 'Bridge', 'You are faithful, You are near\nYou are faithful, we are here'),
    ],
    order: ['V1', 'C', 'V2', 'C', 'B', 'C'], background: 'Sunrise loop',
    cues: [{ label: 'RISE', part: 'C', slide: 1, look: 'Bold sweep', out: 6 }, { label: 'FAITHFUL', part: 'B', slide: 1, look: 'Glow word' }],
    usedIn: ['7 Dec, Demo Sunday Service', '30 Nov, Sunday Service'], lastUsed: '30 Nov', tags: ['Praise', 'Morning'],
  },
  {
    id: 'river', title: 'River Deep', key: 'D', authors: 'J. Okafor (words), M. Lin (music)', ccli: '7023456', copyright: '© 2019 Riverside Songs', publisher: 'Riverside', year: '2019',
    parts: [
      p('V1', 'Verse 1', 'Verse', 'There is a river deep and wide\nFlowing from the Father’s side'),
      p('C', 'Chorus', 'Chorus', 'Carry me, carry me\nTo the place where I am free'),
      p('V2', 'Verse 2', 'Verse', 'Every thirst and every need\nMet in streams of liberty'),
    ],
    order: ['V1', 'C', 'V2', 'C'], background: 'Water',
    cues: [], usedIn: ['7 Dec, Demo Sunday Service'], lastUsed: '16 Nov', tags: ['Worship'],
  },
  {
    id: 'here', title: 'Here I Am', key: 'E', authors: 'S. Mensah', ccli: '7034567', copyright: '© 2018 Sent Music', publisher: 'Sent Music', year: '2018',
    parts: [p('V1', 'Verse 1', 'Verse', 'Here I am, all I have\nLaid before You'), p('C', 'Chorus', 'Chorus', 'Send me, Lord, send me\nI will go where You lead')],
    order: ['V1', 'C', 'C'], background: 'None', cues: [], usedIn: ['7 Dec, Demo Sunday Service'], lastUsed: '9 Nov', tags: ['Response'],
  },
  {
    id: 'great', title: 'Great Is Your Love', key: 'A', authors: 'K. Tan', ccli: '7045678', copyright: '© 2015 Hillside', publisher: 'Hillside', year: '2015',
    parts: [p('V1', 'Verse 1', 'Verse', 'Great is Your love\nHigher than the heavens'), p('C', 'Chorus', 'Chorus', 'Forever, forever\nYour love will stand')],
    order: ['V1', 'C'], background: 'Clouds', cues: [], usedIn: [], lastUsed: '2 Mar', tags: ['Praise'],
  },
  {
    id: 'skies', title: 'Open Skies', key: 'C', authors: 'R. Diaz', ccli: '', copyright: '', publisher: '', year: '2023',
    parts: [p('V1', 'Verse 1', 'Verse', 'Open skies above me\nGrace on every side')],
    order: ['V1'], background: 'None', cues: [], usedIn: [], lastUsed: 'Never', tags: [],
  },
];

export const media: LibMedia[] = [
  { id: 'countdown', title: 'Countdown 10s', kind: 'Video', file: 'countdown-10.mp4', length: '0:10', usedIn: ['7 Dec, Demo Sunday Service'], tags: ['Countdown'] },
  { id: 'sunrise', title: 'Sunrise loop', kind: 'Video', file: 'sunrise-loop.mp4', length: '0:30', usedIn: ['Morning Light'], tags: ['Background'] },
  { id: 'water', title: 'Water', kind: 'Video', file: 'water.mov', length: '0:45', usedIn: [], missing: true, tags: ['Background'] },
  { id: 'welcome', title: 'Welcome', kind: 'Image', file: 'welcome.png', usedIn: ['7 Dec, Demo Sunday Service'], tags: ['Slides'] },
  { id: 'giving', title: 'Giving', kind: 'Image', file: 'giving.jpg', usedIn: ['7 Dec, Demo Sunday Service'], tags: ['Slides'] },
  { id: 'clouds', title: 'Clouds', kind: 'Image', file: 'clouds.jpg', usedIn: ['Great Is Your Love'], tags: ['Background'] },
  { id: 'offer', title: 'Offering music', kind: 'Audio', file: 'offering.mp3', length: '4:12', usedIn: ['7 Dec, Demo Sunday Service'], tags: [] },
  { id: 'pad', title: 'Ambient pad in G', kind: 'Audio', file: 'pad-g.wav', length: '8:00', usedIn: [], tags: ['Pads'] },
];

export const entries: Entry[] = [...songs.map(song => ({ type: 'song' as const, song })), ...media.map(m => ({ type: 'media' as const, media: m }))];
export const entryId = (e: Entry) => e.type === 'song' ? e.song.id : e.media.id;
export const entryTitle = (e: Entry) => e.type === 'song' ? e.song.title : e.media.title;
export const entryKind = (e: Entry) => e.type === 'song' ? 'Song' : e.media.kind;
export const entryUsedIn = (e: Entry) => e.type === 'song' ? e.song.usedIn : e.media.usedIn;
export const slidesOf = (part: SongPart) => part.lyrics.split('\n\n');
export const firstLine = (s: LibSong) => s.parts[0]?.lyrics.split('\n')[0] ?? '';
export const backgrounds = ['None', ...media.filter(m => m.kind !== 'Audio').map(m => m.title)];
export const filters = ['All', 'Songs', 'Videos', 'Images', 'Audio'] as const;
export type Filter = typeof filters[number];
const filterKind: Record<Filter, string | null> = { All: null, Songs: 'Song', Videos: 'Video', Images: 'Image', Audio: 'Audio' };
export const matches = (e: Entry, filter: Filter, query = '') => {
  const kind = filterKind[filter];
  const kindOk = !kind || entryKind(e) === kind;
  const q = query.trim().toLowerCase();
  const text = e.type === 'song' ? `${e.song.title} ${e.song.parts.map(x => x.lyrics).join(' ')}` : e.media.title;
  return kindOk && (!q || text.toLowerCase().includes(q));
};
export const count = (filter: Filter) => entries.filter(e => matches(e, filter)).length;
