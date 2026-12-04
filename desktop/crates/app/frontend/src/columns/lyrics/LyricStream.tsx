import { memo, useMemo, type CSSProperties } from 'react';
import type { SessionItem } from '../../api/models';
import { occurrences, sectionColor, sectionLabel } from '../../song/song';
import { CaptureCueTile, ImageCue, MediaCue, SlidesCue } from './StreamCues';
import { stepIn, type Tally } from './tally';
import CueButtons from './CueButtons';
import type { OnAir } from './useGraphicOnAir';

type Cue = (item: SessionItem, index?: number) => void;
type Marks = { live: number | null; ready: number | null; next: number | null; cleared: boolean };
type Graphics = { onAir: OnAir; onError: (message: string) => void };

function lineClass(marks: Marks, step: number) {
  if (marks.live === step) return marks.cleared ? 'is-live is-cleared' : 'is-live';
  if (marks.ready === step) return 'is-ready';
  if (marks.next === step) return 'is-next';
  return '';
}

const StreamItem = memo(function StreamItem({ item, live, ready, next, cleared, onSelect, onAir, onError }: { item: SessionItem; onSelect: Cue } & Marks & Graphics) {
  const parts = useMemo(() => occurrences(item), [item]);
  const cues = item.song?.cues ?? [];
  const onItem = onAir?.itemId === item.id ? onAir : null;
  const at = (step: number) => cues.filter(c => c.steps.includes(step));
  if (item.kind.kind === 'section') return <h2 className="stream-section" data-item-id={item.id}><span>{item.title || 'Section'}</span></h2>;
  const marks = { live, ready, next, cleared };
  const cue = (index?: number) => onSelect(item, index);
  const active = live !== null;
  const tone = ready !== null ? 'ready' : next !== null ? 'next' : undefined;
  return <article className="stream-song" data-item-id={item.id} data-tally={tone}><h3>{item.title?.replaceAll(' · ', ' / ') || item.kind.kind}</h3>
    <CueButtons itemId={item.id} cues={cues.filter(c => !c.steps.length)} onAir={onItem} loose onError={onError}/>{item.kind.kind === 'text'
    ? parts.map(({ key, section, lines, start }) => <section className="stream-part" key={key} style={{ '--part-color': sectionColor(section) } as CSSProperties}>
      <div className={`part-rail part-${section.kind}`} style={{ borderInlineStartColor: sectionColor(section) }} title={sectionLabel(section)}><span>{sectionLabel(section)}</span></div>
      <div className="part-lines">{lines.map((line, index) => {
        const step = start + index;
        const here = at(step);
        const button = <button aria-current={live === step ? 'step' : undefined} data-step-index={step} className={`lyric-line ${lineClass(marks, step)}`} key={index} onClick={() => onSelect(item, step)}>
          <span className="line-code">{step + 1}</span><span>{line}</span>
        </button>;
        return here.length ? <div className="lyric-cell" key={index}>{button}<CueButtons itemId={item.id} cues={here} onAir={onItem} onError={onError}/></div> : button;
      })}</div>
    </section>)
    : item.kind.kind === 'presentation' ? <SlidesCue item={item} active={active} step={live} onCue={cue}/>
    : item.kind.kind === 'image' ? <ImageCue item={item} active={active} onCue={cue}/>
    : item.kind.kind === 'capture' ? <CaptureCueTile item={item} active={active} onCue={cue}/>
    : <MediaCue item={item} active={active} onCue={cue}/>}</article>;
});

const LyricStream = memo(function LyricStream({ items, tally, onSelect, onAir, onError }: { items?: SessionItem[]; tally: Tally; onSelect: Cue } & Graphics) {
  return <>{items?.map(item => <StreamItem key={item.id} item={item} live={stepIn(tally.live, item.id)} ready={stepIn(tally.ready, item.id)} next={stepIn(tally.next, item.id)}
    cleared={tally.cleared} onSelect={onSelect} onAir={onAir} onError={onError}/>)}{!items?.length && <p className="empty-panel">Your service lyrics will appear here.</p>}</>;
});
export default LyricStream;
