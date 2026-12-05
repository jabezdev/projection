import { useCallback, useState, type ReactNode } from 'react';
import { Box, Btn, Col, Kbd, Muted, Output, Row, Segmented, Spacer, Toggle } from '../../kit';
import { books, parseRef, refLabel, translations, verseCount, verseText, type Ref } from '../../data/bible';

export function useBible(start: Ref | null = { book: 42, chapter: 3, from: 16, to: 17 }) {
  const [ref, setRef] = useState<Ref | null>(start);
  const [translation, setTranslation] = useState('KJV');
  const [parallel, setParallel] = useState(false);
  const [onAir, setOnAir] = useState<{ ref: Ref; verse: number } | null>(null);
  const [added, setAdded] = useState<string[]>([]);
  const second = translations.find(t => t.id !== translation)!.id;
  const pickBook = (book: number) => setRef({ book, chapter: 1, from: 1, to: 1 });
  const pickChapter = (chapter: number) => ref && setRef({ ...ref, chapter, from: 1, to: 1 });
  const pickVerse = (verse: number, extend = false) => ref && setRef(extend ? { ...ref, from: Math.min(ref.from, verse), to: Math.max(ref.from, verse) } : { ...ref, from: verse, to: verse });
  const typed = (text: string) => { const r = parseRef(text); if (r) setRef(r); return r; };
  return {
    ref, setRef, translation, setTranslation, parallel, setParallel, second, onAir, added, pickBook, pickChapter, pickVerse, typed,
    label: ref ? refLabel(ref) : '',
    verses: ref ? Array.from({ length: verseCount(ref.book, ref.chapter) }, (_, i) => i + 1) : [],
    show: (verse = ref?.from ?? 1) => ref && setOnAir({ ref, verse }),
    add: () => ref && setAdded(a => [...a, refLabel(ref)]),
  };
}
export type Bible = ReturnType<typeof useBible>;

export const inRange = (b: Bible, v: number) => !!b.ref && v >= b.ref.from && v <= b.ref.to;
export const text = (b: Bible, v: number, tr = b.translation) => b.ref ? verseText(b.ref.book, b.ref.chapter, v, tr) : '';

export function Versions({ b }: { b: Bible }) {
  return <Row center gap={8}>
    <Segmented options={translations.map(t => t.id)} value={b.translation} onChange={b.setTranslation}/>
    <Toggle label={`Side by side with ${b.second}`} on={b.parallel} onChange={b.setParallel}/>
  </Row>;
}

export function SlideCard({ b, verse, onClick, onDouble }: { b: Bible; verse: number; onClick?: () => void; onDouble?: () => void }) {
  const live = b.onAir?.verse === verse && b.onAir.ref.book === b.ref?.book && b.onAir.ref.chapter === b.ref?.chapter;
  return <Box flat tally={live ? 'air' : inRange(b, verse) ? 'sel' : undefined} onClick={onClick} style={{ padding: 6 }}>
    <div onDoubleClick={onDouble}>
      <Output name={`${b.ref ? books[b.ref.book].en : ''} ${b.ref?.chapter}:${verse}`}>
        <Row gap={6} style={{ fontSize: 11, padding: 8 }}>
          <span style={{ flex: 1 }}>{text(b, verse)}</span>
          {b.parallel && <span style={{ flex: 1 }}>{text(b, verse, b.second)}</span>}
        </Row>
      </Output>
    </div>
  </Box>;
}

export function Slides({ b, cols = 1 }: { b: Bible; cols?: number }) {
  if (!b.ref) return <Muted>Nothing picked yet.</Muted>;
  const list = Array.from({ length: b.ref.to - b.ref.from + 1 }, (_, i) => b.ref!.from + i);
  return <Col gap={6} scroll grow>
    <Row center><b className="wf-grow">{b.label} ({b.translation}{b.parallel ? `, ${b.second}` : ''})</b><Muted>{list.length} slide{list.length > 1 ? 's' : ''}</Muted></Row>
    <div className="wf-grid" style={{ gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`, gap: 6 }}>
      {list.map(v => <SlideCard key={v} b={b} verse={v} onDouble={() => b.show(v)}/>)}
    </div>
  </Col>;
}

export function Actions({ b, extra }: { b: Bible; extra?: ReactNode }) {
  return <Row center gap={6}>
    {extra}
    {b.onAir ? <Muted>On air: {refLabel(b.onAir.ref)} verse {b.onAir.verse}</Muted> : b.added.length ? <Muted>Added {b.added.at(-1)} to the end</Muted> : null}
    <Spacer/>
    <Btn disabled={!b.ref} onClick={b.add}>Add to the end</Btn>
    <Btn big disabled={!b.ref} tally="next" kbd="Enter" onClick={() => b.show()}>Show now</Btn>
  </Row>;
}

export const Hints = ({ items }: { items: [string, string][] }) => <Row wrap gap={10}>{items.map(([k, t]) => <span key={k}><Kbd>{k}</Kbd> <Muted>{t}</Muted></span>)}</Row>;

export function useKeepInView(b: Bible) {
  const key = b.ref ? `${b.ref.book}-${b.ref.chapter}` : '';
  return useCallback((el: HTMLElement | null) => {
    const box = el?.closest('.wf-scroll');
    if (el && box) box.scrollTop = el.offsetTop - (box as HTMLElement).offsetTop - 60;
  }, [key]);
}
