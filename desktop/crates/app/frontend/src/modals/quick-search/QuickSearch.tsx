import { useMemo, useState } from 'react';
import { Icon } from '../../ui/Icons';
import type { MediaFile, Song } from '../../api/models';
import { fileName, searchLibrary, type SearchResult } from '../../library/search';
import Modal from '../../ui/modal/Modal';
import { t } from '../../i18n';

export default function QuickSearch({ songs, media, canAdd, onAdd, onClose }: { songs: Song[]; media: MediaFile[]; canAdd: boolean; onAdd: (result: SearchResult) => Promise<void>; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const results = useMemo(() => searchLibrary(query, songs, media), [query, songs, media]);
  const add = async (result: SearchResult | undefined) => {
    if (!result || busy) return;
    setBusy(true); setError('');
    try { await onAdd(result); onClose(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  return <Modal onDismiss={onClose}><section className="quick-search" role="dialog" aria-modal="true" aria-label={t("Quick search")} onKeyDown={e => {
    if (e.key === 'ArrowDown') { e.preventDefault(); setActive(i => Math.min(results.length - 1, i + 1)); }
    if (e.key === 'ArrowUp') { e.preventDefault(); setActive(i => Math.max(0, i - 1)); }
    if (e.key === 'Enter') { e.preventDefault(); void add(results[active]); }
  }}>
    <input autoFocus aria-label={t("Search songs and media")} placeholder={canAdd ? t("Find a song or media file to add…") : t("Select a service first")} value={query} onChange={e => { setQuery(e.target.value); setActive(0); }} disabled={!canAdd}/>
    {error && <p className="ui-error" role="alert">{error}</p>}
    <ul role="listbox" aria-label={t("Results")}>{results.map((result, index) => {
      const key = result.kind === 'song' ? `song-${result.song.id}` : `media-${result.media.id}`;
      const title = result.kind === 'song' ? result.song.title : result.media.title;
      const detail = result.kind === 'song' ? t("Song") : `${result.media.kind}: ${fileName(result.media.path ?? '')}`;
      return <li key={key} role="option" aria-selected={index === active} className={index === active ? 'is-active' : ''} onMouseEnter={() => setActive(index)} onClick={() => void add(result)}>
        <Icon name={result.kind === 'song' ? 'library' : result.media.kind === 'image' || result.media.kind === 'presentation' ? 'logo' : result.media.kind}/><span>{title}<small>{detail}</small></span>
      </li>;
    })}</ul>
    {!results.length && <p className="empty-panel">{query ? t("Nothing matches.") : t("The library is empty.")}</p>}
    <footer className="shortcut-hints"><span><kbd>↑</kbd><kbd>↓</kbd> {t("choose")}</span><span><kbd>{t("Enter")}</kbd> {t("add to the service")}</span><span><kbd>{t("Esc")}</kbd> {t("close")}</span></footer>
  </section></Modal>;
}
