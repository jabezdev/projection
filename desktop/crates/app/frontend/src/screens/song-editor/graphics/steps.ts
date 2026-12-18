import type { EmphasisCue, Section } from '../../../api/models';
import { sectionCode, slides } from '../../../song/song';
import { t } from '../../../i18n';

export type Step = { index: number; section: Section; slide: number; occurrence: number; text: string };

export function stepsOf(sections: Section[], arrangement: string[]): Step[] {
  const seen = new Map<string, number>();
  const out: Step[] = [];
  for (const id of arrangement) {
    const section = sections.find(s => s.id === id);
    if (!section) continue;
    const occurrence = seen.get(id) ?? 0;
    seen.set(id, occurrence + 1);
    slides(section).forEach((text, slide) => out.push({ index: out.length, section, slide, occurrence, text }));
  }
  return out;
}

const unitOf = (cue: EmphasisCue) => cue.unit ?? 'slide';

export function spots(cue: EmphasisCue, steps: Step[]): Step[] {
  if (!cue.sectionId) return [];
  const slide = unitOf(cue) === 'section' ? 0 : cue.slide;
  return steps.filter(s => s.section.id === cue.sectionId && s.slide === slide && (cue.occurrence === undefined || s.occurrence === cue.occurrence));
}

const nth = (n: number) => ['1st', '2nd', '3rd'][n] ?? `${n + 1}th`;

export function whereLabel(cue: EmphasisCue, sections: Section[]): string {
  const section = sections.find(s => s.id === cue.sectionId);
  if (!section) return t("Not placed: fire it any time");
  const code = sectionCode(section);
  const spot = unitOf(cue) === 'section' ? t("Start of {code}", { code }) : unitOf(cue) === 'line' ? t("{code} slide {slide}, line {line}", { code, slide: cue.slide + 1, line: (cue.line ?? 0) + 1 }) : t("{code} slide {slide}", { code, slide: cue.slide + 1 });
  return cue.occurrence === undefined ? t("{spot}, every time", { spot }) : t("{spot}, {nth} time only", { spot, nth: nth(cue.occurrence) });
}

export const cueLabelOf = (cue: EmphasisCue) => Object.values(cue.fields).find(v => v.trim())?.split('\n')[0] || t("Graphic");

export function ordered(cues: EmphasisCue[], steps: Step[]) {
  const first = (cue: EmphasisCue) => { const at = spots(cue, steps)[0]; return at ? at.index * 100 + (cue.line ?? 0) : Infinity; };
  return [...cues].sort((a, b) => first(a) - first(b));
}
