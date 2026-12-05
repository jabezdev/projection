export type Kind = 'song' | 'text' | 'bible' | 'image' | 'video' | 'audio' | 'slides' | 'capture';
export type Slide = { code: string; part: string; text: string };
export type Graphic = { id: string; label: string; under: number };
export type Item = { id: string; title: string; kind: Kind; slides: Slide[]; notes?: string[]; graphics?: Graphic[] };
export type Section = { id: string; title: string; items: Item[] };

const song = (id: string, title: string, parts: [string, string, string][], graphics?: Graphic[]): Item =>
  ({ id, title, kind: 'song', slides: parts.map(([code, part, text]) => ({ code, part, text })), graphics });
const single = (id: string, title: string, kind: Kind, notes?: string[]): Item => ({ id, title, kind, slides: [{ code: '', part: title, text: title }], notes });
const pages = (id: string, title: string, kind: Kind, texts: string[], prefix = ''): Item =>
  ({ id, title, kind, slides: texts.map((text, i) => ({ code: `${prefix}${i + 1}`, part: `${title} ${i + 1}`, text })) });

export const service = {
  title: 'Demo Sunday Service',
  when: 'Sun 7 Dec, 10:00 AM',
  leader: 'Pastor Ana',
  sections: [
    { id: 's-welcome', title: 'Welcoming', items: [
      single('welcome', 'Welcome', 'image'),
      pages('announce', 'Announcements', 'text', ['Youth night\nFriday 7 PM', 'Outreach on Saturday\nMeet at 8 AM', 'Prayer meeting\nWednesday 6 PM']),
    ] },
    { id: 's-countdown', title: 'Countdown', items: [single('countdown', 'Countdown 10s', 'video', ['On confidence'])] },
    { id: 's-praise', title: 'Praise & Worship', items: [
      song('morning', 'Morning Light', [
        ['V1', 'Verse 1', 'Morning light is breaking through\nEvery shadow made new'],
        ['V1', 'Verse 1', 'Here we stand with open hands\nWaiting on the One who stands'],
        ['C', 'Chorus', 'Rise, rise, the dawn has come\nSing, sing to the Holy One'],
        ['V2', 'Verse 2', 'Every burden laid to rest\nIn Your mercy we are blessed'],
        ['C', 'Chorus', 'Rise, rise, the dawn has come\nSing, sing to the Holy One'],
        ['B', 'Bridge', 'You are faithful, You are near\nYou are faithful, we are here'],
        ['C', 'Chorus', 'Rise, rise, the dawn has come\nSing, sing to the Holy One'],
      ], [{ id: 'g-rise', label: 'RISE', under: 2 }, { id: 'g-faithful', label: 'FAITHFUL', under: 5 }]),
      song('river', 'River Deep', [
        ['V1', 'Verse 1', 'There is a river deep and wide\nFlowing from the Father’s side'],
        ['C', 'Chorus', 'Carry me, carry me\nTo the place where I am free'],
        ['V2', 'Verse 2', 'Every thirst and every need\nMet in streams of liberty'],
        ['C', 'Chorus', 'Carry me, carry me\nTo the place where I am free'],
      ]),
    ] },
    { id: 's-offering', title: 'Tithes and Offering', items: [
      pages('2cor', '2 Corinthians 9:6–8', 'bible', ['6 He which soweth sparingly shall reap also sparingly…', '7 Every man according as he purposeth in his heart…', '8 And God is able to make all grace abound toward you…'], 'v'),
      single('giving', 'Giving', 'image'),
      single('offer-music', 'Offering music', 'audio', ['Loops', 'Volume 80%']),
    ] },
    { id: 's-message', title: 'Message', items: [
      pages('ps23', 'Psalm 23:1–6', 'bible', ['1 The Lord is my shepherd; I shall not want.', '2 He maketh me to lie down in green pastures…', '3 He restoreth my soul…', '4 Yea, though I walk through the valley…'], 'v'),
      pages('sermon', 'Sermon slides', 'slides', ['Title', 'Point 1', 'Point 2', 'Point 3']),
    ] },
    { id: 's-closing', title: 'Closing', items: [
      song('response', 'Here I Am', [
        ['V1', 'Verse 1', 'Here I am, all I have\nLaid before You'],
        ['C', 'Chorus', 'Send me, Lord, send me\nI will go where You lead'],
      ]),
      pages('blessing', 'Numbers 6:24–26', 'bible', ['24 The Lord bless thee, and keep thee:', '25 The Lord make his face shine upon thee…'], 'v'),
      single('closing', 'Closing', 'image'),
    ] },
  ] satisfies Section[],
};

export const items: Item[] = service.sections.flatMap(section => section.items);
export const sectionOf = (itemId: string) => service.sections.find(s => s.items.some(i => i.id === itemId));
export const itemById = (itemId: string) => items.find(i => i.id === itemId)!;
export const steps = items.flatMap(item => item.slides.map((slide, index) => ({ item, index, slide })));
export const kindLabel: Record<Kind, string> = { song: 'Song', text: 'Text', bible: 'Bible', image: 'Image', video: 'Video', audio: 'Audio', slides: 'Slides', capture: 'Capture' };
export const library = ['Morning Light', 'River Deep', 'Here I Am', 'Great Is Your Love', 'Open Skies', 'Countdown 10s', 'Worship loop', 'Welcome', 'Giving'];
