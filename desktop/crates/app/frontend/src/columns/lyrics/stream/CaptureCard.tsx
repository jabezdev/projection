import { useState } from 'react';
import { defaultCaptureOptions, type CaptureInput, type CaptureOptions, type CaptureSource } from '../../../api/models';
import { Icon } from '../../../ui/Icons';
import { pressWebKey } from '../../../api/liveSources';
import { KIND_ICON, KIND_NAME, sourceNeedsStepControls } from '../../../library/liveSources';
import ItemBar from './ItemBar';
import SlideshowControls from './SlideshowControls';
import SourcePicker from './SourcePicker';
import Switch from './Switch';
import { inputsOf, withInputs } from './edit';
import { useCaptureProblem } from './useCaptureProblem';
import type { CardProps } from './types';

const FITS = ['Fit', 'Fill'] as const;

export default function CaptureCard({ item, marks, onCue, onEdit }: CardProps) {
  const [picked, setPicked] = useState<number | null>(null);
  const [adding, setAdding] = useState(false);
  const data = item.kind.kind === 'capture' ? item.kind.data : null;
  const inputs: CaptureInput[] = data ? (data.inputs?.length ? data.inputs : [{ source: data.source, options: data.options ?? defaultCaptureOptions }]) : [];
  const live = marks.live !== null ? Math.min(marks.live, inputs.length - 1) : null;
  const selected = Math.min(picked ?? live ?? 0, inputs.length - 1);
  const problem = useCaptureProblem(live !== null ? inputs[live]?.source.id ?? null : null);
  if (!data) return null;
  const current = inputs[selected];
  const options = { ...defaultCaptureOptions, ...current?.options };
  const save = (change: (list: CaptureInput[]) => CaptureInput[]) => onEdit(s => withInputs(s, change(inputsOf(s))));
  const setOptions = (change: Partial<CaptureOptions>) => save(list => list.map((input, i) => i === selected ? { ...input, options: { ...defaultCaptureOptions, ...input.options, ...change } } : input));
  const add = (source: CaptureSource) => { save(list => [...list, { source, options: defaultCaptureOptions }]); setPicked(inputs.length); setAdding(false); };
  const status = (i: number) => live === i ? (problem ? `⚠ ${problem}` : 'Live') : 'Ready';
  return <>
    <ItemBar item={item} marks={marks}>
      <button className="bar-button" aria-pressed={adding} onClick={() => setAdding(!adding)}><Icon name="plus"/><span>Source</span></button>
    </ItemBar>
    <div className="capture-card">
      <div className="source-grid">{inputs.map((input, i) => <button key={`${input.source.id}-${i}`} data-step-index={i}
        className={`source-tile ${live === i ? (marks.cleared ? 'is-live is-cleared' : 'is-live') : ''} ${selected === i ? 'is-picked' : ''}`} onClick={() => setPicked(i)}>
        <span className="source-art"><Icon name={KIND_ICON[input.source.kind]}/></span>
        <span className="source-name">{input.source.name}</span>
        <span className={`source-status ${live === i && problem ? 'is-problem' : ''}`}>{status(i)}</span>
      </button>)}</div>
      {adding ? <SourcePicker onPick={add} onClose={() => setAdding(false)}/> : current && <div className="source-panel">
        <div className="source-panel-head">
          <b>{current.source.name}</b>
          {live === selected ? <span className="item-live"><span className="lamp"/>Live</span> : <button className="take-live" onClick={() => onCue(selected)}>Take live</button>}
        </div>
        <small>{KIND_NAME[current.source.kind]}{live === selected && problem ? `, ${problem}` : ''}</small>
        {current.source.kind === 'web' && <div className="seam-row page-controls" role="group" aria-label="Page controls">
          {sourceNeedsStepControls(current.source) && <><button disabled={live !== selected} onClick={() => void pressWebKey(current.source.id, 'previous')}>Previous</button><button disabled={live !== selected} onClick={() => void pressWebKey(current.source.id, 'next')}>Next</button></>}
          <button disabled={live !== selected} onClick={() => void pressWebKey(current.source.id, 'reload')}>Reload</button>
        </div>}
        {current.source.kind === 'slideshow' && <SlideshowControls id={current.source.id} live={live === selected}/>}
        <label className="opt-row"><span>Picture</span><Switch label="Picture fit" options={FITS} value={options.projection_fit === 'fill' ? 'Fill' : 'Fit'}
          onChange={f => setOptions({ projection_fit: f === 'Fill' ? 'fill' : 'fit', confidence_fit: f === 'Fill' ? 'fill' : 'fit' })}/></label>
        <label className="opt-row opt-check"><input type="checkbox" checked={options.projection} onChange={e => setOptions({ projection: e.target.checked })}/><span>Projection</span></label>
        <label className="opt-row opt-check"><input type="checkbox" checked={options.confidence} onChange={e => setOptions({ confidence: e.target.checked })}/><span>Confidence</span></label>
        {inputs.length > 1 && <button className="remove-source" onClick={() => { save(list => list.filter((_, i) => i !== selected)); setPicked(null); }}>Remove source</button>}
      </div>}
    </div>
  </>;
}
