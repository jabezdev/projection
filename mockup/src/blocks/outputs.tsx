import type { ReactNode } from 'react';
import { Btn, Col, Grid, Output, Pop, Row, Select, Tag } from '../kit';
import { clock, layers, type Operator } from '../data/operator';

function picture(op: Operator) {
  if (op.display === 'black') return <b>BLACK</b>;
  if (op.display === 'logo') return <b>LOGO</b>;
  const words = op.cleared.words ? null : op.onAirSlide?.text;
  return <Col center gap={4}>
    {words ? words.split('\n').map((line, i) => <span key={i}>{line}</span>) : <i>no words</i>}
    {op.graphic && !op.cleared.graphics && <Tag>graphic: {op.graphic}</Tag>}
    {!op.cleared.background && <span className="wf-muted">background</span>}
  </Col>;
}

export function ProjectionPreview({ op, w }: { op: Operator; w?: number | string }) {
  return <Col gap={2} w={w}>
    <Output name={op.frozen ? 'PROJECTION, FROZEN' : 'PROJECTION'}>{picture(op)}</Output>
    {op.frozen && op.waiting && <span className="wf-muted">Ready after unfreeze: {op.waiting.itemId} #{op.waiting.index + 1}</span>}
  </Col>;
}

export function ConfidencePreview({ op, w, ratio }: { op: Operator; w?: number | string; ratio?: string }) {
  return <Output name="CONFIDENCE" w={w} ratio={ratio}>
    <span style={{ position: 'absolute', top: 4, right: 6, fontSize: 10 }}>10:42, {op.timer ? clock(op.timer.left) : '–:––'}</span>
    <Col gap={2}>
      <b>{op.onAirSlide?.text.split('\n')[0] ?? '—'}</b>
      <span className="wf-muted">next: {op.nextSlide?.text.split('\n')[0] ?? 'end'}</span>
    </Col>
    {op.message.shown && <span className="is-air" style={{ position: 'absolute', left: 0, right: 0, bottom: 0, fontSize: 10, padding: 2 }}>{op.message.text}</span>}
  </Output>;
}

const KeyGrid = ({ children }: { children: ReactNode }) => <Grid cols={5} gap={4}>{children}</Grid>;

export function ProjectionKeys({ op, vertical, big }: { op: Operator; vertical?: boolean; big?: boolean }) {
  const Wrap = vertical ? Col : big ? KeyGrid : Row;
  return <Wrap gap={4} wrap={!vertical}>
    <Btn big={big} on={op.display === 'logo'} kbd="L" onClick={() => op.setDisplay('logo')}>Logo</Btn>
    <Btn big={big} on={op.display === 'black'} kbd="B" onClick={() => op.setDisplay('black')}>Black</Btn>
    <Btn big={big} kbd="F1" onClick={op.clearAll}>Clear</Btn>
    <Btn big={big} kbd="⇧F1" disabled={!op.canRestore} onClick={op.restore}>Restore</Btn>
    <Btn big={big} on={op.frozen} kbd="F8" onClick={op.toggleFreeze}>{op.frozen ? 'Unfreeze' : 'Freeze'}</Btn>
  </Wrap>;
}

export function LayerKeys({ op, vertical }: { op: Operator; vertical?: boolean }) {
  const Wrap = vertical ? Col : Row;
  return <Wrap gap={4} wrap={!vertical}>
    {layers.map(([layer, label, key]) => <Btn key={layer} small tally={op.cleared[layer] && 'off'} kbd={key} onClick={() => op.toggleLayer(layer)}>{label}</Btn>)}
  </Wrap>;
}

export function ScreenSwitch({ op, name, aspect, onAspect }: { op: Operator; name: 'projection' | 'confidence'; aspect?: string; onAspect?: (aspect: string) => void }) {
  return <Row gap={0}>
    <Btn small on={op.screens[name]} onClick={() => op.toggleScreen(name)}>{op.screens[name] ? 'On' : 'Off'}</Btn>
    <Pop label="▾" right small>
      <Select label="Display" options={['Display 2 (HDMI)', 'Display 3 (DP)']}/>
      <Select label="Size" options={['Fullscreen', 'Window 1280 × 720']}/>
      <Select label="Aspect ratio" options={['4:3', '16:9', '16:10', '21:9']} value={aspect} onChange={onAspect}/>
    </Pop>
  </Row>;
}
