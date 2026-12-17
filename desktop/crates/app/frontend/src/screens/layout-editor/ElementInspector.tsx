import { useRef } from 'react';
import type { Build, BuildKind, Element, ImageFit } from '../../api/layout';
import type { MediaFile } from '../../api/models';
import { Num, NumRow, Pick, Row, Section, Text } from '../motion-editor/inspector/Fields';
import { insertToken, kindOf } from '../../layout/ops';
import { TOKENS } from '../../layout/tokens';
import { BoxStyle, EffectStyle, TextStyle, type StyleSource } from './StyleFields';
import type { LayoutEditorState } from './useLayoutEditor';

const BUILDS: { value: BuildKind | 'none'; label: string }[] = [
  { value: 'none', label: 'No build' }, { value: 'fade', label: 'Fade in' }, { value: 'slide_up', label: 'Rise' }, { value: 'slide_down', label: 'Drop' },
  { value: 'slide_left', label: 'From the right' }, { value: 'slide_right', label: 'From the left' }, { value: 'zoom', label: 'Zoom in' }, { value: 'lines', label: 'Line by line (text)' },
];
const permille = (n: number) => Math.round(n * 10);

function Content({ ed, element, images }: { ed: LayoutEditorState; element: Element; images: MediaFile[] }) {
  const area = useRef<HTMLTextAreaElement>(null);
  const c = element.content;
  const set = (content: Element['content']) => ed.patch(element.id, { content });
  if (c.type === 'text') return <>
    <Row label="Text"><textarea ref={area} className="le-text" rows={3} value={c.text} onChange={e => set({ ...c, text: e.target.value })}/></Row>
    <Row label="Add token"><select className="insp-pick" value="" onChange={e => {
      if (!e.target.value) return;
      const placed = insertToken(c.text, e.target.value, area.current?.selectionStart ?? null);
      set({ ...c, text: placed.text });
    }}><option value="">Insert a changing value…</option>{TOKENS.map(t => <option key={t.name} value={t.name}>{t.label} ({`{${t.name}}`})</option>)}</select></Row>
    {c.field !== undefined && <Row label="Field key"><Text value={c.field} onChange={field => set({ ...c, field: field.trim().replace(/[^A-Za-z0-9_.]/g, '') || c.field })}/></Row>}
    <Row label="Fillable"><label className="insp-check"><input type="checkbox" checked={c.field !== undefined} onChange={e => set({ ...c, field: e.target.checked ? `field_${element.id.slice(-4)}` : undefined })}/>Ask for this when the layout is used</label></Row>
  </>;
  if (c.type === 'qr') return <Row label="Link"><Text value={c.data} placeholder="https://" onChange={data => set({ ...c, data })}/></Row>;
  if (c.type === 'image') return <>
    <Row label="Library"><select className="insp-pick" value="" onChange={e => e.target.value && set({ ...c, path: e.target.value })}><option value="">Choose from the media library…</option>{images.filter(m => m.path).map(m => <option key={m.id} value={m.path}>{m.title}</option>)}</select></Row>
    <Row label="Live picture"><select className="insp-pick" value="" onChange={e => e.target.value && set({ ...c, path: e.target.value })}><option value="">Show a slide from a presentation…</option><option value="{slide.image}">The slide on screen</option><option value="{next.image}">The next slide</option></select></Row>
    <Row label="File"><Text value={c.path} placeholder="Path to a picture" onChange={path => set({ ...c, path })}/></Row>
    <Row label="Fit"><Pick<ImageFit> value={c.fit ?? 'contain'} options={['contain', 'cover', 'stretch']} onChange={fit => set({ ...c, fit })}/></Row>
  </>;
  return <NumRow label="Corner radius" value={c.radius ?? 0} min={0} max={500} onChange={radius => set({ ...c, radius })}/>;
}

function Placement({ ed, element }: { ed: LayoutEditorState; element: Element }) {
  const put = (change: Partial<Element>) => ed.patch(element.id, change);
  return <>
    <Row label="Name"><Text value={element.name} onChange={name => put({ name })}/></Row>
    <Row label="Position"><Num value={element.x / 10} step={0.5} label="X" onChange={v => put({ x: permille(v) })}/><Num value={element.y / 10} step={0.5} label="Y" onChange={v => put({ y: permille(v) })}/></Row>
    <Row label="Size"><Num value={element.w / 10} step={0.5} min={1} label="W" onChange={v => put({ w: Math.max(10, permille(v)) })}/><Num value={element.h / 10} step={0.5} min={1} label="H" onChange={v => put({ h: Math.max(10, permille(v)) })}/></Row>
    <NumRow label="Opacity" value={element.opacity ?? 100} step={5} min={0} max={100} onChange={opacity => put({ opacity })}/>
    <NumRow label="Rotation" value={element.rotation ?? 0} step={1} min={-180} max={180} onChange={rotation => put({ rotation })}/>
    <Row label="Locked"><label className="insp-check"><input type="checkbox" checked={!!element.locked} onChange={e => put({ locked: e.target.checked })}/>Keep from moving by accident</label></Row>
  </>;
}

function BuildFields({ ed, element }: { ed: LayoutEditorState; element: Element }) {
  const build = element.build;
  const set = (next: Build | undefined) => ed.patch(element.id, { build: next });
  const textOnly = element.content.type !== 'text';
  return <>
    <Row label="Reveal"><select className="insp-pick" value={build?.kind ?? 'none'} onChange={e => set(e.target.value === 'none' ? undefined : { kind: e.target.value as BuildKind, delayMs: build?.delayMs ?? 0, ms: build?.ms ?? 400 })}>
      {BUILDS.filter(b => !(textOnly && b.value === 'lines')).map(b => <option key={b.value} value={b.value}>{b.label}</option>)}</select></Row>
    {build && <>
      <NumRow label="Start (ms)" value={build.delayMs ?? 0} step={50} min={0} max={10000} onChange={delayMs => set({ ...build, delayMs })}/>
      <NumRow label="Length (ms)" value={build.ms ?? 400} step={50} min={50} max={10000} onChange={ms => set({ ...build, ms })}/>
    </>}
  </>;
}

export default function ElementInspector({ ed, element, images }: { ed: LayoutEditorState; element: Element; images: MediaFile[] }) {
  const source: StyleSource = {
    value: key => element.style?.[key],
    inherited: key => ed.layout.style?.[key],
    set: (key, value) => ed.style(element.id, key, value),
  };
  const kind = kindOf(element);
  const writes = kind === 'text' || kind === 'field';
  return <div className="inspector">
    <Section title="Placement"><Placement ed={ed} element={element}/></Section>
    <Section title="Content"><Content ed={ed} element={element} images={images}/></Section>
    {writes && <Section title="Text style"><TextStyle s={source}/><EffectStyle s={source}/></Section>}
    {(writes || kind === 'shape') && <Section title={kind === 'shape' ? 'Fill and border' : 'Box behind the text'}><BoxStyle s={source}/></Section>}
    <Section title="Build in"><BuildFields ed={ed} element={element}/></Section>
    <div className="le-actions"><button className="insp-remove" onClick={() => ed.duplicate(element.id)}>Duplicate</button><button className="insp-remove" onClick={() => ed.remove(element.id)}>Delete</button></div>
  </div>;
}
