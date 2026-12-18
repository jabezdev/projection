import { useEffect, useState } from 'react';
import type { AudioDeviceInfo } from '../../../api/audio';
import {
  chooseRecordingsFolder,
  deleteRecording,
  formatBytes,
  formatRecordingClock,
  getRecordingConfig,
  listRecordings,
  openRecordingsFolder,
  RECORDING_CHANGED_EVENT,
  setRecordingConfig,
  type RecordingConfig,
  type RecordingEntry,
} from '../../../api/recording';

type Props = { inputs: AudioDeviceInfo[]; onError: (message: string) => void };

const DEFAULT_CONFIG: RecordingConfig = {
  source: { kind: 'input', device: null },
  folder: null,
  auto_markers: true,
};

export default function RecordingSettings({ inputs, onError }: Props) {
  const [config, setConfig] = useState<RecordingConfig>(DEFAULT_CONFIG);
  const [entries, setEntries] = useState<RecordingEntry[]>([]);
  const [expanded, setExpanded] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const sync = () => {
      void Promise.all([getRecordingConfig(), listRecordings()])
        .then(([cfg, list]) => {
          if (cancelled) return;
          if (cfg) setConfig(cfg);
          if (list) setEntries(list);
        })
        .catch(e => {
          if (!cancelled) onError(String(e));
        });
    };
    sync();
    window.addEventListener(RECORDING_CHANGED_EVENT, sync);
    return () => {
      cancelled = true;
      window.removeEventListener(RECORDING_CHANGED_EVENT, sync);
    };
  }, [onError]);

  const saveConfig = async (next: RecordingConfig) => {
    setConfig(next);
    try {
      await setRecordingConfig(next);
    } catch (e) {
      onError(String(e));
    }
  };

  const pickFolder = async () => {
    try {
      const folder = await chooseRecordingsFolder();
      if (folder) {
        setConfig(old => ({ ...old, folder }));
        const list = await listRecordings();
        setEntries(list ?? []);
      }
    } catch (e) {
      onError(String(e));
    }
  };

  const remove = async (fileName: string) => {
    try {
      await deleteRecording(fileName);
      setEntries(old => old.filter(e => e.file_name !== fileName));
    } catch (e) {
      onError(String(e));
    }
  };

  const selectedInput = config.source.kind === 'input' ? config.source.device : null;
  const sourceValue = config.source.kind === 'program' ? '__program__' : (selectedInput ?? '');
  const missingInput = Boolean(selectedInput && !inputs.some(d => d.name === selectedInput));

  return <fieldset>
    <legend>Sermon and service recording</legend>
    <small>Records crash-safe 16-bit WAV audio with periodic header checkpoints and timestamped markers. Start or pause recording from the Rec button in the Audio panel.</small>
    <label>
      Recording source
      <select value={sourceValue} onChange={e => {
        const val = e.target.value;
        const source = val === '__program__'
          ? { kind: 'program' as const }
          : { kind: 'input' as const, device: val || null };
        void saveConfig({ ...config, source });
      }}>
        <option value="">Default audio input (microphone or mixer)</option>
        {missingInput && config.source.kind === 'input' && config.source.device && <option value={config.source.device}>{config.source.device} (disconnected)</option>}
        {inputs.map(d => <option key={d.name} value={d.name}>{d.name}{d.is_default ? ' (default)' : ''} ({d.channels} ch)</option>)}
        <option value="__program__">PALTO program audio (video and music mix)</option>
      </select>
    </label>
    <label className="setting-check">
      <input type="checkbox" checked={config.auto_markers} onChange={e => void saveConfig({ ...config, auto_markers: e.target.checked })}/>
      Automatically mark service item changes while recording
    </label>
    <div className="recording-folder-row">
      <small title={config.folder ?? ''}>Folder: {config.folder || 'Default data folder'}</small>
      <div className="audio-playlist-actions">
        <button type="button" onClick={() => void pickFolder()}>Choose folder…</button>
        <button type="button" onClick={() => void openRecordingsFolder().catch(e => onError(String(e)))}>Open folder</button>
      </div>
    </div>
    {entries.length > 0 ? <ul className="audio-playlist-list">
      {entries.map(entry => <li key={entry.file_name} className="recording-entry">
        <div className="recording-entry-head">
          <div>
            <strong>{entry.file_name}</strong>
            <small className="tabular">{formatRecordingClock(entry.duration_ms)}, {formatBytes(entry.bytes)}{entry.markers.length ? `, ${entry.markers.length} markers` : ''}</small>
          </div>
          <div className="audio-playlist-actions">
            {entry.markers.length > 0 && <button type="button" onClick={() => setExpanded(expanded === entry.file_name ? null : entry.file_name)}>{expanded === entry.file_name ? 'Hide' : 'Markers'}</button>}
            <button type="button" onClick={() => void remove(entry.file_name)}>Delete</button>
          </div>
        </div>
        {expanded === entry.file_name && <ul className="recording-marker-list tabular">
          {entry.markers.map((m, i) => <li key={`${m.at_ms}-${i}`}><span>{formatRecordingClock(m.at_ms)}</span><span>{m.label}</span></li>)}
        </ul>}
      </li>)}
    </ul> : <small>No recordings saved in this folder yet.</small>}
  </fieldset>;
}
