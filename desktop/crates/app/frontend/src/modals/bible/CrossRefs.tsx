import { useCrossReferences } from '../../api/crossRefs';
import type { VersePlace } from '../../api/models';

type Props = { translation: string; place: VersePlace | null; onPick: (place: VersePlace) => void };

export default function CrossRefs({ translation, place, onPick }: Props) {
  const { available, items } = useCrossReferences(translation, place);
  if (!available || !place) return null;
  return <section className="bible-crossrefs" aria-label="Cross references">
    <h3>Cross references</h3>
    {items.length ? <ul>{items.map(item => <li key={`${item.book}:${item.chapter}:${item.verse}:${item.reference}`}>
      <button type="button" title={`${item.votes} votes. Pick this verse.`} onClick={() => onPick({ book: item.book, chapter: item.chapter, verse: item.verse })}>
        <strong>{item.reference}</strong><span>{item.text}</span>
      </button>
    </li>)}</ul> : <p className="field-hint">No cross references for this verse.</p>}
  </section>;
}
