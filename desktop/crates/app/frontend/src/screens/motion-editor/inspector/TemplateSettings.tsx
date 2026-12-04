import type { FieldDef, MotionTemplate } from '../../../api/motion';
import { Num, Row, Section, Text } from './Fields';

export function TemplateSettings({ template: t, onChange }: { template: MotionTemplate; onChange(t: MotionTemplate): void }) {
  const set = (p: Partial<MotionTemplate>) => onChange({ ...t, ...p });
  const fields = t.fields ?? [];
  const setField = (i: number, f: Partial<FieldDef>) => set({ fields: fields.map((x, n) => (n === i ? { ...x, ...f } : x)) });
  return (
    <>
      <Section title="Template">
        <Row label="Name"><Text value={t.name} onChange={(name) => set({ name })} /></Row>
        <Row label="Size">
          <Num value={t.width} label="W" min={1} onChange={(width) => set({ width })} />
          <Num value={t.height} label="H" min={1} onChange={(height) => set({ height })} />
        </Row>
        <Row label="FPS"><Num value={t.fps} min={1} max={240} onChange={(fps) => set({ fps })} /></Row>
        <Row label="In"><Num value={t.durationIn} step={0.05} min={0} onChange={(durationIn) => set({ durationIn })} /></Row>
        <Row label="Out"><Num value={t.durationOut} step={0.05} min={0} onChange={(durationOut) => set({ durationOut })} /></Row>
        <Row label="Update"><Num value={t.durationUpdate ?? 0} step={0.05} min={0} onChange={(durationUpdate) => set({ durationUpdate })} /></Row>
      </Section>
      <Section title="Fields" actions={<button onClick={() => set({ fields: [...fields, { key: `field${fields.length + 1}`, label: 'Field' }] })}>+</button>}>
        {fields.map((f, i) => (
          <div className="insp-card" key={i}>
            <Row label="Key"><Text value={f.key} onChange={(key) => setField(i, { key })} /></Row>
            <Row label="Label"><Text value={f.label} onChange={(label) => setField(i, { label })} /></Row>
            <Row label="Default"><Text value={f.default ?? ''} onChange={(d) => setField(i, { default: d })} /></Row>
            <button className="insp-remove" onClick={() => set({ fields: fields.filter((_, n) => n !== i) })}>Remove</button>
          </div>
        ))}
      </Section>
    </>
  );
}
