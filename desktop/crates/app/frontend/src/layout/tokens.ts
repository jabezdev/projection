export type TokenInfo = { name: string; label: string; stage?: boolean };

export const TOKENS: TokenInfo[] = [
  { name: 'date', label: 'Today’s date' },
  { name: 'time', label: 'Time of day' },
  { name: 'weekday', label: 'Weekday' },
  { name: 'year', label: 'Year' },
  { name: 'service.title', label: 'Service title' },
  { name: 'service.leader', label: 'Service leader' },
  { name: 'service.date', label: 'Service date' },
  { name: 'item.title', label: 'Item title' },
  { name: 'item.number', label: 'Item number' },
  { name: 'item.count', label: 'Number of items' },
  { name: 'song.title', label: 'Song title' },
  { name: 'song.authors', label: 'Song authors' },
  { name: 'song.copyright', label: 'Song copyright' },
  { name: 'song.ccli', label: 'CCLI number' },
  { name: 'slide', label: 'Slide on screen', stage: true },
  { name: 'slide.number', label: 'Slide number', stage: true },
  { name: 'slide.count', label: 'Number of slides', stage: true },
  { name: 'next.slide', label: 'Next slide', stage: true },
  { name: 'next.item', label: 'Next item', stage: true },
  { name: 'message', label: 'Stage message', stage: true },
];
