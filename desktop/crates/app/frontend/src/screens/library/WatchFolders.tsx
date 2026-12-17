import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import Modal from '../../ui/modal/Modal';

export type WatchScan = { imported: number; folders: number; relinked: number; unreachable: string[] };
type Props = { onScanned: (scan: WatchScan) => Promise<void>; onClose: () => void };

export function scanNotice(scan: WatchScan): string {
  const parts = [];
  if (scan.imported) parts.push(`Added ${scan.imported} new file${scan.imported === 1 ? '' : 's'} from watched folders.`);
  if (scan.relinked) parts.push(`Found ${scan.relinked} missing file${scan.relinked === 1 ? '' : 's'} again.`);
  if (scan.unreachable.length) parts.push(`Not reachable: ${scan.unreachable.join(', ')}.`);
  return parts.join(' ');
}

export default function WatchFoldersDialog({ onScanned, onClose }: Props) {
  const [folders, setFolders] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => { void invoke<string[]>('get_watch_folders').then(setFolders).catch(e => setError(String(e))); }, []);
  async function run(work: () => Promise<void>) { setBusy(true); setError(''); try { await work(); } catch (e) { setError(String(e)); } finally { setBusy(false); } }
  const scan = () => run(async () => { await onScanned(await invoke<WatchScan>('scan_watch_folders')); });
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="compact-modal watch-folders" role="dialog" aria-modal="true" aria-label="Watched folders" aria-busy={busy}>
      <header>Watched folders<button type="button" className="icon-button" aria-label="Close" disabled={busy} onClick={onClose}>✕</button></header>
      <p className="field-hint">New images, videos and audio in these folders are copied into the library each time you open it, so a weekly notices folder fills the library on its own. A file is taken once, so deleting it from the library does not bring it back. Missing files are looked for here too.</p>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <ul className="watch-folder-list">
        {folders.map(folder => <li key={folder}><span title={folder}>{folder}</span><button type="button" disabled={busy} onClick={() => void run(async () => setFolders(await invoke<string[]>('remove_watch_folder', { folder })))}>Stop watching</button></li>)}
        {!folders.length && <li className="watch-folder-empty">No folders yet.</li>}
      </ul>
      <div className="modal-actions">
        <button type="button" disabled={busy} onClick={() => void run(async () => setFolders(await invoke<string[]>('add_watch_folder')))}>Add folder…</button>
        <button type="button" className="primary-action" disabled={busy || !folders.length} onClick={() => void scan()}>{busy ? 'Checking…' : 'Check now'}</button>
      </div>
    </section>
  </Modal>;
}
