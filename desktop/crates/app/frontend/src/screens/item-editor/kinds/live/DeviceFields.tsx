import type { CaptureKind, CaptureSource } from '../../../../api/models';
import { CAMERA_MODES } from '../../../../library/liveSources';
import { useSources } from './useSources';

type Props = { kind: 'camera' | 'ndi'; source: CaptureSource | null; onSource: (source: CaptureSource) => void };

const TEXT: Record<'camera' | 'ndi', { heading: string; empty: string; help: string }> = {
  camera: { heading: 'Cameras and capture cards', empty: 'No camera or capture card found. Plug it in and refresh the list.', help: 'A webcam, an HDMI or SDI capture card or a virtual camera. Another program that already uses the device may block it.' },
  ndi: { heading: 'NDI sources on this network', empty: 'No NDI source found. Check that the sending computer is on the same network, then refresh.', help: 'Needs the free NDI Tools from ndi.video on this computer.' },
};

export function DeviceFields({ kind, source, onSource }: Props) {
  const { sources, error, busy, refresh } = useSources(kind as CaptureKind);
  const text = TEXT[kind];
  const mode = source?.kind === 'camera' ? source.mode ?? '1280x720@30' : '1280x720@30';
  return <div className="capture-sources">
    <small>{text.heading}</small>
    {error && <p role="alert" className="ui-error">{error}</p>}
    {sources.map(s => <label key={s.id} className="setting-check"><input type="radio" name="live-source" checked={source?.id === s.id} onChange={() => onSource(kind === 'camera' ? { ...s, mode } : s)}/>{s.name}</label>)}
    {!busy && !error && !sources.length && <small>{text.empty}</small>}
    <div className="capture-pick"><button type="button" disabled={busy} onClick={refresh}>{busy ? 'Looking…' : 'Refresh list'}</button></div>
    {kind === 'camera' && source?.kind === 'camera' && <label>Picture size and speed<select aria-label="Picture size and speed" value={mode} onChange={e => onSource({ ...source, mode: e.target.value })}>
      {CAMERA_MODES.map(m => <option key={m} value={m}>{m.replace('x', ' × ').replace('@', ' at ')} frames per second</option>)}
    </select><small>The camera is asked for this and falls back to its own choice if it cannot. 720p at 30 is light enough for any computer.</small></label>}
    <small>{text.help}</small>
  </div>;
}
