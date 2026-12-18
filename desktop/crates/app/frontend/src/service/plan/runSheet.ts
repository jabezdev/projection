import type { Plan, PlanItem } from './types.ts';

const LEADING = /^\s*(?:[-*•–—]+\s+|\d+[.)]\s+|\d{1,2}[:.]\d{2}\s*(?:am|pm)?\s*[-–—:]?\s*)/i;
const KEY_AT_END = /\s*[-–—([]\s*(?:key\s*(?:of\s*)?:?\s*|in\s+)?([A-G][#b]?m?)\s*[)\]]?\s*$/;
const SONG_LABEL = /^(?:worship song|song|hymn|worship|praise)\s*[:-]\s*(.+)$/i;
const SCRIPTURE_LABEL = /^(?:scripture reading|scripture|bible reading|reading|read|lesson|text|verse)\s*[:-]\s*(.+)$/i;
const FIELD = /^(title|service|date|time)\s*:\s*(.+)$/i;
const REFERENCE_SHAPE = /^(?:[1-3]\s*)?[A-Za-z][A-Za-z.\s]{1,24}\s+\d+(?:\s*[:.]\s*\d+)?(?:\s*[-–,;]\s*[\dA-Za-z :.,;–-]*)?$/;

export const looksLikeReference = (text: string) => REFERENCE_SHAPE.test(text.trim());

const isHeader = (raw: string, line: string) => /^\s*#+\s/.test(raw) || (/:$/.test(line) && line.length <= 40) || (/[A-Z]{3}/.test(line) && line === line.toUpperCase() && line.length <= 40);

const clean = (line: string) => line.replace(/^\s*#+\s*/, '').replace(/:\s*$/, '').trim();

function localDay(text: string): Date {
  const iso = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text.trim());
  return iso ? new Date(Number(iso[1]), Number(iso[2]) - 1, Number(iso[3])) : new Date(text);
}

function startTime(date: string, time?: string): number | undefined {
  const day = localDay(date);
  if (Number.isNaN(day.getTime())) return undefined;
  const at = /(\d{1,2})[:.](\d{2})\s*(am|pm)?/i.exec(time ?? '');
  if (!at) { day.setHours(10, 0, 0, 0); return day.getTime(); }
  const meridiem = at[3]?.toLowerCase();
  let hours = Number(at[1]);
  if (meridiem === 'pm' && hours < 12) hours += 12;
  if (meridiem === 'am' && hours === 12) hours = 0;
  day.setHours(hours, Number(at[2]), 0, 0);
  return day.getTime();
}

export function parseRunSheet(text: string): Plan {
  const plan: Plan = { title: '', items: [] };
  let date: string | undefined;
  let time: string | undefined;
  for (const raw of text.replace(/\r\n?/g, '\n').split('\n')) {
    if (!raw.trim()) continue;
    const field = FIELD.exec(raw.trim());
    if (field) {
      const name = field[1].toLowerCase();
      if (name === 'date') date = field[2].trim(); else if (name === 'time') time = field[2].trim(); else plan.title = field[2].trim();
      continue;
    }
    const stripped = raw.replace(LEADING, '').trim();
    if (!stripped) continue;
    const song = SONG_LABEL.exec(stripped);
    if (song) { plan.items.push(songLine(song[1])); continue; }
    const scripture = SCRIPTURE_LABEL.exec(stripped);
    if (scripture) { plan.items.push({ kind: 'scripture', reference: scripture[1].trim() }); continue; }
    if (isHeader(raw, stripped)) { plan.items.push({ kind: 'header', title: clean(stripped) }); continue; }
    const key = KEY_AT_END.exec(stripped);
    const title = (key ? stripped.slice(0, key.index) : stripped).trim();
    plan.items.push({ kind: 'line', title: title || stripped, ...(key && title ? { key: key[1] } : {}) });
  }
  if (date) plan.scheduledAtMs = startTime(date, time);
  return plan;
}

function songLine(text: string): PlanItem {
  const key = KEY_AT_END.exec(text.trim());
  const title = (key ? text.trim().slice(0, key.index) : text).trim();
  return { kind: 'song', title: title || text.trim(), ...(key && title ? { key: key[1] } : {}) };
}
