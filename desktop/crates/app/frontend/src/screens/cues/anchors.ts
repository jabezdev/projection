import type { EmphasisCue, Section } from '../../api/models';
import { sectionCode, slides } from '../../song/song';
import { t } from '../../i18n';

export type Anchor = { sectionId?: string; slide: number };
export type AnchorOption = Anchor & { key: string; label: string };

export const anchorKey = (a: Anchor) => a.sectionId ? `${a.sectionId}:${a.slide}` : '';

export function anchorOptions(sections: Section[]): AnchorOption[] {
  return sections.flatMap(section => slides(section).map((text, slide) => ({
    sectionId: section.id, slide, key: `${section.id}:${slide}`,
    label: `${sectionCode(section)}: ${text.split('\n')[0].trim() || 'slide ' + (slide + 1)}`,
  })));
}

export function anchorLabel(cue: EmphasisCue, options: AnchorOption[]) {
  if (!cue.sectionId) return t("Not tied to a line");
  return options.find(o => o.key === anchorKey(cue))?.label ?? t("Its line was removed");
}
