import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import UpdateSettings from './UpdateSettings';
import PlaybackSettings from './PlaybackSettings';
import VideoDecodingSettings from './VideoDecodingSettings';
import CaptureMethodSettings from './CaptureMethodSettings';
import DataFolderSettings from './DataFolderSettings';
import RestoreBackup from './RestoreBackup';

type AppInfo = { version: string; data_dir: string; last_backup_ms: number | null };

export default function SystemSettings({ onError }: { onError: (message: string) => void }) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => { void invoke<AppInfo>('get_app_info').then(setInfo).catch(e => onError(String(e))); }, [onError]);
  const exportBackup = async () => {
    setBusy(true); setStatus('');
    try { const path = await invoke<string | null>('export_backup'); if (path) setStatus(`Backup saved to ${path}`); }
    catch (e) { onError(String(e)); }
    finally { setBusy(false); }
  };
  return <>
    <fieldset><legend>About</legend><small>PALTO {info?.version}</small><small>Data folder: {info?.data_dir}</small></fieldset>
    <fieldset><legend>Backups</legend>
      <button disabled={busy} onClick={() => void exportBackup()}>{busy ? 'Exporting…' : 'Export backup…'}</button>
      <RestoreBackup onError={onError}/>
      <button onClick={() => void invoke('open_backups_folder').catch(e => onError(String(e)))}>Open backups folder</button>
      <small>{status || `A backup holds the library, services and settings, plus a list of the media files they use (not the files themselves). One is also made automatically each week${info?.last_backup_ms ? `; the last was ${new Date(info.last_backup_ms).toLocaleString()}` : ''}.`}</small>
    </fieldset>
    <DataFolderSettings onError={onError}/>
    <UpdateSettings onError={onError}/>
    <PlaybackSettings onError={onError}/>
    <VideoDecodingSettings onError={onError}/>
    <CaptureMethodSettings onError={onError}/>
    <fieldset><legend>Troubleshooting</legend>
      <button onClick={() => void invoke('open_logs_folder').catch(e => onError(String(e)))}>Open logs folder</button>
      <small>The log files show what happened if something goes wrong during a service.</small>
    </fieldset>
  </>;
}
