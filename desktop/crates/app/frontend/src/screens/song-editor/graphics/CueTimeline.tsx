import type { CSSProperties } from 'react';
import type { EmphasisCue } from '../../../api/models';
import { sectionCode, sectionColor } from '../../../song/song';
import { cueLabelOf, spots, type Step } from './steps';
import { t, N_ } from '../../../i18n';

export type Zoom = 'Sections' | 'Slides' | 'Lines';
type Cell = { step: Step; line: number; head: string; text: string; starts: boolean };
type Props = { steps: Step[]; cues: EmphasisCue[]; at: number; selected: string | null; zoom: Zoom; onZoom: (z: Zoom) => void; onCell: (step: Step, line: number) => void; onSelect: (id: string) => void; placing?: string };

function cellsOf(steps: Step[], zoom: Zoom): Cell[] {
  if (zoom === 'Sections') return steps.filter(s => s.slide === 0).map(step => ({ step, line: 0, head: sectionCode(step.section), text: step.text.split('\n')[0], starts: true }));
  if (zoom === 'Slides') return steps.map(step => ({ step, line: 0, head: `${sectionCode(step.section)} ${step.slide + 1}`, text: step.text.split('\n')[0], starts: step.slide === 0 }));
  return steps.flatMap(step => step.text.split('\n').map((text, line) => ({ step, line, head: line === 0 ? `${sectionCode(step.section)} ${step.slide + 1}` : '', text, starts: line === 0 && step.slide === 0 })));
}

function cellFor(cells: Cell[], step: Step, cue: EmphasisCue, zoom: Zoom) {
  if (zoom === 'Sections') return cells.findIndex(c => c.step.section.id === step.section.id && c.step.occurrence === step.occurrence);
  if (zoom === 'Slides') return cells.findIndex(c => c.step.index === step.index);
  return cells.findIndex(c => c.step.index === step.index && c.line === (cue.unit === 'line' ? cue.line ?? 0 : 0));
}

export default function CueTimeline({ steps, cues, at, selected, zoom, onZoom, onCell, onSelect, placing }: Props) {
  const cells = cellsOf(steps, zoom);
  const marks = cells.map(() => [] as { cue: EmphasisCue; repeat: boolean }[]);
  for (const cue of cues) spots(cue, steps).forEach((step, n) => { const i = cellFor(cells, step, cue, zoom); if (i >= 0) marks[i].push({ cue, repeat: n > 0 }); });
  const grid: CSSProperties = { gridTemplateColumns: `repeat(${Math.max(1, cells.length)}, minmax(${zoom === 'Lines' ? 64 : 90}px, 1fr))` };
  return <section className="cue-timeline" aria-label={t("Graphics timeline")}>
    <header>
      <div className="seam-row" role="group" aria-label={t("Zoom")}>{([N_("Sections"), N_("Slides"), N_("Lines")] as Zoom[]).map(z => <button key={z} aria-pressed={zoom === z} onClick={() => onZoom(z)}>{t(z)}</button>)}</div>
      <span className="cue-timeline-legend">{t("▼ fires by itself")}<span>{t("◆ fired by hand")}</span><span>{t("↻ repeat")}</span></span>
      {placing && <strong className="cue-timeline-placing">{t("Click a spot to place “{placing}”", { placing })}</strong>}
    </header>
    <div className="cue-timeline-scroll">
      <div className="cue-timeline-marks" style={grid}>{marks.map((list, i) => <div key={i} onClick={() => onCell(cells[i].step, cells[i].line)}>
        {list.map(({ cue, repeat }) => <button key={cue.id} className={`cue-mark${cue.auto ? '' : ' is-hand'}${repeat ? ' is-repeat' : ''}`} aria-pressed={selected === cue.id} onClick={e => { e.stopPropagation(); onSelect(cue.id); }}>{repeat ? '↻' : cue.auto ? '▼' : '◆'} {cueLabelOf(cue)}</button>)}
      </div>)}</div>
      <div className="cue-timeline-cells" style={grid}>{cells.map((cell, i) => <button key={i} className={`${cell.starts ? 'is-start' : ''}${cell.step.index === at ? ' is-at' : ''}`} style={{ '--part-color': sectionColor(cell.step.section) } as CSSProperties} onClick={() => onCell(cell.step, cell.line)}>
        {cell.head && <b>{cell.head}</b>}<span>{cell.text}</span>
      </button>)}</div>
    </div>
  </section>;
}
