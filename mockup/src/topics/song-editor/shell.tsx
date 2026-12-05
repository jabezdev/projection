import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Grid, Muted, Output, Pop, Row, Screen, Select, Spacer, Tag } from '../../kit';
import { backgrounds, partKinds, slidesOf, songs, type SongPart } from '../../data/library';

export function useSong() {
  const base = songs[0];
  const [parts, setParts] = useState(base.parts);
  const [order, setOrder] = useState(base.order);
  const [at, setAt] = useState({ code: 'V1', slide: 0 });
  const [background, setBackground] = useState(base.background);
  const part = parts.find(p => p.code === at.code) ?? parts[0];
  const text = slidesOf(part)[at.slide] ?? slidesOf(part)[0];
  return {
    song: base, parts, order, setOrder, at, setAt, part, text, background, setBackground,
    setLyrics: (code: string, lyrics: string) => setParts(ps => ps.map(p => p.code === code ? { ...p, lyrics } : p)),
    addPart: (kind: string) => setParts(ps => [...ps, { code: `${kind[0]}${ps.filter(p => p.kind === kind).length + 1}`, name: kind, kind: kind as SongPart['kind'], lyrics: '' }]),
    look: (code: string, slide = 0) => setAt({ code, slide }),
  };
}
export type SongState = ReturnType<typeof useSong>;

export function EditorBar({ s, extra }: { s: SongState; extra?: ReactNode }) {
  return <Row center gap={6} style={{ borderBottom: '1.5px solid #111', paddingBottom: 6 }}>
    <b className="wf-grow">{s.song.title}</b>{extra}
    <Btn small title="Undo (Ctrl+Z)">↶</Btn><Btn small title="Redo">↷</Btn><Btn>Cancel</Btn><Btn on>Save song</Btn>
  </Row>;
}

export function Preview({ s, caption = true }: { s: SongState; caption?: boolean }) {
  return <Col gap={2}>
    <Output name={s.background === 'None' ? 'Projection' : `Projection, ${s.background}`}><span style={{ whiteSpace: 'pre-line' }}>{s.text}</span></Output>
    {caption && <Row><Muted>As on the projection</Muted><Spacer/><Muted>{s.part.code}: slide {s.at.slide + 1} of {slidesOf(s.part).length}</Muted></Row>}
  </Col>;
}

export function Arrangement({ s, big }: { s: SongState; big?: boolean }) {
  return <Row wrap center gap={2}>
    {s.order.map((code, i) => <Btn key={i} small={!big} tally={s.at.code === code && 'sel'} title="Drag to reorder" onClick={() => s.look(code)}>{code} <span onClick={e => { e.stopPropagation(); s.setOrder(s.order.filter((_, j) => j !== i)); }}>×</span></Btn>)}
    <Pop label="+ Part" small>{s.parts.map(p => <Btn key={p.code} small wide onClick={() => s.setOrder([...s.order, p.code])}>{p.code}, {p.name}</Btn>)}</Pop>
  </Row>;
}

export function PartPalette({ s }: { s: SongState }) {
  return <Row wrap gap={2}>{partKinds.map(k => <Btn key={k} small onClick={() => s.addPart(k)}>+ {k}</Btn>)}</Row>;
}

export function Credits({ cols = 2 }: { cols?: number }) {
  const song = songs[0];
  return <Col gap={4}>
    <Field label="Authors" value={song.authors}/>
    <Grid cols={cols} gap={4}>
      <Field label="CCLI number" value={song.ccli}/><Field label="Key" value={song.key}/>
      <Field label="Publisher" value={song.publisher}/><Field label="Year" value={song.year}/>
    </Grid>
    <Field label="Copyright" value={song.copyright}/>
  </Col>;
}

export function BackgroundPick({ s }: { s: SongState }) {
  return <Select label="Background" options={backgrounds} value={s.background} onChange={s.setBackground}/>;
}

export function Graphics({ s, compact }: { s: SongState; compact?: boolean }) {
  return <Col gap={3}>
    <Row center><b className="wf-grow">Graphics</b>{!compact && <Muted>Stylized text fired under a line</Muted>}</Row>
    {s.song.cues.map(c => <div key={c.label} className="wf-list-item" onClick={() => s.look(c.part, c.slide)}>✦ <b>{c.label}</b><span className="wf-grow wf-muted">{c.part} slide {c.slide + 1}</span><Muted>{c.look}{c.out ? `, ${c.out}s` : ''}</Muted></div>)}
    <Btn small>+ Add graphic on this slide</Btn>
  </Col>;
}

export function LyricCard({ s, part }: { s: SongState; part: SongPart }) {
  return <Box tally={s.at.code === part.code && 'sel'}>
    <Row center gap={4}><Tag>{part.code}</Tag><b className="wf-grow">{part.name}</b><Muted>{slidesOf(part).length} slides</Muted><Btn small title="Part colour">●</Btn><Btn small onClick={() => s.setOrder([...s.order, part.code])}>+ Arrangement</Btn><Btn small>✕</Btn></Row>
    <div className="wf-col" onClick={() => s.look(part.code)}><Field area={Math.max(3, part.lyrics.split('\n').length)} value={part.lyrics} onChange={v => s.setLyrics(part.code, v)}/></div>
  </Box>;
}

export function Frame({ children }: { children: ReactNode }) {
  return <Screen><Box grow style={{ margin: 20 }}>{children}</Box></Screen>;
}
