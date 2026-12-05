import { useState, type CSSProperties, type ReactNode } from 'react';
import { Btn, Col, Muted, Output, Row, Segmented, Select, Spacer, Tabs, Toggle } from '../../kit';
import { Frame, type Sheet } from '../song-editor-r2/shell';

export type Look = { font: string; weight: string; size: number; caps: boolean; colour: string; outline: boolean; glow: boolean; shadow: boolean; box: boolean; place: string; transition: string };
export const fonts = ['Inter', 'Montserrat', 'Merriweather', 'Bebas Neue', 'Source Serif'];
const base: Look = { font: 'Inter', weight: 'Bold', size: 64, caps: false, colour: 'White', outline: false, glow: false, shadow: true, box: false, place: 'Middle', transition: 'Fade' };
export const themes: { name: string; mine?: boolean; look: Look }[] = [
  { name: 'Clean', look: base },
  { name: 'Bold caps', look: { ...base, font: 'Bebas Neue', size: 80, caps: true } },
  { name: 'Lower third', look: { ...base, size: 48, place: 'Lower', box: true } },
  { name: 'Hymn', look: { ...base, font: 'Merriweather', weight: 'Regular', shadow: false } },
  { name: 'Boxed', look: { ...base, box: true, outline: true } },
  { name: 'Youth night', mine: true, look: { ...base, font: 'Montserrat', caps: true, glow: true, place: 'Top' } },
];
export const DEFAULT_THEME = 'Clean';

export function useLook(start = 'Bold caps', initial: Partial<Look> = { size: 72 }) {
  const [theme, setTheme] = useState(start);
  const [over, setOver] = useState<Partial<Look>>(initial);
  const t = themes.find(x => x.name === theme)!.look;
  return {
    theme, setTheme: (n: string) => { setTheme(n); setOver({}); }, over, look: { ...t, ...over } as Look, base: t,
    set: <K extends keyof Look>(k: K, v: Look[K]) => setOver(o => ({ ...o, [k]: v })),
    reset: (k?: keyof Look) => setOver(o => { if (!k) return {}; const n = { ...o }; delete n[k]; return n; }),
    edited: Object.keys(over).length,
  };
}
export type LookState = ReturnType<typeof useLook>;

const family = (f: string) => /Serif|Merri/.test(f) ? 'Georgia, serif' : f === 'Bebas Neue' ? 'Impact, sans-serif' : 'system-ui, sans-serif';
const place: Record<string, CSSProperties> = { Top: { top: '8%' }, Middle: { top: '50%', transform: 'translateY(-50%)' }, Lower: { bottom: '8%' } };

export function textStyle(l: Look, scale = 0.3): CSSProperties {
  return {
    position: 'absolute', left: '6%', right: '6%', ...place[l.place], whiteSpace: 'pre-line', textAlign: 'center', zIndex: 2,
    fontFamily: family(l.font), fontWeight: l.weight === 'Bold' ? 800 : 400, fontSize: l.size * scale, textTransform: l.caps ? 'uppercase' : 'none', lineHeight: 1.15,
    ...(l.box && { border: '1.5px solid #111', padding: 6, background: '#fff' }), ...(l.outline && { WebkitTextStroke: '0.6px #111' }),
    ...(l.shadow && { textShadow: '2px 2px 0 #bbb' }), ...(l.glow && { textShadow: '0 0 6px #999' }),
  };
}

export function Slide({ look, text, name = 'Projection, Sunrise loop', scale, children }: { look: Look; text: string; name?: string; scale?: number; children?: ReactNode }) {
  return <Output name={name}>{children}<span style={textStyle(look, scale)}>{text}</span></Output>;
}

const dot = (on: boolean) => on ? ' •' : '';

export function LookControls({ lk, compact, note = '• = changed for this song only' }: { lk: LookState; compact?: boolean; note?: string }) {
  const { look: l, over, set } = lk;
  const o = (k: keyof Look) => dot(k in over);
  return <Col gap={6}>
    <b>Text</b>
    <Select label={`Font${o('font')}`} options={fonts} value={l.font} onChange={v => set('font', v)}/>
    <Row center gap={4}><Muted>Weight{o('weight')}</Muted><Segmented options={['Regular', 'Bold']} value={l.weight} onChange={v => set('weight', v)}/><Spacer/><Toggle label={`Caps${o('caps')}`} on={l.caps} onChange={v => set('caps', v)}/></Row>
    <Row center gap={4}><Muted>Size{o('size')}</Muted><Btn small onClick={() => set('size', l.size - 4)}>−</Btn><b>{l.size}</b><Btn small onClick={() => set('size', l.size + 4)}>+</Btn></Row>
    {!compact && <>
      <b>Colour and edges</b>
      <Select label={`Text colour${o('colour')}`} options={['White', 'Cream', 'Yellow', 'Black']} value={l.colour} onChange={v => set('colour', v)}/>
      <Row wrap gap={8}><Toggle label={`Outline${o('outline')}`} on={l.outline} onChange={v => set('outline', v)}/><Toggle label={`Glow${o('glow')}`} on={l.glow} onChange={v => set('glow', v)}/><Toggle label={`Shadow${o('shadow')}`} on={l.shadow} onChange={v => set('shadow', v)}/><Toggle label={`Box${o('box')}`} on={l.box} onChange={v => set('box', v)}/></Row>
    </>}
    <b>Placement and transition</b>
    <Row center gap={4}><Muted>Place{o('place')}</Muted><Segmented options={['Top', 'Middle', 'Lower']} value={l.place} onChange={v => set('place', v)}/></Row>
    <Row center gap={4}><Muted>Transition{o('transition')}</Muted><Segmented options={['Cut', 'Fade', 'Slide']} value={l.transition} onChange={v => set('transition', v)}/></Row>
    {note && <Muted>{note}</Muted>}
  </Col>;
}

export function SaveBar({ lk }: { lk: LookState }) {
  return <Row center gap={4} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
    <Muted>{lk.edited ? `“${lk.theme}” + ${lk.edited} change${lk.edited > 1 ? 's' : ''} for this song` : `Using “${lk.theme}” as is`}</Muted><Spacer/>
    <Btn small disabled={!lk.edited} onClick={() => lk.reset()}>Reset</Btn><Btn small disabled={!lk.edited}>Save into “{lk.theme}”</Btn><Btn small>Save as new theme…</Btn>
  </Row>;
}

export const pages = ['1, Words', '2, Look', '3, Graphics'];

export function Editor({ s, page, children }: { s: Sheet; page: 0 | 1 | 2; children: ReactNode }) {
  return <Frame s={s} extra={<Tabs tabs={pages} active={pages[page]} onChange={() => {}}/>}>
    {children}
    <Row gap={6}><Btn>‹ {pages[page - 1] ?? ''}</Btn><Spacer/>{page < 2 && <Btn on>Next: {pages[page + 1]} ›</Btn>}</Row>
  </Frame>;
}
