import type { BibleHit, BookOutline } from '../../api/models';
import type { Picks } from './picks';
import { t } from '../../i18n';

type Props = { outline: BookOutline[] | null; picks: Picks; hits: BibleHit[]; liveVerse: number | null };

const Count = ({ n }: { n: number }) => n ? <sup>{n}</sup> : null;

export default function PassageGrid({ outline, picks, hits, liveVerse }: Props) {
  const { view } = picks;
  const book = outline?.[view.book];
  if (!outline || !book) return <div className="bible-grid"><p className="field-hint">{t("Loading the books…")}</p></div>;
  const count = (test: (h: BibleHit) => boolean) => hits.filter(test).length;
  const verses = Array.from({ length: book.verses[view.chapter - 1] ?? 0 }, (_, i) => i + 1);
  const testament = (from: number, to: number, label: string) => <section aria-label={label}>
    <h3>{label}</h3>
    <div className="bible-books">{outline.slice(from, to).map((b, offset) => {
      const index = from + offset;
      return <button key={index} type="button" title={b.name} aria-pressed={index === view.book} onClick={() => picks.setView({ book: index, chapter: 1 })}>{b.short}<Count n={count(h => h.book === index)}/></button>;
    })}</div>
  </section>;
  return <div className="bible-grid">
    <div className="bible-grid-books">{testament(0, 39, t("Old Testament"))}{testament(39, outline.length, t("New Testament"))}</div>
    <section className="bible-grid-chapters" aria-label={t("{name} chapters", { name: book.name })}>
      <h3>{book.name}</h3>
      <div className="bible-numbers">{book.verses.map((_, i) => <button key={i} type="button" aria-pressed={view.chapter === i + 1} onClick={() => picks.setView({ book: view.book, chapter: i + 1 })}>
        {i + 1}<Count n={count(h => h.book === view.book && h.chapter === i + 1)}/>
      </button>)}</div>
    </section>
    <section className="bible-grid-verses" aria-label={t("{name} {chapter} verses", { name: book.name, chapter: view.chapter })}>
      <h3><span>{book.verses.length === 1 ? book.name : `${book.name} ${view.chapter}`}</span><small>{t("Drag to paint verses, start on a picked one to erase")}</small></h3>
      <div className="bible-numbers is-verses" data-painting={picks.painting || undefined}>
        {verses.map(v => {
          const hit = hits.some(h => h.book === view.book && h.chapter === view.chapter && h.verse === v);
          return <button key={v} type="button" className={hit ? 'is-hit' : undefined} data-live={v === liveVerse || undefined} aria-pressed={picks.isPicked(v)}
            onPointerDown={e => { if (e.button === 0) { e.preventDefault(); (e.target as Element).releasePointerCapture?.(e.pointerId); picks.down(v); } }} onPointerEnter={() => picks.enter(v)}
            onKeyDown={e => { if (e.key === ' ') { e.preventDefault(); picks.down(v); } }} onKeyUp={e => { if (e.key === ' ') window.dispatchEvent(new Event('pointerup')); }}>{v}</button>;
        })}
      </div>
    </section>
  </div>;
}
