import { useState } from 'react';
import type { CaptureKind, CaptureSource } from '../../../api/models';
import { KIND_NAME } from '../../../library/liveSources';
import { useCaptureSources } from '../../rundown/insert/useCaptureSources';
import WebAddressForm from '../../rundown/insert/WebAddressForm';

export default function SourcePicker({ onPick, onClose }: { onPick: (source: CaptureSource) => void; onClose: () => void }) {
  const { list, live, picker, pick, choose } = useCaptureSources(true);
  const [error, setError] = useState('');
  const [web, setWeb] = useState(false);
  const ask = (kind: CaptureKind) => void pick(kind).then(source => { if (source) onPick(source); }).catch(e => setError(String(e)));
  const all = [...live, ...(picker ? [] : list)];
  return <div className="source-panel">
    <div className="source-panel-head"><b>Add a source</b><button className="take-live" onClick={onClose}>Done</button></div>
    {picker && <div className="seam-row"><button onClick={() => ask('screen')}>Pick a screen…</button><button onClick={() => ask('window')}>Pick a window…</button></div>}
    <div className="source-list">{all.map(source => <button key={source.id} onClick={() => void choose(source).then(onPick).catch(e => setError(String(e)))}>
      <span>{source.name}</span><small>{KIND_NAME[source.kind]}</small>
    </button>)}
    <button aria-pressed={web} onClick={() => setWeb(!web)}><span>Web page…</span><small>YouTube, Slides, Canva</small></button></div>
    {web && <WebAddressForm onAdd={onPick}/>}
    {!all.length && !picker && <small>No screens, windows or cameras found.</small>}
    {error && <small className="cue-problem">{error}</small>}
  </div>;
}
