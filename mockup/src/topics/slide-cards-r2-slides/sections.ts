export type SlideSection = { id: string; name: string; start: number; end: number };

export const initialSections: SlideSection[] = [
  { id: 'intro', name: 'Intro', start: 0, end: 2 },
  { id: 'p1', name: 'Point 1: Grace', start: 2, end: 8 },
  { id: 'p2', name: 'Point 2: Rest', start: 8, end: 14 },
  { id: 'p3', name: 'Point 3: Goodness', start: 14, end: 20 },
  { id: 'close', name: 'Closing', start: 20, end: 24 },
];

export const rangeOf = (s: SlideSection) => Array.from({ length: s.end - s.start }, (_, k) => s.start + k);
