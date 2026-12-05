import { useState } from 'react';
import type { CaptureKind, CaptureSource } from '../../../api/models';
import { useCaptureSources } from '../../rundown/insert/useCaptureSources';

export default function SourcePicker({ onPick, onClose }: { onPick: (source: CaptureSource) => void; onClose: () => void }) {
  const { list, picker, pick } = useCaptureSources(true);
  const [error, setError] = useState('');
  const ask = (kind: CaptureKind) => void pick(kind).then(source => { if (source) onPick(source); }).catch(e => setError(String(e)));
  return <div className="source-panel">
    <div className="source-panel-head"><b>Add a source</b><button className="take-live" onClick={onClose}>Done</button></div>
    {picker
      ? <div className="seam-row"><button onClick={() => ask('screen')}>Pick a screen…</button><button onClick={() => ask('window')}>Pick a window…</button></div>
      : <div className="source-list">{list.length ? list.map(source => <button key={source.id} onClick={() => onPick(source)}>
        <span>{source.name}</span><small>{source.kind === 'window' ? 'Window' : 'Screen'}</small>
      </button>) : <small>No screens or windows found.</small>}</div>}
    {error && <small className="cue-problem">{error}</small>}
  </div>;
}
