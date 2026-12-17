import type { Found } from './sheet.ts';

export type Landing = { sectionId: string; slide: number; text: string };

export function landingLine(sheet: string, found: Found[], landing: Landing): number {
  const start = found.find(part => part.id === landing.sectionId)?.line ?? 0;
  const wanted = landing.text.trim();
  const lines = sheet.split('\n');
  for (let i = start; i < lines.length; i++) if (lines[i].trim() === wanted) return i;
  return start;
}
