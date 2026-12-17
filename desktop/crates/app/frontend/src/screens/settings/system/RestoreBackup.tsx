import { useState } from 'react';
import { isTauri } from '../../../api/tauri';
import ResultDialog from '../../../data/ResultDialog';
import { cancelBackupRestore, count, finishBackupRestore, stageBackupRestore, type StagedRestore } from '../../../data/api';

export default function RestoreBackup({ onError }: { onError: (message: string) => void }) {
  const [staged, setStaged] = useState<StagedRestore | null>(null);
  const [busy, setBusy] = useState(false);
  const choose = async () => {
    setBusy(true);
    try { setStaged(await stageBackupRestore()); } catch (e) { onError(String(e)); } finally { setBusy(false); }
  };
  const close = () => { if (staged) void cancelBackupRestore(); setStaged(null); };
  const restore = async () => {
    setBusy(true);
    try { await finishBackupRestore(); } catch (e) { onError(String(e)); setBusy(false); }
  };
  return <>
    <button disabled={busy || !isTauri()} onClick={() => void choose()}>{busy && !staged ? 'Checking…' : 'Restore backup…'}</button>
    {staged && <ResultDialog title="Restore this backup?" onClose={close} closeLabel="Cancel"
      lead={`The backup was made ${staged.created}${staged.version ? ` by PALTO ${staged.version}` : ''}. PALTO will restart and replace your library, services and settings with it. Your current library is kept in the backups folder first, so nothing is lost.`}
      groups={staged.missing_media ? [{ heading: 'Media files', items: [`${count(staged.missing_media, 'file')} could not be found when the backup was made. Backups hold the list of media, not the files: after restoring, use Library, Missing, Find them in a folder.`] }] : []}>
      <button className="primary-action" disabled={busy} onClick={() => void restore()}>{busy ? 'Restarting…' : 'Restart and restore'}</button>
    </ResultDialog>}
  </>;
}
