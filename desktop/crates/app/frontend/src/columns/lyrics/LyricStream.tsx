import { memo, useMemo } from 'react';
import type { SessionItem } from '../../api/models';
import { occurrences, sectionColor, sectionLabel } from '../../song/song';
import { CaptureCueTile, ImageCue, MediaCue, SlidesCue } from './StreamCues';
type Cue = (item: SessionItem, index?: number) => void;
const StreamItem = memo(function StreamItem({ item, active, step, onSelect }: { item: SessionItem; active: boolean; step?: number | null; onSelect: Cue }) {
  const parts = useMemo(() => occurrences(item), [item]);
  if (item.kind.kind === 'section') return <h2 className="stream-section" data-item-id={item.id}><span>{item.title || 'Section'}</span></h2>;
  const cue = (index?: number) => onSelect(item, index);
  return <article className="stream-song" data-item-id={item.id}><h3>{item.title?.replaceAll(' · ', ' / ') || item.kind.kind}</h3>{item.kind.kind === 'text'
    ? parts.map(({ key, section, lines, start }) => <section className="stream-part" key={key}><div className={`part-rail part-${section.kind}`} style={{ borderInlineStartColor: sectionColor(section) }} title={sectionLabel(section)}><span>{sectionLabel(section)}</span></div><div className="part-lines">{lines.map((line, index) => <button aria-current={active && step === start + index ? 'step' : undefined} data-step-index={start + index} className={`lyric-line ${active && step === start + index ? 'is-live' : ''}`} key={index} onClick={() => onSelect(item, start + index)}><span className="line-code">{start + index + 1}</span><span>{line}</span></button>)}</div></section>)
    : item.kind.kind === 'presentation' ? <SlidesCue item={item} active={active} step={step} onCue={cue}/>
    : item.kind.kind === 'image' ? <ImageCue item={item} active={active} onCue={cue}/>
    : item.kind.kind === 'capture' ? <CaptureCueTile item={item} active={active} onCue={cue}/>
    : <MediaCue item={item} active={active} onCue={cue}/>}</article>;
});
const LyricStream = memo(function LyricStream({ items, activeId, activeStep, onSelect }: { items?: SessionItem[]; activeId?: string | null; activeStep?: number | null; onSelect: Cue }) {
  return <>{items?.map(item => <StreamItem key={item.id} item={item} active={activeId === item.id} step={activeId === item.id ? activeStep : null} onSelect={onSelect}/>)}{!items?.length && <p className="empty-panel">Your service lyrics will appear here.</p>}</>;
});
export default LyricStream;
