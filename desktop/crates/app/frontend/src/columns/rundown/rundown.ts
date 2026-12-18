import type { ServiceItem, SessionItem } from '../../api/models';
import type { DisplayMode } from '../../api/useEngine';
import { t } from '../../i18n';

export type RundownGroup = { section: SessionItem | null; items: SessionItem[] };

export function groupRundown(items: SessionItem[]): RundownGroup[] {
  const groups: RundownGroup[] = [{ section: null, items: [] }];
  for (const item of items) {
    if (item.kind.kind === 'section') groups.push({ section: item, items: [] });
    else groups[groups.length - 1].items.push(item);
  }
  return groups.filter(group => group.section || group.items.length);
}

export function cueStatus(shown: boolean, pending: boolean, display: DisplayMode = 'live', frozen = false) {
  if (!shown) return { label: t("Cued"), tone: 'cued', description: t("Projection screen is off") };
  if (frozen) return { label: t("Ready"), tone: 'ready', description: t("The outputs are frozen; this shows when you unfreeze") };
  if (pending) return { label: t("Loading"), tone: 'loading', description: t("Loading this cue; the previous picture may still be showing") };
  if (display !== 'live') return { label: t("Cued"), tone: 'cued', description: (display === 'black' ? t("Blackout override is on") : display === 'logo' ? t("Logo override is on") : t("Clear override is on")) };
  return { label: t("On air"), tone: 'live', description: t("Showing on the projection") };
}

export function itemSummary(item: SessionItem, source?: ServiceItem): string[] {
  const kind = item.kind;
  const count = (n: number, unit: string) => `${n} ${unit}${n === 1 ? '' : 's'}`;
  if (kind.kind === 'text') {
    const content = source?.content;
    if (content?.kind === 'scripture') return [content.translation, count(kind.data.steps.length, 'slide')];
    if (item.song) return [count(item.song.sections.length, 'part')];
    return [count(kind.data.steps.length, 'slide')];
  }
  if (kind.kind === 'presentation') return [count((kind.data.slides ?? [kind.data.path]).length, 'slide')];
  if (kind.kind === 'capture') return [kind.data.source.kind === 'window' ? t("Window capture") : t("Screen capture")];
  if (kind.kind === 'video' || kind.kind === 'audio') return [kind.data.options?.looping ? (kind.kind === 'video' ? t("Looping video") : t("Looping audio")) : kind.kind === 'video' ? t("Video") : t("Audio")];
  return [kind.kind === 'image' ? t("Image") : t("Section")];
}
