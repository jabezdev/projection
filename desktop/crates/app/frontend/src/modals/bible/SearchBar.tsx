import { useState } from 'react';
import type { BibleHit, BibleInfo, BibleSearchResults, BibleSearchScope } from '../../api/models';
import { Icon } from '../../ui/Icons';

type Props = {
  query: string; onQuery: (query: string) => void; onClear: () => void;
  bibles: BibleInfo[]; translation: string; parallel: string; onVersion: (translation: string, parallel: string) => void;
  interpreted: string; results: BibleSearchResults | null; searching: boolean;
  scope: BibleSearchScope; onScope: (scope: BibleSearchScope) => void;
  allTranslations: boolean; onAllTranslations: (all: boolean) => void;
  currentBook: { index: number; name: string } | null;
  onHit: (hit: BibleHit, add: boolean) => void;
};

function Marked({ text, query }: { text: string; query: string }) {
  const words = query.replace(/["“”|]/g, ' ').split(/\s+/).filter(w => w.length > 1 && w !== 'OR' && !w.startsWith('-')).map(w => w.toLowerCase());
  return <>{text.split(/(\s+)/).map((part, i) => words.some(w => part.toLowerCase().replace(/[^\p{L}\p{N}']/gu, '').startsWith(w)) ? <mark key={i}>{part}</mark> : part)}</>;
}

function Versions({ bibles, translation, parallel, onVersion }: Pick<Props, 'bibles' | 'translation' | 'parallel' | 'onVersion'>) {
  const others = bibles.filter(b => b.id !== translation);
  const partner = others.find(b => b.id === parallel) ?? others[0];
  const primary = bibles.find(b => b.id === translation);
  return <div className="bible-versions" role="group" aria-label="Translation">
    {bibles.map(b => <button key={b.id} type="button" title={b.name} aria-pressed={b.id === translation && !parallel} onClick={() => onVersion(b.id, '')}>{b.abbreviation}</button>)}
    {primary && partner && <button type="button" title={`${primary.name} and ${partner.name} side by side`} aria-pressed={!!parallel} onClick={() => onVersion(translation, partner.id)}>{primary.abbreviation} + {partner.abbreviation}</button>}
    {parallel && others.length > 1 && <select aria-label="Second translation" value={parallel} onChange={e => onVersion(translation, e.target.value)}>
      {others.map(b => <option key={b.id} value={b.id}>{b.abbreviation}</option>)}
    </select>}
  </div>;
}

export default function SearchBar({
  query, onQuery, onClear, interpreted, results, searching, scope, onScope, allTranslations, onAllTranslations, currentBook, onHit, ...versions
}: Props) {
  const [hovered, setHovered] = useState(0);
  const hits = results?.hits ?? [];
  const active = hits[hovered] ?? hits[0] ?? null;
  const scopeKind = scope.kind;

  return <div className="bible-search">
    <div className="bible-search-box">
      <input autoFocus aria-label="Reference or words" placeholder='John 3:16, jn 3 16, "for god so loved", shepherd OR flock, -world' value={query} onChange={e => { setHovered(0); onQuery(e.target.value); }}/>
      <button type="button" className="icon-button" aria-label="Clear the search and the picked verses" title="Clear the search and the picked verses" onClick={onClear}><Icon name="close"/></button>
    </div>
    <Versions {...versions}/>
    {interpreted && <p className="bible-interpreted">Interpreted: <strong>{interpreted}</strong></p>}
    {searching && <div className="bible-hits" aria-live="polite">
      <div className="bible-search-filters" role="group" aria-label="Search scope">
        <button type="button" aria-pressed={scopeKind === 'all'} onClick={() => onScope({ kind: 'all' })}>All</button>
        <button type="button" aria-pressed={scopeKind === 'old_testament'} onClick={() => onScope({ kind: 'old_testament' })}>OT</button>
        <button type="button" aria-pressed={scopeKind === 'new_testament'} onClick={() => onScope({ kind: 'new_testament' })}>NT</button>
        {currentBook && <button type="button" aria-pressed={scopeKind === 'book'} onClick={() => onScope({ kind: 'book', book: currentBook.index })}>{currentBook.name}</button>}
        {versions.bibles.length > 1 && <button type="button" aria-pressed={allTranslations} onClick={() => onAllTranslations(!allTranslations)}>All Bibles</button>}
        {results && <span className="field-hint">{results.total === 0 ? 'No verses found' : `${results.total} found`}</span>}
      </div>
      {results === null ? <span className="field-hint">Searching…</span>
        : hits.length > 0 && <>
          <div className="bible-hit-list">
            {hits.slice(0, 18).map((hit, i) => <button key={`${hit.translation ?? ''}:${hit.reference}`} type="button" aria-pressed={active === hit}
              title={`${hit.text}\nCtrl+click adds it to the picks`} onMouseEnter={() => setHovered(i)} onFocus={() => setHovered(i)}
              onClick={e => onHit(hit, e.ctrlKey || e.metaKey || e.shiftKey)}>
              {hit.reference}{allTranslations && hit.abbreviation ? ` (${hit.abbreviation})` : ''}
            </button>)}
          </div>
          {active && <p className="bible-hit-text"><strong>{active.reference}{allTranslations && active.abbreviation ? ` (${active.abbreviation})` : ''}</strong> <Marked text={active.text} query={query}/></p>}
        </>}
    </div>}
  </div>;
}
