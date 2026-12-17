import { useCallback, useEffect, useState } from 'react';
import { isTauri } from '../../../api/tauri';
import ResultDialog from '../../../data/ResultDialog';
import { changeDataFolder, count, getDataFolder, megabytes, openDataFolder, restartApp, type DataFolder, type DataMoved } from '../../../data/api';

const why = {
  portable: 'This is a portable copy: everything stays in the PALTO-data folder next to the program, so the whole folder can be moved or copied to a USB stick.',
  environment: 'The folder is set by the PALTO_DATA_DIR environment variable on this computer.',
  chosen: 'You chose this folder. The default folder is only used to remember the choice.',
  default: 'This is the default folder for this Windows user.',
};

export default function DataFolderSettings({ onError }: { onError: (message: string) => void }) {
  const [folder, setFolder] = useState<DataFolder | null>(null);
  const [moved, setMoved] = useState<DataMoved | null>(null);
  const [busy, setBusy] = useState(false);
  const load = useCallback(() => void getDataFolder().then(setFolder).catch(e => onError(String(e))), [onError]);
  useEffect(() => { if (isTauri()) load(); }, [load]);
  if (!folder) return null;
  const change = async () => {
    setBusy(true);
    try { setMoved(await changeDataFolder()); } catch (e) { onError(String(e)); } finally { setBusy(false); }
  };
  const locked = folder.source === 'portable' || folder.source === 'environment';
  return <fieldset><legend>Data folder</legend>
    <small>{folder.dir}</small>
    <button disabled={busy || locked} onClick={() => void change()}>{busy ? 'Copying…' : 'Change folder…'}</button>
    <button onClick={() => void openDataFolder().catch(e => onError(String(e)))}>Open data folder</button>
    <small>{why[folder.source]} Songs, services, media, Bibles, backups and settings live here. Choosing another folder copies everything there; the old folder is left as it was.</small>
    {moved && <ResultDialog title="Data copied" onClose={() => setMoved(null)} closeLabel="Later"
      lead={`Copied ${count(moved.files, 'file')} (${megabytes(moved.bytes)}) to ${moved.to}. Restart PALTO to start using the new folder. Do not make changes until then: they would stay in the old folder.`}
      groups={[{ heading: 'Old folder', items: [`${moved.from} was not touched. Delete it yourself once you have checked that everything is in the new folder.`] }]}>
      <button className="primary-action" onClick={() => void restartApp().catch(e => { onError(String(e)); setMoved(null); })}>Restart now</button>
    </ResultDialog>}
  </fieldset>;
}
