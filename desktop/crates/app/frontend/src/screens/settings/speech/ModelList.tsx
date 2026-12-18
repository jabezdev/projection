import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from '../../../api/tauri';
import type { Download, SpeechModel } from '../../../api/speech';
import type { SectionProps } from './types';

export default function ModelList({ settings, change }: SectionProps) {
  const [models, setModels] = useState<SpeechModel[]>([]);
  const [progress, setProgress] = useState<Download | null>(null);
  const [error, setError] = useState('');
  const load = useCallback(() => void invoke<SpeechModel[]>('list_speech_models').then(setModels).catch(e => setError(String(e))), []);
  useEffect(() => {
    load();
    let cleanup: (() => void) | undefined;
    let disposed = false;
    void listen<Download>('speech:download', ({ payload }) => { setProgress(payload.done || payload.error ? null : payload); if (payload.done || payload.error) { if (payload.error) setError(payload.error); load(); } }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    return () => { disposed = true; cleanup?.(); };
  }, [load]);
  const download = (id: string) => { setError(''); setProgress({ id, received: 0, total: 0, done: false, error: null }); void invoke('download_speech_model', { id }).catch(() => {}); };
  return <div className="speech-models" aria-label="Speech models">
    {error && <p role="alert" className="ui-error">{error}</p>}
    {models.map(model => <div key={model.id} className="speech-model">
      <span>{model.label}<small>{model.megabytes} MB. {model.note}</small></span>
      {progress?.id === model.id
        ? <><progress aria-label={`Downloading ${model.label}`} max={progress.total || 1} value={progress.received}/><button onClick={() => void invoke('cancel_speech_download')}>Cancel</button></>
        : model.installed
          ? <button disabled={settings.serverModel === model.path} onClick={() => void change({ serverModel: model.path })}>{settings.serverModel === model.path ? 'In use' : 'Use'}</button>
          : <button disabled={!!progress} onClick={() => download(model.id)}>Download</button>}
    </div>)}
    <small>Models download only when you ask, from huggingface.co, and are loaded only while listening.</small>
  </div>;
}
