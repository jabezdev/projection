import { useEffect, useMemo, useState } from 'react';
import { invoke, isTauri, listen } from '../../api/tauri';
import type { BibleCatalogueItem, BibleInfo } from '../../api/models';
import { Icon } from '../../ui/Icons';

type Progress = { id: string; received: number; total?: number | null };

export default function BibleCatalogue({ revision, onInstalled }: { revision: number; onInstalled: (info: BibleInfo) => void }) {
  const [items, setItems] = useState<BibleCatalogueItem[]>([]);
  const [search, setSearch] = useState('');
  const [lang, setLang] = useState('');
  const [downloading, setDownloading] = useState<string | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    let disposed = false;
    void invoke<BibleCatalogueItem[]>('list_bible_catalogue')
      .then(list => { if (!disposed) setItems(list ?? []); })
      .catch(() => {});
    return () => { disposed = true; };
  }, [revision]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listen<Progress>('bible:download-progress', e => setProgress(e.payload)).then(fn => { unlisten = fn; });
    return () => { unlisten?.(); };
  }, []);

  const languages = useMemo(() => {
    const map = new Map<string, string>();
    for (const item of items) map.set(item.language, item.languageName);
    return [...map.entries()].sort((a, b) => a[1].localeCompare(b[1]));
  }, [items]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return items.filter(item => {
      if (lang && item.language !== lang) return false;
      if (!q) return true;
      return `${item.abbreviation} ${item.name} ${item.languageName} ${item.language}`.toLowerCase().includes(q);
    });
  }, [items, search, lang]);

  async function install(item: BibleCatalogueItem) {
    setDownloading(item.id);
    setProgress(null);
    setError('');
    try {
      const info = await invoke<BibleInfo>('download_bible', { id: item.id });
      onInstalled(info);
    } catch (e) {
      setError(String(e));
    } finally {
      setDownloading(null);
      setProgress(null);
    }
  }

  return <section className="bible-catalogue" aria-label="Download free Bibles">
    <h3>Download free Bibles</h3>
    <p className="field-hint">Public-domain and open-licensed translations saved offline to this computer. Copyright notices are shown before download.</p>
    <div className="bible-catalogue-bar">
      <input type="search" aria-label="Filter catalogue" placeholder="Search translation or language…" value={search} onChange={e => setSearch(e.target.value)}/>
      <select aria-label="Filter by language" value={lang} onChange={e => setLang(e.target.value)}>
        <option value="">All languages</option>
        {languages.map(([code, label]) => <option key={code} value={code}>{label}</option>)}
      </select>
    </div>
    {error && <p role="status" className="passage-warning">{error}</p>}
    <ul className="bible-catalogue-list">{filtered.map(item => {
      const active = downloading === item.id;
      const pct = active && progress?.id === item.id && progress.total ? Math.min(100, Math.round(progress.received * 100 / progress.total)) : null;
      return <li key={item.id}>
        <div className="bible-catalogue-meta">
          <strong>{item.abbreviation}</strong>
          <span>{item.name}</span>
          <small className="metadata-row"><span>{item.languageName}</span><span>{item.license}</span><span>~{Math.max(1, Math.round(item.sizeKb / 100) / 10)} MB</span></small>
        </div>
        <p className="bible-catalogue-copy">{item.copyright}</p>
        <div className="bible-catalogue-action">
          {item.installed ? <span className="field-hint">Installed</span>
            : <button type="button" disabled={!!downloading || !isTauri()} title={isTauri() ? `Download ${item.name}` : 'Needs the desktop app'} onClick={() => void install(item)}>
              <Icon name="download"/>{active ? (pct != null ? `${pct}%` : 'Downloading…') : 'Download'}
            </button>}
        </div>
      </li>;
    })}</ul>
  </section>;
}
