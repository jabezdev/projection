import { newId, type ServiceItem } from '../api/models.ts';
import { looksLikeReference } from './plan/runSheet.ts';
import { scriptureItem } from './serviceItems.ts';

export type OutlinePart = { kind: 'text'; title: string; steps: string[] } | { kind: 'scripture'; reference: string };

const HEADING = /^\s*#+\s*(.*)$/;
const BULLET = /^\s*(?:[-*•]|\d+[.)])\s+/;
const QUOTE = /^\s*>\s?/;

const blocksOf = (text: string) => text.replace(/\r\n?/g, '\n').split(/\n[ \t]*\n/).map(block => block.split('\n').map(line => line.trimEnd()).filter(line => line.trim())).filter(block => block.length);
const referenceLines = (block: string[]) => block.every(line => looksLikeReference(line.replace(BULLET, '')));

export function outlineCandidates(text: string): string[] {
  return [...new Set(blocksOf(text).flatMap(block => block.flatMap(line => HEADING.test(line) ? [] : [line.replace(BULLET, '').trim()]).filter(looksLikeReference)))];
}

export function parseOutline(text: string, references: (line: string) => string | undefined): OutlinePart[] {
  const parts: OutlinePart[] = [];
  const cursor: { part?: Extract<OutlinePart, { kind: 'text' }> } = {};
  const open = (title: string) => { cursor.part = { kind: 'text', title, steps: [] }; parts.push(cursor.part); return cursor.part; };
  for (const block of blocksOf(text)) {
    const heading = HEADING.exec(block[0]);
    if (heading) { open(heading[1].trim() || 'Point'); block.shift(); if (!block.length) continue; }
    const lines = block.map(line => line.replace(BULLET, '').trim());
    if (referenceLines(block) && lines.every(line => references(line))) {
      for (const line of lines) parts.push({ kind: 'scripture', reference: references(line)! });
      cursor.part = undefined;
      continue;
    }
    const target = cursor.part ?? open('Sermon');
    const slide = block.map(line => line.replace(QUOTE, '').trim()).join('\n');
    target.steps.push(slide);
  }
  return parts.filter(part => part.kind === 'scripture' || part.steps.length);
}

export function outlineItems(parts: OutlinePart[], translation: string, background?: string): ServiceItem[] {
  return parts.map(part => part.kind === 'scripture'
    ? scriptureItem(part.reference, translation, undefined, undefined, background)
    : { id: newId(), title: part.title, content: { kind: 'text', steps: part.steps } });
}
