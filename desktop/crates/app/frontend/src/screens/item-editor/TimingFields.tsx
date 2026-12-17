import { useState } from 'react';
import type { ItemTiming, ServiceItem } from '../../api/models';
import { lengthSeconds, lengthText, minutesOfDay, timeText } from '../../service/timing';
import type { Change } from './kinds/types';

type Props = { item: ServiceItem; onChange: (change: Change) => void };

function tidy(timing: ItemTiming): ItemTiming | undefined {
  const entries = Object.entries(timing).filter(([, value]) => value !== undefined && value !== false);
  return entries.length ? Object.fromEntries(entries) : undefined;
}

function withTiming(item: ServiceItem, patch: Partial<ItemTiming>): ServiceItem {
  const timing = tidy({ ...item.timing, ...patch });
  const next = { ...item };
  delete next.timing;
  return timing ? { ...next, timing } : next;
}

function Length({ value, onCommit }: { value: number | undefined; onCommit: (seconds: number | undefined) => void }) {
  const [text, setText] = useState(lengthText(value));
  const [bad, setBad] = useState(false);
  return <input aria-label="Planned length" inputMode="numeric" placeholder="4:30" value={text} aria-invalid={bad} onChange={e => { setText(e.target.value); setBad(false); }}
    onBlur={() => {
      const seconds = lengthSeconds(text);
      if (text.trim() && seconds === undefined) { setBad(true); return; }
      onCommit(seconds);
      setText(lengthText(seconds));
    }}/>;
}

export default function TimingFields({ item, onChange }: Props) {
  const timing = item.timing ?? {};
  const kind = item.content.kind;
  const section = kind === 'header';
  const media = kind === 'media';
  const set = (patch: Partial<ItemTiming>) => onChange(current => withTiming(current, patch));
  const advance = timing.advanceS === undefined ? '' : String(timing.advanceS);
  return <fieldset className="item-timing"><legend>Timing</legend>
    <div className="item-timing-row">
      {!section && <label className="item-field">Planned length <small>Minutes and seconds, like 4:30. Empty uses an estimate.</small><Length key={item.id} value={timing.plannedS} onCommit={seconds => set({ plannedS: seconds })}/></label>}
      <label className="item-field">{section ? 'Section starts at' : 'Start at'} <small>Clock time. The item is cued then, with a minute of warning.</small>
        <input type="time" aria-label="Start at" value={timeText(timing.startMinutes)} onChange={e => set({ startMinutes: minutesOfDay(e.target.value) })}/></label>
      <label className="item-field">{media ? 'Move on after it ends' : section ? 'Move on after, for items here' : 'Move on after'} <small>{media ? 'Seconds after the clip ends. 0 moves on at once.' : 'Seconds on each slide. Empty waits for you.'}</small>
        <span className="unit-input"><input type="number" min={media ? 0 : 1} max={3600} aria-label="Move on after seconds" value={advance} onChange={e => set({ advanceS: e.target.value === '' ? undefined : Math.min(3600, Math.max(media ? 0 : 1, Math.round(Number(e.target.value)))) })}/>s</span></label>
    </div>
    {!media && <label className="setting-check"><input type="checkbox" aria-label="Repeat" checked={!!timing.repeat} onChange={e => set({ repeat: e.target.checked })}/>{section ? 'Repeat this section' : 'Repeat this item'} <small>{section ? 'After its last item, go back to its first.' : 'After its last slide, start again instead of moving on.'}</small></label>}
  </fieldset>;
}
