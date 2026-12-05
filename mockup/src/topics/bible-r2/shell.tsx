import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Box, Btn, Col, Grid, Muted, Output, Row, Segmented, Select, Spacer, Toggle } from '../../kit';
import { books, verseCount, verseText, type Ref } from '../../data/bible';

export type Pick = { book: number; chapter: number; verse: number };
type Mode = 'replace' | 'add' | 'remove';
const key = (p: Pick) => `${p.book}:${p.chapter}:${p.verse}`;
const order = (a: Pick, b: Pick) => a.book - b.book || a.chapter - b.chapter || a.verse - b.verse;

export function useBible(start: Ref = { book: 42, chapter: 3, from: 16, to: 17 }) {
  const [view, setView] = useState({ book: start.book, chapter: start.chapter });
  const [picks, setPicks] = useState<Pick[]>(Array.from({ length: start.to - start.from + 1 }, (_, i) => ({ book: start.book, chapter: start.chapter, verse: start.from + i })));
  const [translation, setTranslation] = useState('KJV');
  const [parallel, setParallel] = useState(false);
  const [look, setLook] = useState('Scripture (default)');
  const [background, setBackground] = useState('From the look');
  const [onAir, setOnAir] = useState<Pick | null>(null);
  const [follow, setFollow] = useState(true);
  const [added, setAdded] = useState('');
  const drag = useRef<{ anchor: number; mode: Mode; base: Pick[] } | null>(null);
  const [dragging, setDragging] = useState(false);
  const second = translation === 'KJV' ? 'ADB' : 'KJV';
  const here = (verse: number): Pick => ({ ...view, verse });

  function paint(to: number) {
    const d = drag.current!;
    const range = Array.from({ length: Math.abs(to - d.anchor) + 1 }, (_, i) => here(Math.min(to, d.anchor) + i));
    const inRange = new Set(range.map(key));
    const kept = d.mode === 'replace' ? [] : d.base.filter(p => !inRange.has(key(p)));
    const next = d.mode === 'remove' ? kept : [...kept, ...range];
    setPicks(next.sort(order));
    if (follow && onAir && next.length && d.mode !== 'remove') setOnAir(next[0]);
  }

  useEffect(() => {
    const up = () => { drag.current = null; setDragging(false); };
    window.addEventListener('mouseup', up);
    return () => window.removeEventListener('mouseup', up);
  }, []);

  const groups = picks.reduce<{ ch: string; runs: [number, number][] }[]>((acc, p) => {
    const ch = `${books[p.book].en} ${p.chapter}`;
    const g = acc.at(-1)?.ch === ch ? acc.at(-1)! : (acc.push({ ch, runs: [] }), acc.at(-1)!);
    const run = g.runs.at(-1);
    if (run && run[1] === p.verse - 1) run[1] = p.verse; else g.runs.push([p.verse, p.verse]);
    return acc;
  }, []);

  return {
    view, picks, translation, setTranslation, parallel, setParallel, second, look, setLook, background, setBackground, onAir, follow, setFollow, added, dragging,
    label: groups.map(g => `${g.ch}:${g.runs.map(([a, z]) => a === z ? a : `${a}–${z}`).join(', ')}`).join('; '),
    runs: groups,
    verses: Array.from({ length: verseCount(view.book, view.chapter) }, (_, i) => i + 1),
    isPicked: (verse: number) => picks.some(p => key(p) === key(here(verse))),
    pickBook: (book: number) => setView({ book, chapter: 1 }),
    pickChapter: (chapter: number) => setView(v => ({ ...v, chapter })),
    jump: (r: Ref) => setView({ book: r.book, chapter: r.chapter }),
    go: (r: Ref, add = false) => {
      setView({ book: r.book, chapter: r.chapter });
      const list = Array.from({ length: r.to - r.from + 1 }, (_, i) => ({ book: r.book, chapter: r.chapter, verse: r.from + i }));
      setPicks(p => (add ? [...p.filter(x => !list.some(l => key(l) === key(x))), ...list] : list).sort(order));
    },
    toggle: (p: Pick) => setPicks(list => list.some(x => key(x) === key(p)) ? list.filter(x => key(x) !== key(p)) : [...list, p].sort(order)),
    clear: () => setPicks([]),
    down: (verse: number, mode: Mode) => { drag.current = { anchor: verse, mode, base: picks }; setDragging(true); paint(verse); },
    enter: (verse: number) => { if (drag.current) paint(verse); },
    show: (p: Pick | undefined = picks[0]) => p && setOnAir(p),
    add: () => setAdded(groups.length ? 'yes' : ''),
    text: (p: Pick, tr = translation) => verseText(p.book, p.chapter, p.verse, tr),
    isLive: (p: Pick) => !!onAir && key(onAir) === key(p),
  };
}
export type Bible = ReturnType<typeof useBible>;

export function BookPane({ b, marks }: { b: Bible; marks?: (book: number) => number }) {
  return <Col w={196} gap={6} scroll>
    {[false, true].map(nt => <Col key={String(nt)} gap={3}>
      <Muted>{nt ? 'New' : 'Old'}</Muted>
      <Grid cols={4} gap={1}>{books.map((bk, i) => bk.nt === nt && <Btn key={bk.en} small on={b.view.book === i} title={`${bk.en}, ${bk.tl}`} onClick={() => b.pickBook(i)}>{bk.short}{marks?.(i) ? <sup>{marks(i)}</sup> : null}</Btn>)}</Grid>
    </Col>)}
  </Col>;
}

export function ChapterPane({ b, marks }: { b: Bible; marks?: (chapter: number) => number }) {
  return <Col w={250} gap={4} scroll>
    <Muted>{books[b.view.book].en} chapters</Muted>
    <Grid cols={6} gap={1}>{Array.from({ length: books[b.view.book].chapters }, (_, i) => <Btn key={i} small on={b.view.chapter === i + 1} onClick={() => b.pickChapter(i + 1)}>{i + 1}{marks?.(i + 1) ? '•' : ''}</Btn>)}</Grid>
  </Col>;
}

export function VerseGrid({ b, mode, marks, hint }: { b: Bible; mode: (verse: number, e: React.MouseEvent) => 'replace' | 'add' | 'remove'; marks?: (verse: number) => boolean; hint: ReactNode }) {
  return <Col grow gap={4} scroll>
    <Row><Muted>{books[b.view.book].en} {b.view.chapter} verses</Muted><Spacer/><Muted>{hint}</Muted></Row>
    <div className="wf-grid" style={{ gridTemplateColumns: 'repeat(8, minmax(0, 1fr))', gap: 1, userSelect: 'none' }}>
      {b.verses.map(v => <div key={v} onMouseDown={e => { e.preventDefault(); b.down(v, mode(v, e)); }} onMouseEnter={() => b.enter(v)}>
        <Btn small wide tally={b.isLive({ ...b.view, verse: v }) ? 'air' : b.isPicked(v) ? 'sel' : undefined}>{v}{marks?.(v) ? ' ◆' : ''}</Btn>
      </div>)}
    </div>
  </Col>;
}

export function SlidesPane({ b, w = 340 }: { b: Bible; w?: number }) {
  return <Col w={w} gap={6}>
    <Row center><b className="wf-grow">{b.label || 'Nothing picked'}</b><Muted>{b.picks.length} slides</Muted></Row>
    <Toggle label="Screen follows: on air, a click or a new pick changes the screen at once" on={b.follow} onChange={b.setFollow}/>
    <Col grow scroll gap={4}>{b.picks.map(p => <Box key={`${p.chapter}:${p.verse}`} flat tally={b.isLive(p) ? 'air' : undefined} onClick={() => b.onAir && b.follow && b.show(p)} style={{ padding: 4 }}>
      <div onDoubleClick={() => b.show(p)}><Output name={`${books[p.book].en} ${p.chapter}:${p.verse}${b.isLive(p) ? ' (on air)' : ''}`}>
        <Row gap={6} style={{ fontSize: 10, padding: 6 }}><span style={{ flex: 1 }}>{b.text(p)}</span>{b.parallel && <span style={{ flex: 1 }}>{b.text(p, b.second)}</span>}</Row>
      </Output></div>
    </Box>)}</Col>
  </Col>;
}

export function BottomBar({ b, left }: { b: Bible; left?: ReactNode }) {
  return <Row center gap={6}>
    {left}<Segmented options={['KJV', 'ADB']} value={b.translation} onChange={b.setTranslation}/>
    <Toggle label={`+ ${b.second} side by side`} on={b.parallel} onChange={b.setParallel}/>
    <Spacer/>
    <Select label="Look" options={['Scripture (default)', 'Clean white', 'Lower third', 'Big centered', 'Edit looks…']} value={b.look} onChange={b.setLook}/>
    <Select label="Background" options={['From the look', 'Black', 'Blue motion loop', 'Sunday still', 'Pick from library…']} value={b.background} onChange={b.setBackground}/>
    <Btn disabled={!b.picks.length} onClick={b.add}>{b.added ? 'Added ✓' : 'Add to the end'}</Btn>
    <Btn big disabled={!b.picks.length} tally="next" kbd="Enter" onClick={() => b.show()}>Show now</Btn>
  </Row>;
}

export function Marked({ text, query }: { text: string; query: string }) {
  const words = query.toLowerCase().split(/\s+/).filter(w => w.length > 1);
  return <span>{text.split(/(\s+)/).map((t, i) => words.some(w => t.toLowerCase().replace(/[^a-z']/g, '').startsWith(w)) ? <b key={i} style={{ textDecoration: 'underline' }}>{t}</b> : t)}</span>;
}

export const isRef = (q: string) => /\d/.test(q);
