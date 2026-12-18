import { memo, useMemo, type ComponentType } from 'react';
import type { ServiceItem, SessionItem, VerseStep } from '../../api/models';
import { stepIn, type Tally } from './tally';
import type { OnAir } from './useGraphicOnAir';
import AudioCard from './stream/AudioCard';
import BibleCard from './stream/BibleCard';
import CaptureCard from './stream/CaptureCard';
import ImageCard from './stream/ImageCard';
import SlidesCard from './stream/SlidesCard';
import SongCard from './stream/SongCard';
import TextCard from './stream/TextCard';
import VideoCard from './stream/VideoCard';
import { itemTone, type CardProps, type Marks } from './stream/types';

type Cue = (item: SessionItem, index?: number) => void;
type EditItem = (itemId: string, change: (source: ServiceItem) => ServiceItem) => void;
type StepBible = (itemId: string, action: VerseStep) => void;
type Shared = { grid: boolean; columns: number; advanceAt?: number; onSelect: Cue; onAir: OnAir; onError: (message: string) => void; onEdit: EditItem; onStepBible?: StepBible };
type Group = { header: SessionItem | null; number: number; items: SessionItem[] };

function cardFor(item: SessionItem): ComponentType<CardProps> {
  switch (item.kind.kind) {
    case 'text': return item.song ? SongCard : item.kind.data.captions?.length ? BibleCard : TextCard;
    case 'image': return ImageCard;
    case 'presentation': return SlidesCard;
    case 'video': return VideoCard;
    case 'audio': return AudioCard;
    case 'capture': return CaptureCard;
    default: return TextCard;
  }
}

function groupsOf(items: SessionItem[]): Group[] {
  const groups: Group[] = [];
  for (const item of items) {
    if (item.kind.kind === 'section') groups.push({ header: item, number: groups.filter(g => g.header).length + 1, items: [] });
    else if (groups.length) groups[groups.length - 1].items.push(item);
    else groups.push({ header: null, number: 0, items: [item] });
  }
  return groups;
}

const StreamItem = memo(function StreamItem({ item, marks, grid, columns, advanceAt, onSelect, onAir, onError, onEdit, onStepBible }: { item: SessionItem; marks: Marks } & Shared) {
  const Card = cardFor(item);
  return <article className={`stream-item kind-${item.kind.kind}`} data-item-id={item.id} data-item-tone={itemTone(marks)}>
    <Card item={item} marks={marks} grid={grid} columns={columns} advanceAt={marks.live !== null ? advanceAt : undefined} onAir={onAir} onError={onError}
      onCue={index => onSelect(item, index)} onEdit={change => onEdit(item.id, change)} onStepBible={onStepBible ? action => onStepBible(item.id, action) : undefined}/>
  </article>;
});

const LyricStream = memo(function LyricStream({ items, tally, ...shared }: { items?: SessionItem[]; tally: Tally } & Shared) {
  const groups = useMemo(() => groupsOf(items ?? []), [items]);
  const marksOf = (id: string): Marks => ({ live: stepIn(tally.live, id), ready: stepIn(tally.ready, id), next: stepIn(tally.next, id), cleared: tally.cleared });
  if (!items?.length) return <p className="empty-panel">Your service lyrics will appear here.</p>;
  return <>{groups.map((group, i) => <section key={group.header?.id ?? `lead-${i}`} className="stream-group" data-item-id={group.header?.id}>
    <div className="stream-spine"><b>{group.header ? `${group.number}. ${group.header.title || 'Section'}` : ''}</b></div>
    <div className="stream-items">
      {group.items.map(item => <StreamItem key={item.id} item={item} marks={marksOf(item.id)} {...shared}/>)}
      {!group.items.length && <p className="stream-empty">No items in this section.</p>}
    </div>
  </section>)}</>;
});
export default LyricStream;
