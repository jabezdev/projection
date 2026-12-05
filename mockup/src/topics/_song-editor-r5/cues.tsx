import { useState, type CSSProperties } from 'react';
import { Btn, Col, Field, Muted, Row, Segmented, Spacer, Tag, Toggle } from '../../kit';
import { looks, type Sheet } from '../song-editor-r2/shell';
import { Slide, useLook } from '../_song-editor-r4/shell';

export type Unit = 'line' | 'slide' | 'section';
export type Place = { unit: Unit; at: number; line: number; every: boolean };
export type Cue = { id: string; label: string; look: string; pos: string; out: number; fire: 'auto' | 'hand'; place: Place | null };

const start: Cue[] = [
  { id: 'title', label: 'MORNING LIGHT', look: 'Lower third', pos: 'Lower', out: 8, fire: 'auto', place: { unit: 'section', at: 0, line: 0, every: false } },
  { id: 'rise', label: 'RISE', look: 'Bold sweep', pos: 'Center', out: 6, fire: 'auto', place: { unit: 'line', at: 3, line: 0, every: true } },
  { id: 'sing', label: 'SING', look: 'Stamp', pos: 'Top', out: 0, fire: 'auto', place: { unit: 'line', at: 3, line: 1, every: true } },
  { id: 'hall', label: 'HALLELUJAH', look: 'Split reveal', pos: 'Center', out: 8, fire: 'hand', place: { unit: 'slide', at: 9, line: 0, every: false } },
  { id: 'faith', label: 'FAITHFUL', look: 'Glow word', pos: 'Center', out: 0, fire: 'auto', place: { unit: 'section', at: 10, line: 0, every: false } },
  { id: 'amen', label: 'AMEN', look: 'Stamp', pos: 'Center', out: 4, fire: 'hand', place: null },
];

export const unitName: Record<Unit, string> = { line: 'Line', slide: 'Slide', section: 'Section' };

export function useCues(s: Sheet) {
  const [list, setList] = useState(start);
  const [sel, setSel] = useState<string | null>('rise');
  const [at, setAt] = useState(3);
  const lk = useLook();
  const sections = s.strip.flatMap((x, i) => i === 0 || s.strip[i - 1].code !== x.code || x.slide === 0 ? [{ code: x.code, start: i }] : []);
  const sectionOf = (i: number) => sections.reduce((n, sec, k) => sec.start <= i ? k : n, 0);
  const spots = (c: Cue): number[] => {
    if (!c.place) return [];
    const p = c.place, x = s.strip[p.at];
    if (!x) return [];
    if (!p.every) return [p.at];
    return s.strip.flatMap((y, i) => y.code === x.code && y.slide === (p.unit === 'section' ? 0 : x.slide) ? [i] : []);
  };
  const where = (c: Cue) => {
    if (!c.place) return 'not placed, fire any time';
    const x = s.strip[c.place.at];
    const spot = c.place.unit === 'section' ? `start of ${x?.code}` : c.place.unit === 'slide' ? `${x?.code}/${(x?.slide ?? 0) + 1}` : `${x?.code}/${(x?.slide ?? 0) + 1} line ${c.place.line + 1}`;
    return `${spot}${c.place.every ? `, every ${x?.code}` : ''}`;
  };
  const sel_ = list.find(c => c.id === sel) ?? null;
  return {
    list, sel, c: sel_, at, look: lk.look, sections, sectionOf, spots, where,
    order: [...list].sort((a, b) => (a.place ? a.place.at * 2 + a.place.line : 999) - (b.place ? b.place.at * 2 + b.place.line : 999)),
    on: (i: number) => list.filter(c => spots(c).includes(i)),
    go: (i: number) => { setAt(i); const x = s.strip[i]; if (x) s.look(x.code, x.slide); },
    select: setSel,
    patch: (id: string, p: Partial<Cue>) => setList(l => l.map(c => c.id === id ? { ...c, ...p } : c)),
    place: (p: Place | null) => sel && setList(l => l.map(c => c.id === sel ? { ...c, place: p } : c)),
    add: () => { const id = `n${list.length}`; setList([...list, { id, label: 'WORD', look: looks[0], pos: 'Center', out: 0, fire: 'auto', place: null }]); setSel(id); },
    remove: (id: string) => { setList(l => l.filter(c => c.id !== id)); setSel(null); },
  };
}
export type Cues = ReturnType<typeof useCues>;

const spot: Record<string, CSSProperties> = { Top: { top: '6%', left: '20%', right: '20%', height: '26%' }, Center: { top: '24%', left: '10%', right: '10%', height: '52%' }, Lower: { bottom: '5%', left: '5%', width: '50%', height: '16%' } };

export function CueCanvas({ s, cx, w = 600, scale = 0.28 }: { s: Sheet; cx: Cues; w?: number; scale?: number }) {
  const here = cx.on(cx.at);
  const x = s.strip[cx.at];
  return <Col gap={2} w={w}>
    <Slide look={cx.look} text={x?.text ?? ''} name={`${x?.code}/${(x?.slide ?? 0) + 1}, lyrics in the song look`} scale={scale}>
      {here.map(c => <div key={c.id} onClick={() => cx.select(c.id)} contentEditable suppressContentEditableWarning
        style={{ position: 'absolute', ...spot[c.pos], display: 'grid', placeItems: 'center', zIndex: 1, color: '#aaa', fontWeight: 900, fontSize: c.pos === 'Center' ? 120 * scale : 12, border: cx.sel === c.id ? '2px dashed #111' : '1px dashed #bbb', cursor: 'text' }}>{c.fire === 'hand' ? '◆ ' : ''}{c.label}</div>)}
    </Slide>
    <Muted>{here.length ? `${here.length} cue${here.length > 1 ? 's' : ''} on this slide, ◆ waits for the operator, lyrics stay on top` : 'No cues on this slide.'}</Muted>
  </Col>;
}

export function CueProps({ s, cx }: { s: Sheet; cx: Cues }) {
  const c = cx.c;
  if (!c) return <Muted>Select a cue.</Muted>;
  const p = c.place;
  return <Col gap={5}>
    <Row center gap={4}><b className="wf-grow">✦ {c.label}</b><Btn small>▶ Play</Btn><Btn small onClick={() => cx.remove(c.id)}>Delete</Btn></Row>
    <Field label="Words" value={c.label} onChange={label => cx.patch(c.id, { label })}/>
    <Row wrap gap={2}>{looks.map(l => <Btn key={l} small on={c.look === l} onClick={() => cx.patch(c.id, { look: l })}>{l}</Btn>)}<Btn small>Edit look…</Btn></Row>
    <Row center gap={4}><Muted>Place</Muted><Segmented options={['Top', 'Center', 'Lower']} value={c.pos} onChange={pos => cx.patch(c.id, { pos })}/></Row>
    <Row center gap={4}><Muted>Auto-out</Muted><Segmented options={['Off', '4s', '6s', '8s']} value={c.out ? `${c.out}s` : 'Off'} onChange={v => cx.patch(c.id, { out: v === 'Off' ? 0 : parseInt(v) })}/></Row>
    <Col gap={4} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
      <b>When</b>
      <Row center gap={4}><Muted>On</Muted><Segmented options={['Line', 'Slide', 'Section', 'Not placed']} value={p ? unitName[p.unit] : 'Not placed'}
        onChange={v => cx.place(v === 'Not placed' ? null : { unit: v.toLowerCase() as Unit, at: p?.at ?? cx.at, line: p?.line ?? 0, every: p?.every ?? false })}/></Row>
      {p && <>
        <Row center gap={4}><Muted>Fire</Muted><Segmented options={['Automatically', 'By hand']} value={c.fire === 'auto' ? 'Automatically' : 'By hand'} onChange={v => cx.patch(c.id, { fire: v === 'By hand' ? 'hand' : 'auto' })}/></Row>
        <Muted>{c.fire === 'auto' ? `Fires by itself when ${cx.where(c)} is shown.` : `Sits at ${cx.where(c)} as a reminder. The operator fires it with the Graphics key.`}</Muted>
        <Toggle label={`Every time ${s.strip[p.at]?.code} is sung`} on={p.every} onChange={every => cx.place({ ...p, every })}/>
      </>}
      {!p && <Muted>Lives in the cue list only. The operator can fire it any time.</Muted>}
    </Col>
  </Col>;
}

export function CueRow({ cx, c, n }: { cx: Cues; c: Cue; n: number }) {
  return <div className={`wf-list-item${cx.sel === c.id ? ' is-sel' : ''}`} onClick={() => { cx.select(c.id); if (c.place) cx.go(c.place.at); }}>
    <b>{n}</b><span>⠿</span>
    <Col grow gap={0}><b>✦ {c.label}</b><span className="wf-muted">{cx.where(c)}</span></Col>
    {c.place ? <Tag>{c.fire === 'auto' ? '▼ auto' : '◆ by hand'}</Tag> : <Tag>loose</Tag>}
  </div>;
}

export function Marker({ cx, c, ghost }: { cx: Cues; c: Cue; ghost?: boolean }) {
  const on = cx.sel === c.id;
  return <div onClick={e => { e.stopPropagation(); cx.select(c.id); }} style={{ fontSize: 10, padding: '0 3px', cursor: 'pointer', whiteSpace: 'nowrap', overflow: 'hidden',
    border: c.fire === 'auto' ? '1.5px solid #111' : '1.5px dashed #111', borderStyle: ghost ? 'dotted' : undefined, background: on ? '#111' : '#fff', color: on ? '#fff' : '#111' }}>
    {ghost ? '↻' : c.fire === 'auto' ? '▼' : '◆'} {c.label}
  </div>;
}

export function Zoomed({ s, cx, zoom, h = 56 }: { s: Sheet; cx: Cues; zoom: string; h?: number }) {
  const cells = zoom === 'Lines' ? s.strip.flatMap((x, i) => x.text.split('\n').map((t, l) => ({ i, l, t, head: l === 0 ? `${x.code}/${x.slide + 1}` : '' })))
    : zoom === 'Slides' ? s.strip.map((x, i) => ({ i, l: 0, t: x.text.split('\n')[0], head: `${x.code}/${x.slide + 1}` }))
    : cx.sections.map(sec => ({ i: sec.start, l: 0, t: '', head: sec.code }));
  const cellOf = (c: Cue, i: number) => cells.findIndex(x => zoom === 'Sections' ? cx.sectionOf(i) === cx.sectionOf(x.i) : x.i === i && (zoom !== 'Lines' || x.l === (c.place?.unit === 'line' ? c.place.line : 0)));
  const grid = { gridTemplateColumns: `repeat(${cells.length}, minmax(0, 1fr))`, gap: 2 };
  return <Col gap={2}>
    <div className="wf-grid" style={{ ...grid, minHeight: 40, alignItems: 'start' }}>
      {cells.map((x, k) => <div key={k} onClick={() => cx.c && !cx.c.place && cx.place({ unit: zoom === 'Lines' ? 'line' : zoom === 'Slides' ? 'slide' : 'section', at: x.i, line: x.l, every: false })}
        className="wf-col" style={{ gap: 2, minHeight: 40, borderLeft: '1px dashed #ccc', minWidth: 0 }}>
        {cx.list.flatMap(c => cx.spots(c).filter(i => cellOf(c, i) === k).map(i => <Marker key={c.id + i} cx={cx} c={c} ghost={i !== c.place?.at}/>))}
      </div>)}
    </div>
    <div className="wf-grid" style={{ ...grid, height: h }}>
      {cells.map((x, k) => <div key={k} onClick={() => cx.go(x.i)} style={{ border: cx.at === x.i ? '2.5px solid #111' : '1px solid #111', borderLeftWidth: x.head ? 3 : 1, fontSize: zoom === 'Lines' ? 8 : 9, padding: 2, overflow: 'hidden', cursor: 'pointer' }}><b>{x.head} </b>{x.t}</div>)}
    </div>
  </Col>;
}

export function ZoomBar({ zoom, setZoom, cx }: { zoom: string; setZoom: (z: string) => void; cx: Cues }) {
  return <Row center gap={4}>
    <Muted>Zoom</Muted><Segmented options={['Sections', 'Slides', 'Lines']} value={zoom} onChange={setZoom}/>
    <Spacer/><Muted>▼ fires automatically, ◆ placed, fired by hand, ↻ repeat</Muted>
    {cx.c && !cx.c.place && <Tag>Click a spot to place “{cx.c.label}”</Tag>}
  </Row>;
}
