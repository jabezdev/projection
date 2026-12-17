export type Preset = 'month' | 'last-month' | 'six-months' | 'year' | 'all';
export const PRESETS: [Preset, string][] = [['last-month', 'Last month'], ['month', 'This month'], ['six-months', 'Last 6 months'], ['year', 'This year'], ['all', 'All time']];

export type Range = { from: string; to: string };

export function dateInput(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function presetRange(preset: Preset, now: Date): Range {
  const day = (y: number, m: number, d: number) => dateInput(new Date(y, m, d));
  const [y, m, d] = [now.getFullYear(), now.getMonth(), now.getDate()];
  switch (preset) {
    case 'month': return { from: day(y, m, 1), to: day(y, m, d) };
    case 'last-month': return { from: day(y, m - 1, 1), to: day(y, m, 0) };
    case 'six-months': return { from: day(y, m - 6, d), to: day(y, m, d) };
    case 'year': return { from: day(y, 0, 1), to: day(y, m, d) };
    case 'all': return { from: '2000-01-01', to: day(y, m, d) };
  }
}

function localDay(value: string, plusDays: number): number | null {
  const [y, m, d] = value.split('-').map(Number);
  if (!y || !m || !d) return null;
  return new Date(y, m - 1, d + plusDays).getTime();
}

export function rangeMs(range: Range): [number, number] | null {
  const from = localDay(range.from, 0);
  const to = localDay(range.to, 1);
  return from === null || to === null || to <= from ? null : [from, to];
}

export function listText(songs: { ccli: string | null; title: string; count: number }[]): string {
  return songs.map(song => `${song.ccli ?? ''}\t${song.title}\t${song.count}`).join('\n');
}
