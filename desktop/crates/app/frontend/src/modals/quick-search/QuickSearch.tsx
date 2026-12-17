import { useMemo, useState } from 'react';
import { Icon } from '../../ui/Icons';
import type { MediaFile, Song } from '../../api/models';
import { fileName, searchLibrary, type SearchResult } from '../../library/search';
import Modal from '../../ui/modal/Modal';

export type AddMode = 'end' | 'live' | 'show';

export default function QuickSearch({ songs, media, canAdd, liveTitle, onAdd, onClose }: { songs: Song[]; media: MediaFile[]; canAdd: boolean; liveTitle?: string; onAdd: (result: SearchResult, mode: AddMode) => Promise<void>; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const results = useMemo(() => searchLibrary(query, songs, media), [query, songs, media]);
  const add = async (result: SearchResult | undefined, mode: AddMode = liveTitle ? 'live' : 'end') => {
    if (!result || busy) return;
    setBusy(true); setError('');
    try { await onAdd(result, mode); onClose(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  return <Modal onDismiss={onClose}><section className="quick-search" role="dialog" aria-modal="true" aria-label="Quick search" onKeyDown={e => {
    if (e.key === 'ArrowDown') { e.preventDefault(); setActive(i => Math.min(results.length - 1, i + 1)); }
    if (e.key === 'ArrowUp') { e.preventDefault(); setActive(i => Math.max(0, i - 1)); }
    if (e.key === 'Enter') { e.preventDefault(); void add(results[active], liveTitle && e.shiftKey ? 'show' : undefined); }
  }}>
    <input autoFocus aria-label="Search songs and media" placeholder={canAdd ? 'Find a song or media file to add…' : 'Select a service first'} value={query} onChange={e => { setQuery(e.target.value); setActive(0); }} disabled={!canAdd}/>
    {error && <p className="ui-error" role="alert">{error}</p>}
    <ul role="listbox" aria-label="Results">{results.map((result, index) => {
      const key = result.kind === 'song' ? `song-${result.song.id}` : `media-${result.media.id}`;
      const title = result.kind === 'song' ? result.song.title : result.media.title;
      const detail = result.kind === 'song' ? 'Song' : `${result.media.kind}: ${fileName(result.media.path ?? '')}`;
      return <li key={key} role="option" aria-selected={index === active} className={index === active ? 'is-active' : ''} onMouseEnter={() => setActive(index)} onClick={() => void add(result)}>
        <Icon name={result.kind === 'song' ? 'library' : result.media.kind === 'image' || result.media.kind === 'presentation' ? 'logo' : result.media.kind}/><span>{title}<small>{detail}</small></span>
      </li>;
    })}</ul>
    {!results.length && <p className="empty-panel">{query ? 'Nothing matches.' : 'The library is empty.'}</p>}
    <footer className="shortcut-hints"><span><kbd>↑</kbd><kbd>↓</kbd> choose</span>{liveTitle ? <><span><kbd>Enter</kbd> add after “{liveTitle}”</span><span><kbd>Shift</kbd><kbd>Enter</kbd> add it and show now</span></> : <span><kbd>Enter</kbd> add to the service</span>}<span><kbd>Esc</kbd> close</span></footer>
  </section></Modal>;
}
