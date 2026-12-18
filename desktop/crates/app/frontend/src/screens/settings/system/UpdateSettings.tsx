import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from '../../../api/tauri';
import { t, locale } from '../../../i18n';

export type UpdateState =
  | { state: 'idle' } | { state: 'checking' } | { state: 'up_to_date'; checked_ms: number }
  | { state: 'downloading'; version: string; received: number; total: number | null }
  | { state: 'ready'; version: string; notes: string } | { state: 'failed'; message: string } | { state: 'unsupported' };
type UpdateStatus = UpdateState & { current_version: string; earlier: string[]; can_install: boolean };

const mb = (bytes: number) => `${(bytes / 2 ** 20).toFixed(0)} MB`;

export default function UpdateSettings({ onError }: { onError: (message: string) => void }) {
  const [status, setStatus] = useState<UpdateStatus | null>(null);
  const [earlier, setEarlier] = useState('');
  const load = useCallback(() => void invoke<UpdateStatus>('get_update_status').then(setStatus).catch(e => onError(String(e))), [onError]);
  useEffect(() => {
    load();
    const timer = window.setInterval(load, 2000);
    let unlisten: (() => void) | undefined;
    void listen('update:state', load).then(u => { unlisten = u; });
    return () => { window.clearInterval(timer); unlisten?.(); };
  }, [load]);
  if (!status) return null;
  const busy = status.state === 'checking' || status.state === 'downloading';
  const line = {
    idle: t("PALTO checks for updates a few minutes after it starts and every few hours."),
    checking: t("Checking…"),
    up_to_date: status.state === 'up_to_date' ? t("Up to date (checked {time}).", { time: new Date(status.checked_ms).toLocaleTimeString(locale()) }) : '',
    downloading: status.state === 'downloading' ? (status.total ? t("Downloading {version}… {received} of {total}", { version: status.version, received: mb(status.received), total: mb(status.total) }) : t("Downloading {version}… {received}", { version: status.version, received: mb(status.received) })) : '',
    ready: status.state === 'ready' ? t("PALTO {version} is ready to install.", { version: status.version }) : '',
    failed: status.state === 'failed' ? t("The last check failed: {message}", { message: status.message }) : '',
    unsupported: t("Updates are published for the Windows version only."),
  }[status.state];
  const choice = earlier || status.earlier[0] || '';
  return <fieldset><legend>{t("Updates")}</legend>
    <small>{t("Installed: PALTO {current_version}", { current_version: status.current_version })}</small>
    <small>{line}</small>
    {status.state === 'ready' && <>
      {status.notes && <pre className="update-notes">{status.notes}</pre>}
      <button className="primary-action" disabled={!status.can_install} onClick={() => void invoke('install_update').catch(e => onError(String(e)))}>{t("Install and restart")}</button>
      {!status.can_install && <small>{t("Hide the outputs first: updates never install during a service.")}</small>}
    </>}
    {status.state !== 'unsupported' && status.state !== 'ready' && <button disabled={busy} onClick={() => void invoke('check_for_update').then(load).catch(e => onError(String(e)))}>{t("Check for updates")}</button>}
    {status.earlier.length > 0 && <>
      <label>{t("Earlier version")}<select aria-label={t("Earlier version")} value={choice} onChange={e => setEarlier(e.target.value)}>{status.earlier.map(v => <option key={v} value={v}>{t("PALTO {v}", { v })}</option>)}</select></label>
      <button disabled={!status.can_install} onClick={() => void invoke('reinstall_version', { version: choice }).catch(e => onError(String(e)))}>{t("Reinstall PALTO {choice}", { choice })}</button>
      <small>{t("Goes back to an earlier version if an update causes trouble. The installer asks before replacing the newer version.")}</small>
    </>}
  </fieldset>;
}
