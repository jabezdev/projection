import { useState } from 'react';
import { formatBytes, formatRecordingClock, type RecordingStatus } from '../../../api/recording';
import { Icon } from '../../../ui/Icons';

type Props = {
  status: RecordingStatus;
  busy: boolean;
  onStart: () => Promise<void>;
  onTogglePause: () => Promise<void>;
  onStop: () => Promise<void>;
  onMark: (label: string) => Promise<void>;
  onSettings?: () => void;
  onDone: () => void;
};

export default function RecordSheet({ status, busy, onStart, onTogglePause, onStop, onMark, onSettings, onDone }: Props) {
  const [label, setLabel] = useState('');
  const meter = Math.min(100, Math.round(Math.max(0, Math.min(1, status.level)) * 100));
  const lastMarker = status.markers.at(-1);

  const submitMarker = () => {
    const text = label;
    setLabel('');
    void onMark(text);
  };

  return <div className="audio-sheet" role="group" aria-label="Audio recording">
    <h3>{status.active ? (status.paused ? 'Recording paused' : 'Recording live') : 'Sermon recording'}</h3>
    <div className="record-readout">
      <strong className={`record-clock tabular${status.active && !status.paused ? ' is-live' : ''}`}>
        {formatRecordingClock(status.elapsed_ms)}
      </strong>
      <span className="record-meta tabular">
        {status.active ? formatBytes(status.bytes_written) : 'Crash-safe WAV'}
      </span>
    </div>
    <div className="record-meter" aria-label="Recording level">
      <span className={meter >= 95 ? 'is-hot' : ''} style={{ width: `${meter}%` }}/>
    </div>
    {status.source_label && <p className="record-source" title={status.source_label}>{status.source_label}</p>}
    {status.error && <p className="audio-status is-problem" title={status.error}>{status.error}</p>}
    <div className="audio-choices is-two">
      {!status.active ? <button type="button" className="record-start" disabled={busy} onClick={() => void onStart()}>Record</button>
        : <button type="button" aria-pressed={status.paused} disabled={busy} onClick={() => void onTogglePause()}>{status.paused ? 'Resume' : 'Pause'}</button>}
      <button type="button" disabled={busy || !status.active} onClick={() => void onStop()}>Stop</button>
    </div>
    {status.active && <div className="record-marker-box">
      <input
        aria-label="Marker label"
        placeholder="Marker note…"
        value={label}
        onChange={e => setLabel(e.target.value)}
        onKeyDown={e => { if (e.key === 'Enter') { e.preventDefault(); submitMarker(); } }}
      />
      <button type="button" disabled={busy} title="Drop a timestamp marker" onClick={submitMarker}>
        <Icon name="flag"/><span>Mark</span>
      </button>
    </div>}
    {lastMarker && <p className="record-last-marker" title={lastMarker.label}>
      {formatRecordingClock(lastMarker.at_ms)} {lastMarker.label} ({status.markers.length})
    </p>}
    <span className="audio-sheet-fill"/>
    {onSettings && <button type="button" className="audio-sheet-sub" onClick={onSettings}>Input device & files…</button>}
    <button type="button" className="audio-sheet-done" onClick={onDone}>Done</button>
  </div>;
}
