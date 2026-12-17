import { Check, Num, Pick, Row, Text } from '../motion-editor/inspector/Fields';

export type StyleSource = { value(key: string): string | undefined; inherited(key: string): string | undefined; set(key: string, value: string | null): void };

const DEFAULTS: Record<string, string> = {
  font: 'Geist', size: '6', weight: '800', italic: 'false', color: '#ffffff', align: 'center', vertical: 'bottom', lineHeight: '1.2', letterSpacing: '0',
  boxColor: '#000000', boxOpacity: '0', border: '0', borderColor: '#ffffff', textShadow: 'false', textOutline: 'false', outlineWidth: '3', outlineColor: '#000000',
};

const effective = (s: StyleSource, key: string) => s.value(key) ?? s.inherited(key) ?? DEFAULTS[key];
const origin = (s: StyleSource, key: string) => s.value(key) !== undefined ? '' : s.inherited(key) !== undefined ? 'layout' : 'default';

function Reset({ s, k, children }: { s: StyleSource; k: string; children: React.ReactNode }) {
  const own = s.value(k) !== undefined;
  return <>{children}{own ? <button className="insp-x" title="Use the inherited value" onClick={() => s.set(k, null)}>×</button> : <span className="le-origin" title="Where this value comes from">{origin(s, k)}</span>}</>;
}

function NumField({ s, k, label, step = 1, min, max }: { s: StyleSource; k: string; label: string; step?: number; min?: number; max?: number }) {
  return <Row label={label}><Reset s={s} k={k}><Num value={Number(effective(s, k))} step={step} min={min} max={max} onChange={v => s.set(k, String(v))}/></Reset></Row>;
}

function PickField({ s, k, label, options }: { s: StyleSource; k: string; label: string; options: readonly string[] }) {
  return <Row label={label}><Reset s={s} k={k}><Pick value={effective(s, k)} options={options} onChange={v => s.set(k, v)}/></Reset></Row>;
}

function ColorField({ s, k, label }: { s: StyleSource; k: string; label: string }) {
  return <Row label={label}><Reset s={s} k={k}><span className="insp-color"><input type="color" value={effective(s, k).slice(0, 7)} onChange={e => s.set(k, e.target.value)}/></span></Reset></Row>;
}

function FlagField({ s, k, label }: { s: StyleSource; k: string; label: string }) {
  return <Row label={label}><Reset s={s} k={k}><Check label="On" value={effective(s, k) === 'true'} onChange={v => s.set(k, String(v))}/></Reset></Row>;
}

export function TextStyle({ s }: { s: StyleSource }) {
  return <>
    <Row label="Font"><Reset s={s} k="font"><Text value={effective(s, 'font')} onChange={v => s.set('font', v)}/></Reset></Row>
    <NumField s={s} k="size" label="Size" step={0.1} min={0.5} max={30}/>
    <NumField s={s} k="weight" label="Weight" step={100} min={100} max={900}/>
    <FlagField s={s} k="italic" label="Italic"/>
    <ColorField s={s} k="color" label="Color"/>
    <PickField s={s} k="align" label="Align" options={['left', 'center', 'right']}/>
    <PickField s={s} k="vertical" label="Anchor" options={['top', 'center', 'bottom']}/>
    <NumField s={s} k="lineHeight" label="Line height" step={0.05} min={0.5} max={3}/>
  </>;
}

export function BoxStyle({ s }: { s: StyleSource }) {
  return <>
    <ColorField s={s} k="boxColor" label="Fill"/>
    <NumField s={s} k="boxOpacity" label="Fill opacity" step={5} min={0} max={100}/>
    <NumField s={s} k="border" label="Border" step={0.5} min={0} max={40}/>
    <ColorField s={s} k="borderColor" label="Border color"/>
  </>;
}

export function EffectStyle({ s }: { s: StyleSource }) {
  return <>
    <FlagField s={s} k="textShadow" label="Shadow"/>
    <FlagField s={s} k="textOutline" label="Outline"/>
    {effective(s, 'textOutline') === 'true' && <><NumField s={s} k="outlineWidth" label="Outline width" step={0.5} min={0.5} max={30}/><ColorField s={s} k="outlineColor" label="Outline color"/></>}
  </>;
}
