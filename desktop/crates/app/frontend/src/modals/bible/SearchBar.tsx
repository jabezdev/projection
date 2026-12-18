import type { BibleHit, BibleInfo } from '../../api/models';
import { Icon } from '../../ui/Icons';
import { t } from '../../i18n';

type Props = {
  query: string; onQuery: (query: string) => void; onClear: () => void;
  bibles: BibleInfo[]; translation: string; parallel: string; onVersion: (translation: string, parallel: string) => void;
  hits: BibleHit[] | null; words: boolean; onHit: (hit: BibleHit, add: boolean) => void;
};

function Marked({ text, query }: { text: string; query: string }) {
  const words = query.toLowerCase().split(/\s+/).filter(w => w.length > 1);
  return <>{text.split(/(\s+)/).map((part, i) => words.some(w => part.toLowerCase().replace(/[^\p{L}']/gu, '').startsWith(w)) ? <mark key={i}>{part}</mark> : part)}</>;
}

function Versions({ bibles, translation, parallel, onVersion }: Pick<Props, 'bibles' | 'translation' | 'parallel' | 'onVersion'>) {
  const others = bibles.filter(b => b.id !== translation);
  const partner = others.find(b => b.id === parallel) ?? others[0];
  const primary = bibles.find(b => b.id === translation);
  return <div className="bible-versions" role="group" aria-label={t("Translation")}>
    {bibles.map(b => <button key={b.id} type="button" title={b.name} aria-pressed={b.id === translation && !parallel} onClick={() => onVersion(b.id, '')}>{b.abbreviation}</button>)}
    {primary && partner && <button type="button" title={t("{name} and {name2} side by side", { name: primary.name, name2: partner.name })} aria-pressed={!!parallel} onClick={() => onVersion(translation, partner.id)}>{primary.abbreviation} + {partner.abbreviation}</button>}
    {parallel && others.length > 1 && <select aria-label={t("Second translation")} value={parallel} onChange={e => onVersion(translation, e.target.value)}>
      {others.map(b => <option key={b.id} value={b.id}>{b.abbreviation}</option>)}
    </select>}
  </div>;
}

export default function SearchBar({ query, onQuery, onClear, hits, words, onHit, ...versions }: Props) {
  return <div className="bible-search">
    <div className="bible-search-box">
      <input autoFocus aria-label={t("Reference or words")} placeholder={t("John 3:16, Awit 23, or words you remember")} value={query} onChange={e => onQuery(e.target.value)}/>
      <button type="button" className="icon-button" aria-label={t("Clear the search and the picked verses")} title={t("Clear the search and the picked verses")} onClick={onClear}><Icon name="close"/></button>
    </div>
    <Versions {...versions}/>
    {words && <div className="bible-hits" aria-live="polite">
      {hits === null ? <span className="field-hint">{t("Keep typing to search the words…")}</span>
        : !hits.length ? <span className="field-hint">{t("No verses have these words.")}</span>
          : <>
            <div className="bible-hit-list"><span className="field-hint">{t("{count} found", { count: hits.length === 200 ? '200+' : hits.length })}</span>
              {hits.slice(0, 12).map(hit => <button key={hit.reference} type="button" title={t("{text}\nCtrl+click adds it to the picks", { text: hit.text })} onClick={e => onHit(hit, e.ctrlKey || e.metaKey || e.shiftKey)}>{hit.reference}</button>)}
            </div>
            <p className="bible-hit-text"><strong>{hits[0].reference}</strong> <Marked text={hits[0].text} query={query}/></p>
          </>}
    </div>}
  </div>;
}
