import type { ServiceItem, SessionItem } from '../../api/models';
import type { DisplayMode } from '../../api/useEngine';
import { widgetLabel } from '../../service/widgets';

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
  if (!shown) return { label: 'Cued', tone: 'cued', description: 'Projection screen is off' };
  if (frozen) return { label: 'Ready', tone: 'ready', description: 'The outputs are frozen; this shows when you unfreeze' };
  if (pending) return { label: 'Loading', tone: 'loading', description: 'Loading this cue; the previous picture may still be showing' };
  if (display !== 'live') return { label: 'Cued', tone: 'cued', description: `${display === 'black' ? 'Blackout' : display === 'logo' ? 'Logo' : 'Clear'} override is on` };
  return { label: 'On air', tone: 'live', description: 'Showing on the projection' };
}

export function itemSummary(item: SessionItem, source?: ServiceItem): string[] {
  const kind = item.kind;
  const count = (n: number, unit: string) => `${n} ${unit}${n === 1 ? '' : 's'}`;
  if (kind.kind === 'text') {
    const content = source?.content;
    if (content?.kind === 'scripture') return [content.translation, count(kind.data.steps.length, 'slide')];
    if (content?.kind === 'widget') return [widgetLabel(content.widget), count(kind.data.steps.length, 'slide')];
    if (item.song) return [count(item.song.sections.length, 'part')];
    return [count(kind.data.steps.length, 'slide')];
  }
  if (kind.kind === 'presentation') return [count((kind.data.slides ?? [kind.data.path]).length, 'slide')];
  if (kind.kind === 'capture') return [kind.data.source.kind === 'window' ? 'Window capture' : 'Screen capture'];
  if (kind.kind === 'video' || kind.kind === 'audio') return [kind.data.options?.looping ? `Looping ${kind.kind}` : kind.kind === 'video' ? 'Video' : 'Audio'];
  return [kind.kind === 'image' ? 'Image' : 'Section'];
}
