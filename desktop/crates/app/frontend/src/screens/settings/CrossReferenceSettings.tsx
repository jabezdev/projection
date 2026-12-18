import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';
import { Icon } from '../../ui/Icons';

export default function CrossReferenceSettings({ onMessage }: { onMessage: (message: string) => void }) {
  const [installed, setInstalled] = useState(false);
  const [busy, setBusy] = useState(false);
  useEffect(() => { void invoke<boolean>('has_cross_references').then(setInstalled).catch(() => setInstalled(false)); }, []);
  async function add() {
    setBusy(true); onMessage('');
    try {
      if (await invoke<boolean>('import_cross_references')) { setInstalled(true); onMessage('Cross references added. They show under the verses in the Bible dialog.'); }
    } catch (e) { onMessage(String(e)); } finally { setBusy(false); }
  }
  async function remove() {
    try { await invoke('remove_cross_references'); setInstalled(false); } catch (e) { onMessage(String(e)); }
  }
  return <div className="bible-crossref-settings">
    <h3>Cross references</h3>
    <p className="field-hint">{installed ? 'Installed. The Bible dialog lists the best-voted links under the verses.' : 'Optional. Download cross_references.txt from openbible.info (free, CC BY) and import it here.'}</p>
    <div>
      {installed
        ? <button onClick={() => void remove()}><Icon name="trash"/>Remove cross references</button>
        : <button disabled={busy || !isTauri()} title={isTauri() ? undefined : 'Needs the desktop app'} onClick={() => void add()}><Icon name="import"/>{busy ? 'Importing…' : 'Import cross references…'}</button>}
    </div>
  </div>;
}
