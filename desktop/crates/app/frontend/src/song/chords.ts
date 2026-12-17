import type { ChordMark } from '../api/models.ts';

const ROOT_ONLY = /^[A-H][#b♯♭]?$/;
const CHORD_BODY = /^[A-H][#b♯♭]?(?:maj|min|dim|aug|sus|add|dom|no|m|M|°|ø|\+|-|13|11|9|7|6|5|4|2|b5|#5|b9|#9|#11|b13|♭5|♯5|♭9|♯9|♯11|♭13|\(no3\)|\(no5\)|\(add9\)|\(b5\)|\(#5\)|\(b9\)|\(#9\)|\/9|\/6)*$/;

export function isChord(token: string): boolean {
  const raw = token.trim();
  if (!raw || raw.length > 24 || /\s/.test(raw)) return false;
  if (raw === 'N.C.' || raw === 'NC' || raw === 'n.c.') return true;
  const slash = raw.indexOf('/');
  if (slash !== -1) {
    const right = raw.slice(slash + 1);
    if (ROOT_ONLY.test(right)) {
      const left = raw.slice(0, slash);
      return left.length > 0 && CHORD_BODY.test(left);
    }
  }
  return CHORD_BODY.test(raw);
}

export function stripChords(text: string): string {
  return text.replace(/\[([^\]]+)\]/g, (full, inside: string) => isChord(inside) ? '' : full);
}

export function parseLineChords(line: string, slide: number, lineIndex: number): { text: string; chords: ChordMark[] } {
  let clean = '';
  let col = 0;
  let i = 0;
  const chords: ChordMark[] = [];
  while (i < line.length) {
    if (line[i] === '[') {
      const close = line.indexOf(']', i + 1);
      if (close !== -1) {
        const inside = line.slice(i + 1, close).trim();
        if (isChord(inside)) {
          chords.push({ slide, line: lineIndex, column: col, chord: inside });
          i = close + 1;
          continue;
        }
      }
    }
    clean += line[i];
    col += 1;
    i += 1;
  }
  return { text: clean, chords };
}

export function formatLineChords(line: string, marks: ChordMark[]): string {
  if (!marks.length) return line;
  const sorted = [...marks].sort((a, b) => a.column - b.column);
  let out = '';
  let m = 0;
  for (let col = 0; col < line.length; col++) {
    while (m < sorted.length && sorted[m].column <= col) {
      out += `[${sorted[m].chord}]`;
      m++;
    }
    out += line[col];
  }
  while (m < sorted.length) {
    out += `[${sorted[m].chord}]`;
    m++;
  }
  return out;
}

export function parseLrcTime(text: string): number | null {
  const raw = text.trim().replace(/^\[/, '').replace(/\]$/, '');
  const m = /^(\d+):(\d{1,2})(?:\.(\d{1,3}))?$/.exec(raw);
  if (!m) return null;
  const mins = Number(m[1]);
  const secs = Number(m[2]);
  if (secs >= 60) return null;
  const frac = m[3] ?? '';
  const ms = !frac ? 0 : frac.length === 1 ? Number(frac) * 100 : frac.length === 2 ? Number(frac) * 10 : Number(frac);
  return mins * 60_000 + secs * 1_000 + ms;
}

export function formatLrcTime(ms: number): string {
  const safe = Math.max(0, Math.floor(ms));
  const mins = Math.floor(safe / 60_000);
  const secs = Math.floor((safe % 60_000) / 1_000);
  const centis = Math.floor((safe % 1_000) / 10);
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}.${String(centis).padStart(2, '0')}`;
}
