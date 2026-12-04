import type { Layer, LayerKind, ShapePath, TextAlign } from '../../../api/motion';
import { Check, Num, NumRow, Pick, Row, Section, Text } from './Fields';
import { PropRow } from './PropRow';
import type { LayerCtx } from './props';

export function ShapeEditor({ path, onChange }: { path: ShapePath; onChange(p: ShapePath): void }) {
  const type = path.type === 'path' ? 'rect' : path.type;
  return (
    <>
      <Row label="Shape"><Pick value={type} options={['rect', 'ellipse'] as const} onChange={(t) => onChange(t === 'rect' ? { type: 'rect', w: 'w' in path ? path.w : 100, h: 'h' in path ? path.h : 100 } : { type: 'ellipse', w: 'w' in path ? path.w : 100, h: 'h' in path ? path.h : 100 })} /></Row>
      {path.type !== 'path' && (
        <Row label="Size">
          <Num value={path.w} label="W" onChange={(w) => onChange({ ...path, w })} />
          <Num value={path.h} label="H" onChange={(h) => onChange({ ...path, h })} />
        </Row>
      )}
      {path.type === 'rect' && <NumRow label="Radius" value={path.radius ?? 0} min={0} onChange={(radius) => onChange({ ...path, radius })} />}
    </>
  );
}

export function LayerKindSettings({ ctx, fields }: { ctx: LayerCtx; fields: string[] }) {
  const { layer, onLayer } = ctx;
  const k = layer.kind;
  const set = (p: Partial<LayerKind>) => onLayer({ ...layer, kind: { ...k, ...p } as LayerKind });
  const common = (l: Layer) => (
    <Row label="Name"><Text value={l.name} onChange={(name) => onLayer({ ...l, name })} /></Row>
  );
  return (
    <Section title={`${k.kind.charAt(0).toUpperCase()}${k.kind.slice(1)} layer`}>
      {common(layer)}
      <Row label="Time">
        <Num value={layer.inPoint} step={0.05} label="In" onChange={(inPoint) => onLayer({ ...layer, inPoint })} />
        <Num value={layer.outPoint} step={0.05} label="Out" onChange={(outPoint) => onLayer({ ...layer, outPoint })} />
      </Row>
      {k.kind === 'text' && (
        <>
          <Row label="Field">
            <select className="insp-pick" value={k.field} onChange={(e) => set({ field: e.target.value })}>
              {!fields.includes(k.field) && <option value={k.field}>{k.field}</option>}
              {fields.map((f) => <option key={f} value={f}>{f}</option>)}
            </select>
          </Row>
          <Row label="Font"><Text value={k.font} onChange={(font) => set({ font })} /></Row>
          <NumRow label="Size" value={k.size} min={1} onChange={(size) => set({ size })} />
          <NumRow label="Weight" value={k.weight} step={100} min={100} max={900} onChange={(weight) => set({ weight })} />
          <Row label="Style"><Check label="Italic" value={!!k.italic} onChange={(italic) => set({ italic })} /></Row>
          <Row label="Align"><Pick<TextAlign> value={k.align ?? 'left'} options={['left', 'center', 'right']} onChange={(align) => set({ align })} /></Row>
          <NumRow label="Line height" value={k.lineHeight ?? 1.2} step={0.05} min={0} onChange={(lineHeight) => set({ lineHeight })} />
          <NumRow label="Box width" value={k.boxWidth ?? 0} min={0} onChange={(boxWidth) => set({ boxWidth: boxWidth || undefined })} />
          <PropRow ctx={ctx} path="kind.color" label="Color" kind="color" />
          <PropRow ctx={ctx} path="kind.tracking" label="Tracking" kind="number" step={0.1} />
        </>
      )}
      {k.kind === 'shape' && (
        <>
          <ShapeEditor path={k.path} onChange={(path) => set({ path })} />
          <PropRow ctx={ctx} path="kind.fill" label="Fill" kind="color" />
        </>
      )}
      {k.kind === 'solid' && (
        <>
          <Row label="Size">
            <Num value={k.w} label="W" onChange={(w) => set({ w })} />
            <Num value={k.h} label="H" onChange={(h) => set({ h })} />
          </Row>
          <PropRow ctx={ctx} path="kind.color" label="Color" kind="color" />
        </>
      )}
      {k.kind === 'image' && <Row label="Source"><Text value={k.src} onChange={(src) => set({ src })} /></Row>}
    </Section>
  );
}
