import type { EmphasisCue, LiveCue, SongItem, SongVersion } from '../api/models';
import { resolveSong, slides } from './song';
import { t } from '../i18n';

function sources(item: SongItem, version: SongVersion): (string | undefined)[] {
  const has = (id?: string) => !!id && version.sections.some(s => s.id === id);
  if (!item.arrangement) return version.arrangement.filter(has);
  return item.arrangement.filter(e => !(e.sectionId && !has(e.sectionId) && !Object.values(e.variation ?? {}).some(v => v !== undefined))).map(e => e.sectionId);
}

export const cuesOf = (item: SongItem, version: SongVersion): EmphasisCue[] => item.cues ?? version.cues ?? [];

export function placeCues(item: SongItem, version: SongVersion): LiveCue[] {
  const sections = resolveSong(item, version);
  const origin = sources(item, version);
  const spans: { source?: string; start: number; count: number }[] = [];
  let step = 0;
  sections.forEach((section, i) => { const count = slides(section).length; spans.push({ source: origin[i], start: step, count }); step += count; });
  return cuesOf(item, version).map(cue => ({
    cue,
    steps: cue.sectionId ? spans.filter(s => s.source === cue.sectionId && cue.slide < s.count).map(s => s.start + cue.slide) : [],
  }));
}

export const cueLabel = (cue: EmphasisCue) => Object.values(cue.fields).find(v => v.trim())?.split('\n')[0].trim() || t("Graphic");
