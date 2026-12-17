import type { LiveService, ServiceItem, SessionItem } from '../api/models.ts';
import { clockText, type Slot } from './timing.ts';

export type PrintOptions = { times: boolean; notes: boolean; lyrics: boolean };
export type PrintBlock = { id: string; section: boolean; title: string; kind: string; time?: string; order?: string; notes?: string; words: { label?: string; text: string }[] };

type SongSection = NonNullable<SessionItem['song']>['sections'][number];
type Names = { code: (section: SongSection) => string; label: (section: SongSection) => string };

function kindOf(item: SessionItem, source: ServiceItem): string {
  const content = source.content;
  if (content.kind === 'song') return 'Song';
  if (content.kind === 'scripture') return `${content.reference} (${content.translation.toUpperCase()})`;
  if (content.kind === 'header') return 'Section';
  const kind = item.kind.kind;
  return ({ text: 'Text', image: 'Image', video: 'Video', audio: 'Music', presentation: 'Slides', capture: 'Screen capture', section: 'Section' } as Record<string, string>)[kind] ?? kind;
}

function wordsOf(item: SessionItem, source: ServiceItem, names: Names): PrintBlock['words'] {
  if (source.content.kind === 'scripture') return [];
  if (item.song) {
    const seen = new Set<string>();
    return item.song.sections.flatMap(section => {
      const text = section.lyrics.trim();
      const label = names.label(section);
      const key = `${label}\n${text}`;
      if (!text || seen.has(key)) return [];
      seen.add(key);
      return [{ label, text }];
    });
  }
  return item.kind.kind === 'text' ? item.kind.data.steps.filter(step => step.trim()).map(text => ({ text })) : [];
}

export function orderOf(live: LiveService, plan: Map<string, Slot> | null, options: PrintOptions, names: Names): PrintBlock[] {
  const shown = new Map(live.items.map(item => [item.id, item]));
  return live.service.items.flatMap(source => {
    const item = shown.get(source.id);
    if (!item) return [];
    const section = source.content.kind === 'header';
    const slot = plan?.get(source.id);
    const song = item.song;
    const credits = song?.credits;
    const kind = [kindOf(item, source), source.content.kind === 'song' && source.content.key ? `key ${source.content.key}` : '', credits?.ccli ? `CCLI ${credits.ccli}` : ''].filter(Boolean);
    const title = item.title || (section ? 'Section' : 'Untitled item');
    return [{
      id: source.id, section, title,
      kind: kind.length > 1 ? `${kind[0]} (${kind.slice(1).join(', ')})` : kind[0],
      ...(options.times && slot && (section || slot.seconds > 0) ? { time: `${slot.estimated ? '~' : ''}${clockText(slot.startMs)}` } : {}),
      ...(song ? { order: song.sections.map(section => names.code(section)).join(' ') } : {}),
      ...(options.notes && source.notes?.trim() ? { notes: source.notes.trim() } : {}),
      words: options.lyrics ? wordsOf(item, source, names) : [],
    }];
  });
}

export function orderText(live: LiveService, blocks: PrintBlock[]): string {
  const head = [live.service.title, new Date(live.service.scheduledAtMs).toLocaleDateString([], { weekday: 'long', year: 'numeric', month: 'long', day: 'numeric' }), live.service.leader ? `Led by ${live.service.leader}` : ''].filter(Boolean);
  const lines = blocks.flatMap(block => {
    if (block.section) return ['', `${block.time ? `${block.time} ` : ''}${block.title.toUpperCase()}`];
    const first = `${block.time ? `${block.time} ` : ''}${block.title} (${block.kind})`;
    return [first, ...(block.order ? [`   Order: ${block.order}`] : []), ...(block.notes ? [`   Notes: ${block.notes.replace(/\s*\n\s*/g, ' ')}`] : []),
      ...block.words.flatMap(word => ['', ...(word.label ? [`   ${word.label}`] : []), ...word.text.split('\n').map(line => `   ${line}`)]), ...(block.words.length ? [''] : [])];
  });
  return [...head, ...lines].join('\n').replace(/\n{3,}/g, '\n\n').trim();
}
