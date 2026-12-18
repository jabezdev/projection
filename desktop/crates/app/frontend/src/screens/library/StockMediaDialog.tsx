import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { MediaFile } from '../../api/models';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';

type Provider = 'openverse' | 'pexels' | 'pixabay';
type Kind = 'image' | 'video';
type StockKeys = { pexels: string; pixabay: string };
type StockItem = {
  id: string;
  provider: Provider;
  kind: Kind;
  title: string;
  author: string;
  license: string;
  width: number;
  height: number;
  durationSecs: number | null;
  thumbUrl: string;
  downloadUrl: string;
  extension: string;
};
type StockResult = { items: StockItem[]; hasMore: boolean };

const TOPICS = ['Worship', 'Sky', 'Mountains', 'Light', 'Water', 'Nature', 'Abstract', 'Cross'];

type Props = { onImported: (media: MediaFile) => Promise<void>; onClose: () => void };

export default function StockMediaDialog({ onImported, onClose }: Props) {
  const [provider, setProvider] = useState<Provider>('openverse');
  const [kind, setKind] = useState<Kind>('image');
  const [query, setQuery] = useState('');
  const [keys, setKeys] = useState<StockKeys>({ pexels: '', pixabay: '' });
  const [showKeys, setShowKeys] = useState(false);
  const [items, setItems] = useState<StockItem[]>([]);
  const [page, setPage] = useState(1);
  const [hasMore, setHasMore] = useState(false);
  const [searching, setSearching] = useState(false);
  const [importing, setImporting] = useState<string | null>(null);
  const [added, setAdded] = useState<Record<string, boolean>>({});
  const [error, setError] = useState('');

  useEffect(() => {
    void invoke<StockKeys>('get_stock_keys').then(setKeys).catch(() => {});
  }, []);

  const needsKey = (provider === 'pexels' && !keys.pexels.trim()) || (provider === 'pixabay' && !keys.pixabay.trim());

  async function runSearch(nextQuery: string, nextPage: number, nextProvider = provider, nextKind = kind) {
    const q = nextQuery.trim();
    if (!q) return;
    setSearching(true);
    setError('');
    try {
      const result = await invoke<StockResult>('search_stock_media', { provider: nextProvider, kind: nextKind, query: q, page: nextPage });
      setItems(prev => nextPage === 1 ? result.items : [...prev, ...result.items]);
      setPage(nextPage);
      setHasMore(result.hasMore);
      if (nextPage === 1 && !result.items.length) setError('No results found. Try a broader word.');
    } catch (e) {
      setError(String(e));
    } finally {
      setSearching(false);
    }
  }

  async function saveKeys() {
    setError('');
    try {
      const saved = await invoke<StockKeys>('set_stock_keys', { pexels: keys.pexels, pixabay: keys.pixabay });
      setKeys(saved);
      setShowKeys(false);
      if (query.trim()) void runSearch(query, 1);
    } catch (e) {
      setError(String(e));
    }
  }

  async function importItem(item: StockItem) {
    if (importing) return;
    setImporting(item.id);
    setError('');
    try {
      const media = await invoke<MediaFile>('import_stock_media', { item });
      setAdded(prev => ({ ...prev, [item.id]: true }));
      await onImported(media);
    } catch (e) {
      setError(String(e));
    } finally {
      setImporting(null);
    }
  }

  function pickProvider(next: Provider) {
    setProvider(next);
    const nextKind: Kind = next === 'openverse' ? 'image' : kind;
    setKind(nextKind);
    setItems([]);
    setHasMore(false);
    setError('');
    if ((next === 'pexels' && !keys.pexels.trim()) || (next === 'pixabay' && !keys.pixabay.trim())) {
      setShowKeys(true);
    } else if (query.trim()) {
      void runSearch(query, 1, next, nextKind);
    }
  }

  function pickKind(next: Kind) {
    setKind(next);
    setItems([]);
    setHasMore(false);
    if (query.trim() && !needsKey) void runSearch(query, 1, provider, next);
  }

  return <Modal onDismiss={() => { if (!importing) onClose(); }}>
    <section className="stock-modal" role="dialog" aria-modal="true" aria-label="Stock media">
      <header className="library-modal-head">
        <h2>Stock media</h2>
        <div className="seam-row stock-switch" role="group" aria-label="Stock source">
          <button type="button" aria-pressed={provider === 'openverse'} onClick={() => pickProvider('openverse')}>Openverse</button>
          <button type="button" aria-pressed={provider === 'pexels'} onClick={() => pickProvider('pexels')}>Pexels</button>
          <button type="button" aria-pressed={provider === 'pixabay'} onClick={() => pickProvider('pixabay')}>Pixabay</button>
        </div>
        <div className="seam-row stock-switch" role="group" aria-label="Media kind">
          <button type="button" aria-pressed={kind === 'image'} onClick={() => pickKind('image')}>Photos</button>
          <button type="button" disabled={provider === 'openverse'} aria-pressed={kind === 'video'} onClick={() => pickKind('video')}>Videos</button>
        </div>
        <span className="grow"/>
        <button type="button" aria-pressed={showKeys} onClick={() => setShowKeys(v => !v)}>API keys</button>
        <button type="button" className="icon-button" aria-label="Close stock media" disabled={!!importing} onClick={onClose}><Icon name="close"/></button>
      </header>
      <div className="stock-controls">
        <form className="stock-search-form" onSubmit={e => { e.preventDefault(); void runSearch(query, 1); }}>
          <div className="library-search-box"><Icon name="search"/><input autoFocus aria-label="Search stock media" placeholder="Search free photos and videos (e.g. sunrise, mountains, abstract)…" value={query} onChange={e => setQuery(e.target.value)}/></div>
          <button type="submit" className="primary-action" disabled={searching || !query.trim()}>{searching ? 'Searching…' : 'Search'}</button>
        </form>
        <div className="stock-topics">
          {TOPICS.map(topic => <button key={topic} type="button" onClick={() => { setQuery(topic); void runSearch(topic, 1); }}>{topic}</button>)}
        </div>
        <small className="field-hint">Files are downloaded into your local library so they always play offline during the service. Openverse searches free Creative Commons photos with no key; Pexels and Pixabay also include HD videos with a free API key.</small>
        {(showKeys || needsKey) && <div className="stock-keys">
          <label>Pexels API key<input value={keys.pexels} placeholder="Paste your free key from pexels.com/api" onChange={e => setKeys(k => ({ ...k, pexels: e.target.value }))}/></label>
          <label>Pixabay API key<input value={keys.pixabay} placeholder="Paste your free key from pixabay.com/api/docs" onChange={e => setKeys(k => ({ ...k, pixabay: e.target.value }))}/></label>
          <button type="button" className="primary-action" onClick={() => void saveKeys()}>Save keys</button>
        </div>}
      </div>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <div className="stock-results">
        {items.map(item => <article key={`${item.provider}-${item.id}`} className="stock-card">
          <div className="stock-thumb">
            <img src={item.thumbUrl} alt={item.title} loading="lazy"/>
            <span className="thumb-badge">{item.durationSecs ? `${item.durationSecs}s` : item.width && item.height ? `${item.width}x${item.height}` : item.kind}</span>
          </div>
          <div className="stock-meta">
            <strong title={item.title}>{item.title}</strong>
            <small>{item.author} ({item.license})</small>
          </div>
          <button type="button" className={added[item.id] ? '' : 'primary-action'} disabled={!!importing || added[item.id]} onClick={() => void importItem(item)}>
            {importing === item.id ? 'Downloading…' : added[item.id] ? 'In library' : 'Import'}
          </button>
        </article>)}
        {!items.length && !searching && !error && <p className="empty-panel">Pick a topic above or type a search word to browse free backgrounds.</p>}
        {hasMore && <div className="stock-more"><button type="button" disabled={searching} onClick={() => void runSearch(query, page + 1)}>{searching ? 'Loading…' : 'Load more'}</button></div>}
      </div>
    </section>
  </Modal>;
}
