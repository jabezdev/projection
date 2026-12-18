import type { Plan, PlanItem } from './types.ts';

type Loose = Record<string, unknown>;
const str = (value: unknown) => typeof value === 'string' && value.trim() ? value.trim() : undefined;
const object = (value: unknown): value is Loose => typeof value === 'object' && value !== null && !Array.isArray(value);

function item(raw: unknown): PlanItem | null {
  if (typeof raw === 'string') return raw.trim() ? { kind: 'line', title: raw.trim() } : null;
  if (!object(raw)) return null;
  const kind = str(raw.kind ?? raw.type)?.toLowerCase();
  const title = str(raw.title ?? raw.name);
  const reference = str(raw.reference ?? raw.scripture);
  if (kind === 'header' || kind === 'section') return title ? { kind: 'header', title } : null;
  if (kind === 'scripture' || kind === 'bible' || (!kind && reference)) return reference ?? title ? { kind: 'scripture', reference: (reference ?? title) as string } : null;
  if (kind === 'song') return title ? { kind: 'song', title, ccli: str(raw.ccli), author: str(raw.author), copyright: str(raw.copyright), key: str(raw.key), lyrics: str(raw.lyrics) } : null;
  if (!title) return null;
  return kind === 'text' || kind === 'item' || kind === 'media' ? { kind: 'text', title, notes: str(raw.notes ?? raw.description) } : { kind: 'line', title, key: str(raw.key) };
}

function when(raw: unknown): number | undefined {
  if (typeof raw === 'number' && Number.isFinite(raw)) return raw;
  const text = str(raw);
  const ms = text ? new Date(text).getTime() : NaN;
  return Number.isNaN(ms) ? undefined : ms;
}

export function parsePlanJson(text: string): Plan | null {
  let data: unknown;
  try { data = JSON.parse(text); } catch { return null; }
  const list = Array.isArray(data) ? data : object(data) ? (data.items ?? data.order ?? data.schedule) : null;
  if (!Array.isArray(list)) return null;
  const head = object(data) ? data : {};
  const items = list.map(item).filter((i): i is PlanItem => i !== null).map(i => Object.fromEntries(Object.entries(i).filter(([, v]) => v !== undefined)) as PlanItem);
  return { title: str(head.title ?? head.name) ?? '', scheduledAtMs: when(head.scheduledAt ?? head.date ?? head.scheduledAtMs), items };
}

export const looksLikeJson = (text: string) => /^\s*[[{]/.test(text);
