import type { SectionKind, SessionItem } from '../api/models';
import { occurrences } from './song.ts';

export type Target = { kind: SectionKind; number?: number };
export type KeyLike = { code: string; shift: boolean; ctrl: boolean; alt: boolean };

export const JUMP_WINDOW_MS = 1200;

const letters: Record<string, SectionKind> = { KeyV: 'verse', KeyC: 'chorus', KeyB: 'bridge', KeyP: 'pre_chorus', KeyI: 'intro', KeyO: 'outro', KeyT: 'tag' };
export const jumpKeys: [string, string][] = [['1 to 9', 'Verse 1 to 9'], ['Shift+V', 'Verse (then a number)'], ['Shift+C', 'Chorus (then a number)'], ['Shift+B', 'Bridge'], ['Shift+P', 'Pre-chorus'], ['Shift+I', 'Intro'], ['Shift+O', 'Outro'], ['Shift+T', 'Tag']];

export function targetOf(key: KeyLike, previous: { target: Target; at: number } | null, now: number): Target | null {
  if (key.ctrl || key.alt) return null;
  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(key.code);
  if (digit) {
    const number = Number(digit[1]);
    if (key.shift) return null;
    if (previous && now - previous.at <= JUMP_WINDOW_MS && previous.target.number === undefined) return { kind: previous.target.kind, number };
    return { kind: 'verse', number };
  }
  const kind = key.shift ? letters[key.code] : undefined;
  return kind ? { kind } : null;
}

export function jumpStep(item: SessionItem, target: Target, current: number | null): number | null {
  const matches = occurrences(item).filter(o => o.lines.length && o.section.kind === target.kind && (target.number === undefined || o.section.number === target.number));
  if (!matches.length) return null;
  const ahead = matches.find(o => current === null || o.start > current);
  return (ahead ?? matches[0]).start;
}
