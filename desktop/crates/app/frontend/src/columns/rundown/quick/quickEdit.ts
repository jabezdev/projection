import type { ServiceItem, SessionItem, SongVersion } from '../../../api/models';
import { invoke } from '../../../api/tauri';
import { occurrences, sectionCode, sectionLabel } from '../../../song/song';
import { withPartLyrics } from '../../../service/serviceItems';
import { t } from '../../../i18n';

export type Part = { id: string; code: string; label: string; start: number; length: number; occurrence: number; text: string; editable: boolean };

export function partsOf(item: SessionItem, source?: ServiceItem): Part[] {
  const kind = item.kind;
  if (kind.kind !== 'text') return [];
  if (item.song || kind.data.captions?.length) return occurrences(item).map(({ section, lines, start }, occurrence) => ({
    id: `${sectionCode(section)}|${sectionLabel(section)}`, code: sectionCode(section), label: sectionLabel(section), start, length: lines.length, occurrence,
    text: item.song ? section.lyrics : lines.join('\n\n'), editable: !!item.song && source?.content.kind === 'song',
  }));
  return kind.data.steps.map((text, index) => ({ id: String(index), code: String(index + 1), label: t("Slide {n}", { n: index + 1 }), start: index, length: 1, occurrence: index, text, editable: source?.content.kind === 'text' }));
}

export const tabsOf = (parts: Part[]) => parts.filter((part, index) => parts.findIndex(other => other.id === part.id) === index);

export function partAt(parts: Part[], index: number) {
  const found = parts.find(part => index >= part.start && index < part.start + Math.max(1, part.length)) ?? parts[0];
  return found && tabsOf(parts).find(part => part.id === found.id);
}

export async function withWords(source: ServiceItem, item: SessionItem, part: Part, text: string): Promise<ServiceItem> {
  const content = source.content;
  if (content.kind === 'text') return { ...source, content: { ...content, steps: content.steps.map((step, index) => index === part.start ? text : step) } };
  if (content.kind === 'song' && item.song) {
    const version = await invoke<SongVersion>('get_song_version', { id: item.song.version_id });
    return { ...source, content: { ...withPartLyrics(content, version, part.occurrence, text), kind: 'song' } };
  }
  throw new Error(t("These words can only be changed in the full editor."));
}
