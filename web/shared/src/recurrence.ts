import { nextOccurrence, type Repeat, type ServiceTemplate } from "./templates";

export const REPEATS: { key: string; label: string; repeat?: Repeat }[] = [
  { key: "none", label: "Does not repeat" },
  { key: "week-1", label: "Every week", repeat: { everyWeeks: 1 } },
  { key: "week-2", label: "Every 2 weeks", repeat: { everyWeeks: 2 } },
  { key: "week-3", label: "Every 3 weeks", repeat: { everyWeeks: 3 } },
  { key: "week-4", label: "Every 4 weeks", repeat: { everyWeeks: 4 } },
  { key: "month-1", label: "First of the month", repeat: { monthlyNth: 1 } },
  { key: "month-2", label: "Second of the month", repeat: { monthlyNth: 2 } },
  { key: "month-3", label: "Third of the month", repeat: { monthlyNth: 3 } },
  { key: "month-4", label: "Fourth of the month", repeat: { monthlyNth: 4 } },
  { key: "month-last", label: "Last of the month", repeat: { monthlyNth: 5 } },
];

export function repeatKey(repeat?: Repeat): string {
  if (repeat?.monthlyNth) return repeat.monthlyNth === 5 ? "month-last" : `month-${repeat.monthlyNth}`;
  if (repeat?.everyWeeks) return `week-${Math.min(4, repeat.everyWeeks)}`;
  return "none";
}

export function withRepeat(template: ServiceTemplate, repeat?: Repeat): ServiceTemplate {
  const { repeat: _old, ...rest } = template;
  if (!repeat) return rest;
  return { ...rest, repeat: repeat.everyWeeks && repeat.everyWeeks > 1 ? { ...repeat, fromMs: nextOccurrence(template) } : repeat };
}
