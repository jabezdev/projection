import { useEffect, useState, type CSSProperties } from 'react';
import type { SlideSection } from '../../../api/models';
import { Background } from '../../../song/SlidePreview';
import { Icon } from '../../../ui/Icons';
import ItemBar from './ItemBar';
import SectionName from './SectionName';
import Switch from './Switch';
import { withPresentation, withSections } from './edit';
import { stepClass, type CardProps } from './types';

const SIZES = ['S', 'M', 'L'] as const;
const COLUMNS = { S: 6, M: 4, L: 3 };
const INTERVALS = [0, 5, 10, 15, 20, 30, 60];

function useSecondsLeft(at?: number) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!at) return;
    const timer = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, [at]);
  return at ? Math.max(0, Math.ceil((at - now) / 1000)) : null;
}

type Group = { section: SlideSection | null; start: number; end: number };

function groupsOf(count: number, sections: SlideSection[]): Group[] {
  const starts = [...sections].filter(s => s.start > 0 && s.start < count).sort((a, b) => a.start - b.start);
  const first = sections.find(s => s.start === 0) ?? null;
  const all = [{ section: first, start: 0 }, ...starts.map(section => ({ section, start: section.start }))];
  return all.map((g, i) => ({ ...g, end: all[i + 1]?.start ?? count })).filter(g => g.end > g.start);
}

export default function SlidesCard({ item, marks, advanceAt, onCue, onEdit }: CardProps) {
  const [size, setSize] = useState<(typeof SIZES)[number]>('M');
  const left = useSecondsLeft(marks.live !== null ? advanceAt : undefined);
  if (item.kind.kind !== 'presentation') return null;
  const paths = item.kind.data.slides?.length ? item.kind.data.slides : [item.kind.data.path];
  const sections = item.kind.data.sections ?? [];
  const interval = Math.round((item.kind.data.advance_ms ?? 0) / 1000);
  const looping = !!item.kind.data.looping;
  const groups = groupsOf(paths.length, sections);
  const save = (next: SlideSection[]) => onEdit(s => withSections(s, next));
  const startAt = (start: number) => save([...sections.filter(s => s.start !== start), { name: "New section", start }]);
  const nextStart = marks.live ?? Math.min(paths.length - 1, Math.max(0, ...sections.map(s => s.start + 1)));
  return <>
    <ItemBar item={item} marks={marks}>
      {left !== null && <span className="bar-note">Next slide in {left} s</span>}
      <select className="bar-select" aria-label="Auto-advance slides" value={interval} onChange={e => { const secs = Number(e.target.value); onEdit(s => withPresentation(s, { advance_ms: secs ? secs * 1000 : undefined, ...(secs ? {} : { looping: false }) })); }}>
        {INTERVALS.map(s => <option key={s} value={s}>{s ? `Every ${s} s` : 'Manual'}</option>)}
      </select>
      {interval > 0 && <button className="bar-button" aria-pressed={looping} title="Return to slide 1 after the last slide" onClick={() => onEdit(s => withPresentation(s, { looping: !looping }))}>Loop</button>}
      <Switch label="Slide size" options={SIZES} value={size} onChange={setSize}/>
      <button className="bar-button" title="Start a section at the slide on air, or after the last section" onClick={() => startAt(nextStart)}><Icon name="plus"/><span>Section</span></button>
    </ItemBar>
    {groups.map(group => <div key={group.start} className="part-row is-slides">
      <div className="part-gutter is-wide">
        {group.section
          ? <SectionName section={group.section} onRename={name => save(sections.map(s => s === group.section ? { ...s, name } : s))} onRemove={() => save(sections.filter(s => s !== group.section))}/>
          : <b className="gutter-muted">Slides</b>}
        <small>{group.end - group.start > 1 ? `${group.start + 1}–${group.end}` : group.start + 1}</small>
      </div>
      <div className="slide-grid" style={{ '--slide-cols': COLUMNS[size] } as CSSProperties}>
        {paths.slice(group.start, group.end).map((path, k) => {
          const step = group.start + k;
          return <div key={step} className="slide-cell" data-step-index={step}>
            <button className={`slide-tile ${stepClass(marks, step)}`} aria-label={`Put slide ${step + 1} on air`} onClick={() => onCue(step)}>
              <Background path={path} fit="contain"/><span className="thumb-badge">{step + 1}</span>
            </button>
            {step > 0 && !sections.some(s => s.start === step) && <button className="slide-split" title="Start a section here" onClick={() => startAt(step)}>§</button>}
          </div>;
        })}
      </div>
    </div>)}
  </>;
}
