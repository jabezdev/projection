import { useMemo, useState } from 'react';
import { Icon } from '../../ui/Icons';
import { invoke } from '../../api/tauri';
import { useActionCatalog, type InputBindings } from '../../api/input';
import type { MediaFile, Song } from '../../api/models';
import { fileName, searchLibrary, type SearchResult } from '../../library/search';
import { allActions, searchActions, type ActionResult } from '../../library/actionSearch';
import Modal from '../../ui/modal/Modal';

type Result = SearchResult | ActionResult;
type Props = { songs: Song[]; media: MediaFile[]; canAdd: boolean; bindings: InputBindings | null; onAdd: (result: SearchResult) => Promise<void>; onClose: () => void };

const keyOf = (result: Result) => result.kind === 'song' ? `song-${result.song.id}` : result.kind === 'media' ? `media-${result.media.id}` : `action-${result.label}`;

export default function QuickSearch({ songs, media, canAdd, bindings, onAdd, onClose }: Props) {
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const catalog = useActionCatalog();
  const commandsOnly = query.startsWith('>');
  const results = useMemo<Result[]>(() => commandsOnly
    ? (query.slice(1).trim() ? searchActions(query.slice(1), catalog, bindings, 30) : allActions(catalog, bindings))
    : [...searchLibrary(query, songs, media), ...searchActions(query, catalog, bindings)], [query, commandsOnly, songs, media, catalog, bindings]);
  const choose = async (result: Result | undefined) => {
    if (!result || busy) return;
    setBusy(true); setError('');
    try {
      if (result.kind === 'action') await invoke('run_action', { action: result.action, source: 'command palette' });
      else if (!canAdd) throw new Error('Select a service first, then add the song or file to it.');
      else await onAdd(result);
      onClose();
    } catch (e) { setError(e instanceof Error ? e.message : String(e)); } finally { setBusy(false); }
  };
  return <Modal onDismiss={onClose}><section className="quick-search" role="dialog" aria-modal="true" aria-label="Quick search" onKeyDown={e => {
    if (e.key === 'ArrowDown') { e.preventDefault(); setActive(i => Math.min(results.length - 1, i + 1)); }
    if (e.key === 'ArrowUp') { e.preventDefault(); setActive(i => Math.max(0, i - 1)); }
    if (e.key === 'Enter') { e.preventDefault(); void choose(results[active]); }
  }}>
    <input autoFocus aria-label="Search songs, media and commands" placeholder="Find a song or media file, or type > for commands…" value={query} onChange={e => { setQuery(e.target.value); setActive(0); }}/>
    {error && <p className="ui-error" role="alert">{error}</p>}
    <ul role="listbox" aria-label="Results">{results.map((result, index) => {
      const title = result.kind === 'song' ? result.song.title : result.kind === 'media' ? result.media.title : result.label;
      const detail = result.kind === 'song' ? 'Song' : result.kind === 'media' ? `${result.media.kind}: ${fileName(result.media.path ?? '')}` : result.detail;
      const icon = result.kind === 'song' ? 'library' : result.kind === 'action' ? 'play' : result.media.kind === 'image' || result.media.kind === 'presentation' ? 'logo' : result.media.kind;
      return <li key={keyOf(result)} role="option" aria-selected={index === active} className={index === active ? 'is-active' : ''} onMouseEnter={() => setActive(index)} onClick={() => void choose(result)}>
        <Icon name={icon}/><span>{title}<small>{detail}</small></span>
      </li>;
    })}</ul>
    {!results.length && <p className="empty-panel">{query ? 'Nothing matches.' : 'The library is empty.'}</p>}
    <footer className="shortcut-hints"><span><kbd>↑</kbd><kbd>↓</kbd> choose</span><span><kbd>Enter</kbd> add or run</span><span><kbd>&gt;</kbd> commands only</span><span><kbd>Esc</kbd> close</span></footer>
  </section></Modal>;
}
