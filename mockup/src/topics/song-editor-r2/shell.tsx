import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Muted, Output, Pop, Row, Screen, Segmented, Select, Spacer, Tag } from '../../kit';
import { backgrounds, partKinds } from '../../data/library';

const paste = `Morning light is breaking through
Every shadow made new
Here we stand with open hands
Waiting on the One who stands

Lift our eyes, the night is gone
Lift our voice in one new song

Rise, rise, the dawn has come
Sing, sing to the Holy One
Rise, rise, the dawn has come
Sing to the Holy One

Every burden laid to rest
In Your mercy we are blessed
Every sorrow turned to praise
Every night to endless days

Lift our eyes, the night is gone
Lift our voice in one new song

Rise, rise, the dawn has come
Sing, sing to the Holy One
Rise, rise, the dawn has come
Sing to the Holy One

[Bridge]
You are faithful, You are near
You are faithful, we are here

Rise, rise, the dawn has come
Sing, sing to the Holy One
Rise, rise, the dawn has come
Sing to the Holy One`;

export type Block = { code: string; kind: string; why: string; lines: string[]; slides: string[] };
export type Cue = { id: string; label: string; code: string; slide: number; line: number; look: string; out: number };
export const looks = ['Bold sweep', 'Glow word', 'Stamp', 'Lower third', 'Split reveal'];
const codeOf: Record<string, string> = { Verse: 'V', 'Pre-chorus': 'PC', Chorus: 'C', Bridge: 'B', Intro: 'I', Outro: 'O', Tag: 'T', Other: 'P' };

export function parse(text: string, perSlide: number): Block[] {
  const raw = text.split(/\n\s*\n/).map(b => b.split('\n').filter(l => l.trim()));
  const body = raw.map(ls => /^\[.+\]$/.test(ls[0] ?? '') ? ls.slice(1) : ls);
  const key = (i: number) => body[i]?.join('\n') ?? '';
  const seen = (i: number) => body.filter((_, j) => key(j) === key(i)).length;
  const chorus = body.findIndex((_, i) => seen(i) === Math.max(...body.map((_, j) => seen(j))));
  const verses: string[] = [];
  return raw.map((ls, i) => {
    const heading = /^\[(.+)\]$/.exec(ls[0] ?? '')?.[1];
    let kind = heading ?? 'Verse', why = heading ? 'from heading' : 'new words';
    if (!heading && key(i) === key(chorus)) { kind = 'Chorus'; why = `repeats ${seen(i)}×`; }
    else if (!heading && seen(i) > 1 && key(i + 1) === key(chorus)) { kind = 'Pre-chorus'; why = 'always before the chorus'; }
    else if (!heading && seen(i) === 1 && body.slice(0, i).filter((_, j) => key(j) === key(chorus)).length >= 2) { kind = 'Bridge'; why = 'new, after 2nd chorus'; }
    if (kind === 'Verse' && !verses.includes(key(i))) verses.push(key(i));
    const code = kind === 'Verse' ? `V${verses.indexOf(key(i)) + 1}` : codeOf[kind.replace(/ \d+$/, '')] ?? kind[0];
    const slides = Array.from({ length: Math.ceil(body[i].length / perSlide) }, (_, s) => body[i].slice(s * perSlide, s * perSlide + perSlide).join('\n'));
    return { code, kind, why, lines: body[i], slides };
  });
}

export function useSheet() {
  const [text, setText] = useState(paste);
  const [perSlide, setPerSlide] = useState('2');
  const blocks = parse(text, Number(perSlide));
  const parts = blocks.filter((b, i) => blocks.findIndex(x => x.code === b.code) === i);
  const [typed, setTyped] = useState<string | null>(null);
  const order = (typed ?? blocks.map(b => b.code).join(' ')).split(/\s+/).filter(Boolean);
  const [at, setAt] = useState({ code: 'C', slide: 0 });
  const [cues, setCues] = useState<Cue[]>([{ id: 'rise', label: 'RISE', code: 'C', slide: 0, line: 0, look: 'Bold sweep', out: 6 }, { id: 'faith', label: 'FAITHFUL', code: 'B', slide: 0, line: 0, look: 'Glow word', out: 0 }]);
  const [sel, setSel] = useState<string | null>('rise');
  const part = parts.find(p => p.code === at.code) ?? parts[0];
  const slide = Math.max(0, Math.min(at.slide, part.slides.length - 1));
  const strip = order.flatMap(code => parts.find(p => p.code === code)?.slides.map((t, s) => ({ code, slide: s, text: t })) ?? []);
  const cueAt = (code: string, s: number) => cues.find(c => c.code === code && c.slide === s);
  return {
    text, setText, perSlide, setPerSlide, blocks, parts, order, setOrder: (o: string) => setTyped(o), typed: typed !== null,
    at: { code: part.code, slide }, part, slideText: part.slides[slide] ?? '', strip, cues, cueAt, sel, cue: cues.find(c => c.id === sel) ?? null,
    look: (code: string, s = 0) => { setAt({ code, slide: s }); setSel(cueAt(code, s)?.id ?? null); },
    setSel, patch: (id: string, p: Partial<Cue>) => setCues(cs => cs.map(c => c.id === id ? { ...c, ...p } : c)),
    add: () => { const id = `g${cues.length}`; setCues([...cues, { id, label: 'WORD', code: part.code, slide, line: 0, look: looks[0], out: 0 }]); setSel(id); },
    remove: (id: string) => { setCues(cs => cs.filter(c => c.id !== id)); setSel(null); },
  };
}
export type Sheet = ReturnType<typeof useSheet>;

export function Frame({ s, children, extra }: { s: Sheet; children: ReactNode; extra?: ReactNode }) {
  return <Screen><Box grow style={{ margin: 16 }}>
    <Row center gap={6} style={{ borderBottom: '1.5px solid #111', paddingBottom: 6 }}>
      <b>Morning Light</b><Muted>{s.parts.length} parts, {s.strip.length} slides, {s.cues.length} graphics</Muted><Spacer/>{extra}
      <Pop label="Credits ▾" right><Field label="Authors" value="A. Rivera"/><Field label="CCLI" value="7012345"/><Field label="Key" value="G"/><Field label="Copyright" value="© 2021 Open Hands Music"/><Field label="Publisher, Year" value="Open Hands, 2021"/></Pop>
      <Btn small title="Undo">↶</Btn><Btn small title="Redo">↷</Btn><Btn>Cancel</Btn><Btn on>Save song</Btn>
    </Row>
    {children}
  </Box></Screen>;
}

export function Found({ s, w = 150 }: { s: Sheet; w?: number }) {
  return <Col w={w} gap={3}>
    <Muted>FOUND</Muted>
    {s.blocks.map((b, i) => <div key={i} className="wf-col" style={{ gap: 0, cursor: 'pointer' }} onClick={() => s.look(b.code)}>
      <Row center gap={2}><Pop label={`${b.code} ▾`} small>{partKinds.map(k => <Btn key={k} small wide>{k}</Btn>)}</Pop><b className="wf-grow">{b.kind}</b>{s.cues.some(c => c.code === b.code) && <span>✦</span>}</Row>
      <Muted>{b.why}, {b.slides.length} sl</Muted>
    </div>)}
  </Col>;
}

export function SheetText({ s, rows = 24 }: { s: Sheet; rows?: number }) {
  return <Col grow gap={4}>
    <Row center gap={6}><b>Lyrics</b><Muted>Paste anything. Blank line = new part. [Heading] forces a kind.</Muted><Spacer/><Muted>Lines per slide</Muted><Segmented options={['1', '2', '3', '4']} value={s.perSlide} onChange={s.setPerSlide}/></Row>
    <Field grow area={rows} value={s.text} onChange={s.setText}/>
  </Col>;
}

export function Order({ s }: { s: Sheet }) {
  return <Row wrap center gap={2}>
    <Muted>Order {s.typed ? '(yours)' : '(as pasted)'}</Muted>
    {s.order.map((c, i) => <Btn key={i} small tally={s.at.code === c && 'sel'} onClick={() => s.look(c)}>{c}</Btn>)}
    <Field value={s.order.join(' ')} onChange={s.setOrder}/>
  </Row>;
}

export function Canvas({ s, size = 26, hint = true, graphics = true }: { s: Sheet; size?: number; hint?: boolean; graphics?: boolean }) {
  const cue = graphics ? s.cueAt(s.at.code, s.at.slide) : undefined;
  return <Col gap={2}>
    <Output name={`${s.at.code}/${s.at.slide + 1}, Sunrise loop`}>
      {cue && <div onClick={() => s.setSel(cue.id)} contentEditable suppressContentEditableWarning style={{ position: 'absolute', inset: '18% 12%', display: 'grid', placeItems: 'center', fontSize: size * 2.4, fontWeight: 900, color: '#bbb', border: s.sel === cue.id ? '2px dashed #111' : '1px dashed #bbb', cursor: 'text' }}>{cue.label}</div>}
      <span style={{ position: 'relative', whiteSpace: 'pre-line', fontSize: size, fontWeight: 700 }}>{s.slideText}</span>
    </Output>
    {hint && <Row gap={4}><Muted>{cue ? `✦ ${cue.label}, ${cue.look}, click the word to type on it` : 'No graphic on this slide'}</Muted><Spacer/>{!cue && <Btn small onClick={s.add}>+ ✦ Graphic here</Btn>}</Row>}
  </Col>;
}

export function GraphicProps({ s }: { s: Sheet }) {
  const c = s.cue;
  if (!c) return <Col gap={4}><Muted>Select a ✦ or add one on the slide.</Muted><Btn small onClick={s.add}>+ ✦ Graphic on {s.at.code},{s.at.slide + 1}</Btn></Col>;
  const lines = s.part.slides[c.slide]?.split('\n') ?? [];
  return <Col gap={4}>
    <Row center gap={4}><b className="wf-grow">✦ {c.label}</b><Btn small>▶ Play</Btn><Btn small onClick={() => s.remove(c.id)}>Delete</Btn></Row>
    <Row wrap gap={2}>{looks.map(l => <Btn key={l} small on={c.look === l} onClick={() => s.patch(c.id, { look: l })}>{l}</Btn>)}<Btn small>Edit look…</Btn></Row>
    <Field label="Words" value={c.label} onChange={label => s.patch(c.id, { label })}/>
    <Select label="Fires under line" options={lines.map((l, i) => `${i + 1}. ${l}`)}/>
    <Row center gap={4}><Muted>Auto-out</Muted><Segmented options={['Off', '4s', '6s', '10s']} value={c.out ? `${c.out}s` : 'Off'} onChange={v => s.patch(c.id, { out: v === 'Off' ? 0 : parseInt(v) })}/></Row>
  </Col>;
}

export function Filmstrip({ s, h = 92 }: { s: Sheet; h?: number }) {
  return <Row gap={4} scroll h={h} style={{ borderTop: '1.5px solid #111', paddingTop: 4 }}>
    {s.strip.map((x, i) => <Col key={i} w={130} gap={0} style={{ cursor: 'pointer' }} className={s.at.code === x.code && s.at.slide === x.slide ? 'is-sel' : undefined}>
      <div onClick={() => s.look(x.code, x.slide)}><Output name={`${x.code}/${x.slide + 1}${s.cueAt(x.code, x.slide) ? ' ✦' : ''}`}><span style={{ fontSize: 8, whiteSpace: 'pre-line' }}>{x.text}</span></Output></div>
    </Col>)}
  </Row>;
}

export const BackgroundPick = () => <Select label="Background" options={backgrounds} value="Sunrise loop"/>;
export const PartTag = ({ code }: { code: string }) => <Tag>{code}</Tag>;
