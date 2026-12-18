import { useEffect, useMemo, useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';
import type { OnlineBible, OnlineBibleSettings, OnlineSourceKind } from '../../api/models';
import { Icon } from '../../ui/Icons';

export default function BibleOnline({ revision, onChanged }: { revision: number; onChanged: (message: string) => void }) {
  const [settings, setSettings] = useState<OnlineBibleSettings>({ hasEsvKey: false, hasApiBibleKey: false, enabled: [] });
  const [esvKey, setEsvKey] = useState('');
  const [apiBibleKey, setApiBibleKey] = useState('');
  const [source, setSource] = useState<OnlineSourceKind | null>(null);
  const [browsed, setBrowsed] = useState<OnlineBible[]>([]);
  const [filter, setFilter] = useState('');
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('');

  useEffect(() => {
    let disposed = false;
    void invoke<OnlineBibleSettings>('get_online_bible_settings')
      .then(s => { if (!disposed && s) setSettings(s); })
      .catch(() => {});
    return () => { disposed = true; };
  }, [revision]);

  const enabledIds = useMemo(() => new Set(settings.enabled.map(b => b.id)), [settings.enabled]);
  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return browsed.filter(b => !q || `${b.abbreviation} ${b.name} ${b.language}`.toLowerCase().includes(q)).slice(0, 60);
  }, [browsed, filter]);

  async function saveKeys(patch: { esvKey?: string; apiBibleKey?: string }) {
    setBusy(true); setStatus('');
    try {
      const next = await invoke<OnlineBibleSettings>('save_online_bible_keys', { esvKey: patch.esvKey ?? null, apiBibleKey: patch.apiBibleKey ?? null });
      setSettings(next);
      if (patch.esvKey !== undefined) setEsvKey('');
      if (patch.apiBibleKey !== undefined) setApiBibleKey('');
      setStatus('API key saved locally on this computer.');
    } catch (e) { setStatus(String(e)); } finally { setBusy(false); }
  }

  async function browse(target: OnlineSourceKind) {
    setBusy(true); setStatus(''); setSource(target); setFilter('');
    try {
      const list = await invoke<OnlineBible[]>('browse_online_bibles', { source: target });
      setBrowsed(list ?? []);
    } catch (e) {
      setBrowsed([]);
      setStatus(String(e));
    } finally { setBusy(false); }
  }

  async function enable(item: OnlineBible) {
    setBusy(true); setStatus('');
    try {
      await invoke('enable_online_bible', { bible: item });
      onChanged(`Enabled ${item.name} (${item.abbreviation}). Chapters cache locally for 28 days once opened.`);
    } catch (e) { setStatus(String(e)); } finally { setBusy(false); }
  }

  async function disable(id: string) {
    setBusy(true); setStatus('');
    try {
      await invoke('disable_online_bible', { id });
      onChanged('Removed online Bible.');
    } catch (e) { setStatus(String(e)); } finally { setBusy(false); }
  }

  async function clearCache() {
    setBusy(true); setStatus('');
    try {
      const n = await invoke<number>('clear_online_bible_cache');
      setStatus(n ? `Cleared ${n} cached online Bible file${n === 1 ? '' : 's'}.` : 'Online Bible cache is already empty.');
    } catch (e) { setStatus(String(e)); } finally { setBusy(false); }
  }

  const desktop = isTauri();
  return <section className="bible-online" aria-label="Online and licensed Bibles">
    <h3><Icon name="globe"/>Online Bible sources</h3>
    <p className="field-hint">Fetch chapters on demand from HelloAO (free, no key), Crossway ESV API, or API.Bible. Opened chapters cache locally for 28 days so Sunday services stay offline-safe. API keys stay on this computer and never sync.</p>
    <div className="bible-online-keys">
      <div className="bible-key-row">
        <label><Icon name="key"/>ESV API key {settings.hasEsvKey && <small>(saved)</small>}
          <input type="password" placeholder={settings.hasEsvKey ? 'Saved locally (enter a new key to replace)' : 'Paste Crossway ESV API token'} value={esvKey} onChange={e => setEsvKey(e.target.value)}/>
        </label>
        <button type="button" disabled={busy || !desktop || !esvKey.trim()} onClick={() => void saveKeys({ esvKey })}>Save</button>
        {settings.hasEsvKey && <button type="button" disabled={busy || !desktop} onClick={() => void saveKeys({ esvKey: '' })}>Clear</button>}
      </div>
      <div className="bible-key-row">
        <label><Icon name="key"/>API.Bible key {settings.hasApiBibleKey && <small>(saved)</small>}
          <input type="password" placeholder={settings.hasApiBibleKey ? 'Saved locally (enter a new key to replace)' : 'Paste church API.Bible key'} value={apiBibleKey} onChange={e => setApiBibleKey(e.target.value)}/>
        </label>
        <button type="button" disabled={busy || !desktop || !apiBibleKey.trim()} onClick={() => void saveKeys({ apiBibleKey })}>Save</button>
        {settings.hasApiBibleKey && <button type="button" disabled={busy || !desktop} onClick={() => void saveKeys({ apiBibleKey: '' })}>Clear</button>}
      </div>
    </div>
    <div className="bible-online-actions">
      <button type="button" disabled={busy || !desktop} onClick={() => void browse('hello_ao')}><Icon name="globe"/>Browse HelloAO (free)</button>
      <button type="button" disabled={busy || !desktop || !settings.hasEsvKey} onClick={() => void browse('esv')}>Enable ESV</button>
      <button type="button" disabled={busy || !desktop || !settings.hasApiBibleKey} onClick={() => void browse('api_bible')}>Browse API.Bible</button>
      <button type="button" disabled={busy || !desktop} onClick={() => void clearCache()}>Clear offline cache</button>
    </div>
    {source && <div className="bible-online-browser">
      <input type="search" aria-label="Filter online translations" placeholder="Filter online translations by name or language…" value={filter} onChange={e => setFilter(e.target.value)}/>
      {filtered.length > 0 && <ul className="bible-catalogue-list">{filtered.map(item => <li key={item.id}>
        <div className="bible-catalogue-meta">
          <strong>{item.abbreviation}</strong><span>{item.name}</span>
          <small className="metadata-row"><span>{item.language}</span><span>{item.licensed ? 'Licensed' : 'Open'}</span></small>
        </div>
        {item.copyright && <p className="bible-catalogue-copy">{item.copyright}</p>}
        <div className="bible-catalogue-action">
          {enabledIds.has(item.id)
            ? <button type="button" disabled={busy} onClick={() => void disable(item.id)}>Remove</button>
            : <button type="button" disabled={busy} onClick={() => void enable(item)}>Enable</button>}
        </div>
      </li>)}</ul>}
    </div>}
    {status && <p role="status" className="field-hint">{status}</p>}
    <div className="bible-licensed-note">
      <h4><Icon name="shield"/>Paid and licensed translations</h4>
      <p className="field-hint">To use licensed modern translations (such as NIV, ESV, NLT, NKJV, or CSB), connect your church key through ESV API or API.Bible above, or import an offline .palto-bible pack or licensed OSIS/USFM/Zefania file using Import a Bible. Services only store verse references and translation IDs; licensed Bible text never leaves this computer, and translation abbreviations stay visible on slides.</p>
    </div>
  </section>;
}
