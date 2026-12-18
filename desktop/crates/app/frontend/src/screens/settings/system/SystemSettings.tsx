import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import UpdateSettings from './UpdateSettings';
import PlaybackSettings from './PlaybackSettings';
import VideoDecodingSettings from './VideoDecodingSettings';
import CaptureMethodSettings from './CaptureMethodSettings';
import { t, locale } from '../../../i18n';

type AppInfo = { version: string; data_dir: string; last_backup_ms: number | null };

export default function SystemSettings({ onError }: { onError: (message: string) => void }) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => { void invoke<AppInfo>('get_app_info').then(setInfo).catch(e => onError(String(e))); }, [onError]);
  const exportBackup = async () => {
    setBusy(true); setStatus('');
    try { const path = await invoke<string | null>('export_backup'); if (path) setStatus(t("Backup saved to {path}", { path })); }
    catch (e) { onError(String(e)); }
    finally { setBusy(false); }
  };
  return <>
    <fieldset><legend>{t("About")}</legend><small>{t("PALTO {version}", { version: info?.version })}</small><small>{t("Data folder: {data_dir}", { data_dir: info?.data_dir })}</small></fieldset>
    <fieldset><legend>{t("Backups")}</legend>
      <button disabled={busy} onClick={() => void exportBackup()}>{busy ? t("Exporting…") : t("Export backup…")}</button>
      <button onClick={() => void invoke('open_backups_folder').catch(e => onError(String(e)))}>{t("Open backups folder")}</button>
      <small>{status || (info?.last_backup_ms ? t("A backup holds the library, services and settings, plus a list of the media files they use (not the files themselves). One is also made automatically each week; the last was {when}.", { when: new Date(info.last_backup_ms).toLocaleString(locale()) }) : t("A backup holds the library, services and settings, plus a list of the media files they use (not the files themselves). One is also made automatically each week."))}</small>
    </fieldset>
    <UpdateSettings onError={onError}/>
    <PlaybackSettings onError={onError}/>
    <VideoDecodingSettings onError={onError}/>
    <CaptureMethodSettings onError={onError}/>
    <fieldset><legend>{t("Troubleshooting")}</legend>
      <button onClick={() => void invoke('open_logs_folder').catch(e => onError(String(e)))}>{t("Open logs folder")}</button>
      <small>{t("The log files show what happened if something goes wrong during a service.")}</small>
    </fieldset>
  </>;
}
