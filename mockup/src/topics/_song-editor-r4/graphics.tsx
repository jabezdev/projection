import { useState, type CSSProperties, type ReactNode } from 'react';
import { Btn, Col, Field, Muted, Row, Segmented, Spacer, Toggle } from '../../kit';
import { looks, type Sheet } from '../song-editor-r2/shell';
import { Slide, useLook } from './shell';

export type Kind = 'slides' | 'song' | 'hand';
export type Gfx = { id: string; label: string; look: string; kind: Kind; from: number; to: number; every: boolean; pos: string; out: number; lane: number; line: number };

const start: Gfx[] = [
  { id: 'title', label: 'MORNING LIGHT', look: 'Lower third', kind: 'slides', from: 0, to: 1, every: false, pos: 'Lower', out: 0, lane: 0, line: 0 },
  { id: 'rise', label: 'RISE', look: 'Bold sweep', kind: 'slides', from: 3, to: 3, every: true, pos: 'Center', out: 6, lane: 0, line: 0 },
  { id: 'sing', label: 'SING', look: 'Stamp', kind: 'slides', from: 3, to: 4, every: true, pos: 'Top', out: 0, lane: 1, line: 1 },
  { id: 'faith', label: 'FAITHFUL', look: 'Glow word', kind: 'slides', from: 10, to: 10, every: false, pos: 'Center', out: 0, lane: 0, line: 0 },
  { id: 'ccli', label: 'CCLI 7012345', look: 'Lower third', kind: 'song', from: 0, to: 0, every: false, pos: 'Corner', out: 0, lane: 2, line: 0 },
  { id: 'hall', label: 'HALLELUJAH', look: 'Split reveal', kind: 'hand', from: 9, to: 9, every: false, pos: 'Center', out: 8, lane: 0, line: 0 },
  { id: 'amen', label: 'AMEN', look: 'Stamp', kind: 'hand', from: 12, to: 12, every: false, pos: 'Center', out: 4, lane: 0, line: 0 },
];

export function useGfx(s: Sheet) {
  const [list, setList] = useState(start);
  const [sel, setSel] = useState<string | null>('rise');
  const [at, setAt] = useState(3);
  const lk = useLook();
  const ranges = (g: Gfx): [number, number, boolean][] => {
    if (g.kind === 'song') return [[0, s.strip.length - 1, false]];
    if (g.kind === 'hand') return [];
    const first = s.strip[g.from];
    if (!g.every || !first) return [[g.from, g.to, false]];
    return s.strip.flatMap((x, i) => x.code === first.code && x.slide === first.slide ? [[i, i + g.to - g.from, i !== g.from] as [number, number, boolean]] : []);
  };
  const on = (i: number) => list.filter(g => ranges(g).some(([a, b]) => i >= a && i <= b));
  return {
    list, sel, g: list.find(g => g.id === sel) ?? null, at, look: lk.look, ranges, on,
    go: (i: number) => { setAt(i); const x = s.strip[i]; if (x) s.look(x.code, x.slide); },
    select: (id: string | null) => setSel(id),
    patch: (id: string, p: Partial<Gfx>) => setList(l => l.map(g => g.id === id ? { ...g, ...p } : g)),
    add: (p: Partial<Gfx> = {}) => { const id = `n${list.length}`; setList([...list, { id, label: 'WORD', look: looks[0], kind: 'slides', from: at, to: at, every: false, pos: 'Center', out: 0, lane: 0, line: 0, ...p }]); setSel(id); },
    remove: (id: string) => { setList(l => l.filter(g => g.id !== id)); setSel(null); },
  };
}
export type GfxState = ReturnType<typeof useGfx>;

const spot: Record<string, CSSProperties> = { Top: { top: '6%', left: '20%', right: '20%', height: '26%' }, Center: { top: '24%', left: '10%', right: '10%', height: '52%' }, Lower: { bottom: '5%', left: '5%', width: '50%', height: '16%' }, Corner: { bottom: '3%', right: '3%', width: '22%', height: '8%' } };

export function GfxCanvas({ s, gx, scale = 0.3, also = [], w = 660 }: { s: Sheet; gx: GfxState; scale?: number; also?: Gfx[]; w?: number }) {
  const shown = [...gx.on(gx.at), ...also.filter(a => !gx.on(gx.at).includes(a))];
  return <Col gap={2} w={w}>
    <Slide look={gx.look} text={s.strip[gx.at]?.text ?? ''} name={`${s.strip[gx.at]?.code ?? ''}/${(s.strip[gx.at]?.slide ?? 0) + 1}, lyrics in “Bold caps” (page 2)`} scale={scale}>
      {shown.map(g => <div key={g.id} onClick={() => gx.select(g.id)} contentEditable suppressContentEditableWarning
        style={{ position: 'absolute', ...spot[g.pos], display: 'grid', placeItems: 'center', zIndex: 1, color: '#aaa', fontWeight: 900, fontSize: g.pos === 'Center' ? 70 * scale * 2 : 12, border: gx.sel === g.id ? '2px dashed #111' : '1px dashed #bbb', cursor: 'text' }}>{g.label}</div>)}
    </Slide>
    <Row gap={4}><Muted>{shown.length ? `${shown.length} graphic${shown.length > 1 ? 's' : ''} on this slide. Lyrics stay on top. Click a graphic to type on it.` : 'No graphics on this slide.'}</Muted><Spacer/><Btn small onClick={() => gx.add()}>+ ✦ Graphic here</Btn></Row>
  </Col>;
}

export function GfxProps({ s, gx, anchor = true }: { s: Sheet; gx: GfxState; anchor?: boolean }) {
  const g = gx.g;
  if (!g) return <Muted>Select a graphic on the slide or the timeline.</Muted>;
  const code = s.strip[g.from]?.code;
  return <Col gap={5}>
    <Row center gap={4}><b className="wf-grow">✦ {g.label}</b><Btn small>▶ Play</Btn><Btn small onClick={() => gx.remove(g.id)}>Delete</Btn></Row>
    <Field label="Words" value={g.label} onChange={label => gx.patch(g.id, { label })}/>
    <Row wrap gap={2}>{looks.map(l => <Btn key={l} small on={g.look === l} onClick={() => gx.patch(g.id, { look: l })}>{l}</Btn>)}<Btn small>Edit look…</Btn></Row>
    <Row center gap={4}><Muted>Place</Muted><Segmented options={['Top', 'Center', 'Lower', 'Corner']} value={g.pos} onChange={pos => gx.patch(g.id, { pos })}/></Row>
    {anchor && <Row center gap={4}><Muted>Shows</Muted><Segmented options={['On slides', 'Whole song', 'By hand']} value={{ slides: 'On slides', song: 'Whole song', hand: 'By hand' }[g.kind]} onChange={v => gx.patch(g.id, { kind: v === 'On slides' ? 'slides' : v === 'Whole song' ? 'song' : 'hand' })}/></Row>}
    {g.kind === 'slides' && <Toggle label={`Every time ${code} is sung`} on={g.every} onChange={every => gx.patch(g.id, { every })}/>}
    <Row center gap={4}><Muted>Auto-out</Muted><Segmented options={['Off', '4s', '6s', '10s']} value={g.out ? `${g.out}s` : 'Off'} onChange={v => gx.patch(g.id, { out: v === 'Off' ? 0 : parseInt(v) })}/></Row>
  </Col>;
}

export const clip = (sel: boolean, ghost = false): CSSProperties => ({
  border: ghost ? '1.5px dashed #111' : '2px solid #111', background: sel ? '#111' : '#fff', color: sel ? '#fff' : '#111', fontSize: 10, padding: '0 4px',
  display: 'flex', alignItems: 'center', overflow: 'hidden', whiteSpace: 'nowrap', cursor: 'pointer', minWidth: 0,
});

export function LyricsTrack({ s, gx, h = 46 }: { s: Sheet; gx: GfxState; h?: number }) {
  return <div className="wf-grid" style={{ gridTemplateColumns: `repeat(${s.strip.length}, minmax(0, 1fr))`, gap: 2, height: h }}>
    {s.strip.map((x, i) => <div key={i} onClick={() => gx.go(i)} style={{ border: gx.at === i ? '3px solid #111' : '1.5px solid #111', fontSize: 9, padding: 2, overflow: 'hidden', cursor: 'pointer' }}><b>{x.code},{x.slide + 1}</b> {x.text.split('\n')[0]}</div>)}
  </div>;
}

export function Track({ s, label, h = 26, children }: { s: Sheet; label: ReactNode; h?: number; children?: ReactNode }) {
  return <Row gap={4} h={h}>
    <Col w={96} style={{ justifyContent: 'center', fontSize: 11 }}>{label}</Col>
    <div className="wf-grid wf-grow" style={{ gridTemplateColumns: `repeat(${s.strip.length}, minmax(0, 1fr))`, gap: 2, borderBottom: '1px dashed #ccc' }}>{children}</div>
  </Row>;
}

export function Clip({ gx, g, a, b, ghost }: { gx: GfxState; g: Gfx; a: number; b: number; ghost?: boolean }) {
  return <div style={{ ...clip(gx.sel === g.id, ghost), gridColumn: `${a + 1} / ${b + 2}`, gridRow: 1 }} title={ghost ? 'Repeat: edits the original' : undefined} onClick={() => { gx.select(g.id); gx.go(a); }}>{ghost ? '↻ ' : '✦ '}{g.label}{g.out ? `, ${g.out}s` : ''}</div>;
}
