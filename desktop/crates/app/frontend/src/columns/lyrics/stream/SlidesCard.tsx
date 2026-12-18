import { useState, type CSSProperties } from 'react';
import type { SlideSection } from '../../../api/models';
import { Background } from '../../../song/SlidePreview';
import { Icon } from '../../../ui/Icons';
import ItemBar from './ItemBar';
import SectionName from './SectionName';
import Switch from './Switch';
import { withSections } from './edit';
import { stepClass, type CardProps } from './types';
import { t } from '../../../i18n';

const SIZES = ['S', 'M', 'L'] as const;
const COLUMNS = { S: 6, M: 4, L: 3 };

type Group = { section: SlideSection | null; start: number; end: number };

function groupsOf(count: number, sections: SlideSection[]): Group[] {
  const starts = [...sections].filter(s => s.start > 0 && s.start < count).sort((a, b) => a.start - b.start);
  const first = sections.find(s => s.start === 0) ?? null;
  const all = [{ section: first, start: 0 }, ...starts.map(section => ({ section, start: section.start }))];
  return all.map((g, i) => ({ ...g, end: all[i + 1]?.start ?? count })).filter(g => g.end > g.start);
}

export default function SlidesCard({ item, marks, onCue, onEdit }: CardProps) {
  const [size, setSize] = useState<(typeof SIZES)[number]>('M');
  if (item.kind.kind !== 'presentation') return null;
  const paths = item.kind.data.slides?.length ? item.kind.data.slides : [item.kind.data.path];
  const sections = item.kind.data.sections ?? [];
  const groups = groupsOf(paths.length, sections);
  const save = (next: SlideSection[]) => onEdit(s => withSections(s, next));
  const startAt = (start: number) => save([...sections.filter(s => s.start !== start), { name: t("New section"), start }]);
  const nextStart = marks.live ?? Math.min(paths.length - 1, Math.max(0, ...sections.map(s => s.start + 1)));
  return <>
    <ItemBar item={item} marks={marks}>
      <Switch label={t("Slide size")} options={SIZES} value={size} onChange={setSize}/>
      <button className="bar-button" title={t("Start a section at the slide on air, or after the last section")} onClick={() => startAt(nextStart)}><Icon name="plus"/><span>{t("Section")}</span></button>
    </ItemBar>
    {groups.map(group => <div key={group.start} className="part-row is-slides">
      <div className="part-gutter is-wide">
        {group.section
          ? <SectionName section={group.section} onRename={name => save(sections.map(s => s === group.section ? { ...s, name } : s))} onRemove={() => save(sections.filter(s => s !== group.section))}/>
          : <b className="gutter-muted">{t("Slides")}</b>}
        <small>{group.end - group.start > 1 ? `${group.start + 1}–${group.end}` : group.start + 1}</small>
      </div>
      <div className="slide-grid" style={{ '--slide-cols': COLUMNS[size] } as CSSProperties}>
        {paths.slice(group.start, group.end).map((path, k) => {
          const step = group.start + k;
          return <div key={step} className="slide-cell" data-step-index={step}>
            <button className={`slide-tile ${stepClass(marks, step)}`} aria-label={t("Put slide {v} on air", { v: step + 1 })} onClick={() => onCue(step)}>
              <Background path={path} fit="contain"/><span className="thumb-badge">{step + 1}</span>
            </button>
            {step > 0 && !sections.some(s => s.start === step) && <button className="slide-split" title={t("Start a section here")} onClick={() => startAt(step)}>§</button>}
          </div>;
        })}
      </div>
    </div>)}
  </>;
}
