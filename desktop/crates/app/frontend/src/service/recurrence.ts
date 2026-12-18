import type { Repeat, Service, ServiceTemplate } from '../api/models.ts';

const DAY_MS = 86_400_000;
const LAST = 5;

export const repeatOptions: { value: string; label: string; repeat?: Repeat }[] = [
  { value: 'none', label: 'Does not repeat' },
  { value: 'week-1', label: 'Every week', repeat: { everyWeeks: 1 } },
  { value: 'week-2', label: 'Every 2 weeks', repeat: { everyWeeks: 2 } },
  { value: 'week-3', label: 'Every 3 weeks', repeat: { everyWeeks: 3 } },
  { value: 'week-4', label: 'Every 4 weeks', repeat: { everyWeeks: 4 } },
  { value: 'month-1', label: 'First of the month', repeat: { monthlyNth: 1 } },
  { value: 'month-2', label: 'Second of the month', repeat: { monthlyNth: 2 } },
  { value: 'month-3', label: 'Third of the month', repeat: { monthlyNth: 3 } },
  { value: 'month-4', label: 'Fourth of the month', repeat: { monthlyNth: 4 } },
  { value: 'month-last', label: 'Last of the month', repeat: { monthlyNth: LAST } },
];

export function repeatValue(repeat?: Repeat): string {
  if (repeat?.monthlyNth) return repeat.monthlyNth === LAST ? 'month-last' : `month-${repeat.monthlyNth}`;
  if (repeat?.everyWeeks) return `week-${Math.min(4, repeat.everyWeeks)}`;
  return 'none';
}

const dayNumber = (date: Date) => Math.round(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / DAY_MS);
const daysInMonth = (date: Date) => new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();

function onSchedule(date: Date, repeat: Repeat): boolean {
  if (repeat.monthlyNth) {
    const nth = Math.ceil(date.getDate() / 7);
    return repeat.monthlyNth === LAST ? date.getDate() + 7 > daysInMonth(date) : nth === repeat.monthlyNth;
  }
  const every = Math.max(1, repeat.everyWeeks ?? 1);
  if (every === 1 || repeat.fromMs === undefined) return true;
  const weeks = Math.round((dayNumber(date) - dayNumber(new Date(repeat.fromMs))) / 7);
  return ((weeks % every) + every) % every === 0;
}

export function occurrences(template: Pick<ServiceTemplate, 'weekday' | 'startMinutes' | 'repeat'>, from: Date, weeksAhead: number): number[] {
  const { weekday, repeat } = template;
  if (weekday === undefined || !repeat) return [];
  const minutes = template.startMinutes ?? 600;
  const found: number[] = [];
  const day = new Date(from.getFullYear(), from.getMonth(), from.getDate());
  for (let i = 0; i < weeksAhead * 7; i++, day.setDate(day.getDate() + 1)) {
    if (day.getDay() !== weekday || !onSchedule(day, repeat)) continue;
    const at = new Date(day.getFullYear(), day.getMonth(), day.getDate(), Math.floor(minutes / 60), minutes % 60).getTime();
    if (at >= from.getTime()) found.push(at);
  }
  return found;
}

const sameDay = (a: number, b: number) => { const x = new Date(a); const y = new Date(b); return x.getFullYear() === y.getFullYear() && x.getMonth() === y.getMonth() && x.getDate() === y.getDate(); };
export const serviceTitle = (template: Pick<ServiceTemplate, 'title' | 'name'>) => template.title || template.name;

export type Planned = { template: ServiceTemplate; at: number; exists: boolean };

export function planAhead(templates: ServiceTemplate[], services: Pick<Service, 'title' | 'scheduledAtMs'>[], from: Date, weeksAhead: number): Planned[] {
  return templates
    .flatMap(template => occurrences(template, from, weeksAhead).map(at => ({ template, at, exists: services.some(s => s.title === serviceTitle(template) && sameDay(s.scheduledAtMs, at)) })))
    .sort((a, b) => a.at - b.at || a.template.name.localeCompare(b.template.name));
}
