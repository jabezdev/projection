import { useState } from 'react';
import CommitInput from './CommitInput';
import { invoke } from '../../../api/tauri';
import type { FeedDef, OutputDef } from '../../../output/outputs';
import { clock, type FeedStatus } from './feed-status';

type Props = { output: OutputDef; feed: FeedDef; status?: FeedStatus; onChange: (feed: FeedDef) => void; onError: (message: string) => void; onToggled: () => void };

export default function RecordingSettings({ output, feed, status, onChange, onError, onToggled }: Props) {
  const [saved, setSaved] = useState('');
  const recording = status?.recording;
  const toggle = () => {
    const command = recording ? 'stop_recording' : 'start_recording';
    void invoke<string>(command, { output: output.id })
      .then(path => { setSaved(recording ? `Saved to ${path}` : ''); onToggled(); })
      .catch(e => { onError(String(e)); onToggled(); });
  };
  return <fieldset>
    <legend>Recording</legend>
    <label>Folder
      <CommitInput key={`${output.id}:${feed.record.folder}`} value={feed.record.folder} placeholder="Videos, in a PALTO folder" disabled={Boolean(recording)}
        onCommit={folder => onChange({ ...feed, record: { ...feed.record, folder } })}/>
    </label>
    {feed.backdrop === 'transparent' && <label className="check">
      <input type="checkbox" checked={feed.record.alpha} disabled={Boolean(recording)}
        onChange={e => onChange({ ...feed, record: { ...feed.record, alpha: e.target.checked } })}/>
      Keep transparency (a larger ProRes 4444 file instead of a normal video)
    </label>}
    <div className="feed-record-row">
      <button type="button" className={recording ? 'feed-recording' : undefined} onClick={toggle}>{recording ? 'Stop recording' : 'Start recording'}</button>
      {recording && <span aria-live="polite">{clock(recording.seconds)}</span>}
    </div>
    {recording?.error && <p role="alert" className="ui-error">{recording.error}</p>}
    {recording && <small>{recording.path}</small>}
    {!recording && saved && <small>{saved}</small>}
    <small>Records the picture only, without sound. A recording that is cut short by a crash can still be played.</small>
  </fieldset>;
}
