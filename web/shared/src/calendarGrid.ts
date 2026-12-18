export type Day = { date: Date; inMonth: boolean };

export function monthGrid(year: number, month: number, weekStart = 0): Day[][] {
  const first = new Date(year, month, 1);
  const lead = (first.getDay() - weekStart + 7) % 7;
  const weeks = Math.ceil((lead + new Date(year, month + 1, 0).getDate()) / 7);
  return Array.from({ length: weeks }, (_, w) => Array.from({ length: 7 }, (_, d) => {
    const date = new Date(year, month, 1 - lead + w * 7 + d);
    return { date, inMonth: date.getMonth() === month };
  }));
}

export const dayKey = (date: Date) => `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`;
