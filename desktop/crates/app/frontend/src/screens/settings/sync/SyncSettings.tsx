import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import { useSyncStatus } from './useSyncStatus';
import type { Conflict, SyncStatus } from '../../../api/models';
import CompareDialog from './CompareDialog';
import { t, tp, locale } from '../../../i18n';

const STATES: Record<SyncStatus['state'], string> = { off: t("Not connected"), idle: t("Up to date"), syncing: t("Syncing…"), offline: t("Offline"), error: t("Needs attention") };

const when = (ms?: number) => ms ? new Date(ms).toLocaleString(locale(), { weekday: 'short', hour: 'numeric', minute: '2-digit' }) : 'never';

export default function SyncSettings() {
  const [status, load] = useSyncStatus();
  const [conflicts, setConflicts] = useState<Conflict[]>([]);
  const [comparing, setComparing] = useState<Conflict | null>(null);
  const [address, setAddress] = useState('');
  const [code, setCode] = useState('');
  const [name, setName] = useState(t("Projection computer"));
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const loadConflicts = useCallback(() => invoke<Conflict[]>('list_sync_conflicts').then(setConflicts, () => {}), []);
  useEffect(() => { void loadConflicts(); }, [loadConflicts, status?.conflicts]);
  const run = async (command: string, args?: Record<string, unknown>) => {
    setError(''); setBusy(true);
    try { await invoke(command, args); await load(); await loadConflicts(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  if (!status) return <div className="settings-fields"><p>{t("Loading…")}</p></div>;

  if (!status.paired) return <div className="settings-fields sync-settings">
    {error && <p role="alert" className="ui-error">{error}</p>}
    <fieldset><legend>{t("Connect to the team library")}</legend>
      <small>{t("Songs, services and templates are shared with the team's web library. PALTO keeps its own copy, so a service never waits on the internet.")}</small>
      <label>{t("Team address")}<input placeholder={t("happy-cat-123.convex.cloud")} value={address} onChange={e => setAddress(e.target.value)}/></label>
      <label>{t("Pairing code")}<input placeholder={t("ABCD-EFGH")} value={code} onChange={e => setCode(e.target.value.toUpperCase())}/></label>
      <label>{t("This computer's name")}<input value={name} onChange={e => setName(e.target.value)}/></label>
      <button className="primary-action" disabled={busy || !address.trim() || !code.trim()} onClick={() => void run('pair_sync', { deployment: address, code, deviceName: name })}>{t("Connect")}</button>
      <small>{t("An admin or operator gets the address and a code from the web library: Team → Projection computers.")}</small>
    </fieldset>
  </div>;

  return <div className="settings-fields sync-settings">
    {error && <p role="alert" className="ui-error">{error}</p>}
    <fieldset><legend>{t("Team library")}</legend>
      <div className={`sync-state is-${status.state}`}><strong>{STATES[status.state]}</strong><small>{t("Last synced {v}", { v: when(status.lastSyncedMs) })}</small></div>
      {status.error && <small className="sync-error">{status.error}</small>}
      <small>{status.pending ? tp(status.pending, "{n} change waiting to go up.", "{n} changes waiting to go up.") : t("Every change here is in the team library.")}
        {status.uploads ? ' ' + tp(status.uploads, "{n} media file to upload.", "{n} media files to upload.") : ''}{status.downloads ? t(" {downloads} to download.", { downloads: status.downloads }) : ''}</small>
      {status.liveService && <small>{t("This computer is running a service live, so the team can't edit it until it ends.")}</small>}
      <div className="sync-actions">
        <button disabled={busy || status.offline} onClick={() => void run('sync_now')}>{t("Sync now")}</button>
        <label className="setting-check"><input type="checkbox" checked={status.offline} onChange={e => void run('set_sync_offline', { offline: e.target.checked })}/>{t("Work offline")}</label>
      </div>
      <small>{t("Media files up to 100 MB are shared. Uploads pause while a video or song plays.")}</small>
    </fieldset>
    <fieldset><legend>{t("Needs attention")} {conflicts.length ? `(${conflicts.length})` : ''}</legend>
      {!conflicts.length && <small>{t("Nothing. When something is changed here and online at the same time, it shows up here and the service carries on.")}</small>}
      <ul className="sync-conflicts">{conflicts.map(c => <li key={c.id}>
        <span><strong>{c.title}</strong><small>{c.label}</small></span>
        <button onClick={() => setComparing(c)}>{t("Compare…")}</button>
      </li>)}</ul>
    </fieldset>
    <fieldset><legend>{t("This computer")}</legend>
      <small className="metadata-row"><span>{status.deviceName}</span><span>{status.deployment}</span></small>
      <button className="danger-action" disabled={busy} onClick={() => void run('unpair_sync')}>{t("Disconnect")}</button>
      <small>{t("Everything stays on this computer. To stop it for good, also remove it on the web: Team → Projection computers.")}</small>
    </fieldset>
    {comparing && <CompareDialog conflict={comparing} onClose={() => setComparing(null)} onKeep={mine => { setComparing(null); void run('resolve_sync_conflict', { conflictId: comparing.id, keepMine: mine }); }}/>}
  </div>;
}
