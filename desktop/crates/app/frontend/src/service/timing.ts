import type { LiveService, ServiceItem, SessionItem } from '../api/models.ts';

export type Slot = { id: string; startMs: number; endMs: number; seconds: number; estimated: boolean; fixed: boolean; overlapS: number };
export type Pace = { state: 'on' | 'ahead' | 'behind'; seconds: number; plannedEndMs: number; projectedEndMs: number };
export type ScheduledStart = { item_id: string; at_ms: number };
type Known = (path: string) => number | null;

const TOLERANCE_S = 60;
const AHEAD_OF_NOW_MS = 36 * 3_600_000;

export function dayStart(ms: number) {
  const date = new Date(ms);
  date.setHours(0, 0, 0, 0);
  return date.getTime();
}

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

export function estimateSeconds(item: SessionItem | undefined, source: ServiceItem, known: Known): number {
  if (source.content.kind === 'header' || !item) return 0;
  const kind = item.kind;
  switch (kind.kind) {
    case 'text': return item.song ? clamp(kind.data.steps.length * 25, 120, 420) : 60;
    case 'presentation': return Math.max(60, (kind.data.slides?.length ?? 1) * 20);
    case 'image': return (kind.data.options?.advance_ms ?? 30_000) / 1000;
    case 'video': {
      const length = known(kind.data.path);
      return length ? Math.round(length / 1000) : 180;
    }
    case 'capture': return 60;
    default: return 0;
  }
}

export function planService(live: LiveService, known: Known): Slot[] {
  const day = dayStart(live.service.scheduledAtMs);
  const shown = new Map(live.items.map(item => [item.id, item]));
  let cursor = live.service.scheduledAtMs;
  return live.service.items.map(source => {
    const planned = source.timing?.plannedS;
    const fixedAt = source.timing?.startMinutes;
    const fixed = fixedAt !== undefined;
    const startMs = fixed ? day + fixedAt * 60_000 : cursor;
    const overlapS = fixed ? Math.max(0, Math.round((cursor - startMs) / 1000)) : 0;
    const seconds = planned ?? estimateSeconds(shown.get(source.id), source, known);
    cursor = startMs + seconds * 1000;
    return { id: source.id, startMs, endMs: cursor, seconds, estimated: planned === undefined, fixed, overlapS };
  });
}

export const hasPlan = (live: LiveService | null) => !!live?.service.items.some(item => item.timing?.plannedS !== undefined || item.timing?.startMinutes !== undefined);

export function paceOf(plan: Slot[], activeId: string | null | undefined, activeSinceMs: number | null, nowMs: number): Pace | null {
  const slot = plan.find(entry => entry.id === activeId);
  if (!slot || activeSinceMs === null) return null;
  const late = Math.max(Math.round((activeSinceMs - slot.startMs) / 1000), Math.round((nowMs - slot.endMs) / 1000));
  const plannedEndMs = plan.at(-1)?.endMs ?? slot.endMs;
  const state = Math.abs(late) <= TOLERANCE_S ? 'on' : late > 0 ? 'behind' : 'ahead';
  return { state, seconds: Math.abs(late), plannedEndMs, projectedEndMs: plannedEndMs + late * 1000 };
}

export function startsOf(live: LiveService | null, nowMs: number, dismissed: ReadonlySet<string> = new Set()): ScheduledStart[] {
  if (!live) return [];
  const day = dayStart(live.service.scheduledAtMs);
  return live.service.items.flatMap(item => {
    const minutes = item.timing?.startMinutes;
    if (minutes === undefined) return [];
    const at = day + minutes * 60_000;
    const key = `${item.id}@${at}`;
    return at > nowMs - 5_000 && at < nowMs + AHEAD_OF_NOW_MS && !dismissed.has(key) ? [{ item_id: item.id, at_ms: at }] : [];
  });
}

export const startKey = (start: ScheduledStart) => `${start.item_id}@${start.at_ms}`;

export function minutesOfDay(text: string): number | undefined {
  const match = /^(\d{1,2}):(\d{2})$/.exec(text.trim());
  if (!match) return undefined;
  const [hours, minutes] = [Number(match[1]), Number(match[2])];
  return hours < 24 && minutes < 60 ? hours * 60 + minutes : undefined;
}

export const timeText = (minutes: number | undefined) => minutes === undefined ? '' : `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;

export function lengthSeconds(text: string): number | undefined {
  const value = text.trim();
  if (!value) return undefined;
  const parts = value.split(':');
  if (parts.length > 2 || parts.some(part => !/^\d+$/.test(part))) return undefined;
  const seconds = parts.length === 2 ? Number(parts[0]) * 60 + Number(parts[1]) : Number(parts[0]) * 60;
  return seconds > 0 && seconds <= 6 * 3600 ? seconds : undefined;
}

export const lengthText = (seconds: number | undefined) => seconds === undefined ? '' : `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;

export function clockText(ms: number) {
  return new Date(ms).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
}

export function paceText(pace: Pace) {
  if (pace.state === 'on') return 'On time';
  const minutes = Math.max(1, Math.round(pace.seconds / 60));
  return `${minutes} min ${pace.state === 'behind' ? 'behind' : 'ahead'}`;
}
