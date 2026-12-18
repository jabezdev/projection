import { useState } from 'react';
import { invoke } from '../../../api/tauri';
import { Icon } from '../../../ui/Icons';
import Popover from '../../../ui/Popover';
import { useSyncStatus } from '../../../screens/settings/sync/useSyncStatus';
import { stamp, syncLabel } from './syncLabel';
import { t } from '../../../i18n';

export default function SyncButton({ onSettings }: { onSettings: () => void }) {
  const [status, reload] = useSyncStatus();
  const [busy, setBusy] = useState(false);
  const sync = syncLabel(status);
  const rows: [string, string | number | undefined][] = status?.paired ? [
    [t("Last synced"), stamp(status.lastSyncedMs)],
    [t("Not sent yet"), status.pending],
    [t("Sending"), status.uploads || undefined],
    [t("Receiving"), status.downloads || undefined],
    [t("Conflicts"), status.conflicts || undefined],
    [t("This computer"), status.deviceName],
  ] : [];
  const syncNow = async () => { setBusy(true); try { await invoke('sync_now'); await reload(); } catch { await reload(); } finally { setBusy(false); } };

  return <Popover label={t("Sync: {text}", { text: sync.text })} className={`header-status is-${sync.tone}`} trigger={<Icon name={sync.icon}/>} panelClass="status-popover" align="right">
    {close => <>
      <header className={`is-${sync.tone}`}><Icon name={sync.icon}/><strong>{sync.text}</strong></header>
      <p>{sync.detail}</p>
      {rows.some(([, value]) => value !== undefined) && <dl>{rows.filter(([, value]) => value !== undefined).map(([name, value]) => <div key={name}><dt>{name}</dt><dd>{value}</dd></div>)}</dl>}
      <div className="status-actions">
        {status?.paired && <button disabled={busy || status.offline} onClick={() => void syncNow()}>{busy ? t("Syncing…") : t("Sync now")}</button>}
        <button onClick={() => { close(); onSettings(); }}>{status?.paired ? t("Sync settings") : t("Set up sync")}</button>
      </div>
    </>}
  </Popover>;
}
