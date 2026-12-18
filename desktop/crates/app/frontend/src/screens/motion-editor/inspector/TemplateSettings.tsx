import type { FieldDef, MotionTemplate } from '../../../api/motion';
import { Glyph } from '../glyphs';
import { Num, NumRow, Row, Section, Text } from './Fields';
import { t } from '../../../i18n';

export function TemplateSettings({ template, onChange }: { template: MotionTemplate; onChange(next: MotionTemplate): void }) {
  const set = (p: Partial<MotionTemplate>) => onChange({ ...template, ...p });
  const fields = template.fields ?? [];
  const setField = (i: number, f: Partial<FieldDef>) => set({ fields: fields.map((x, n) => (n === i ? { ...x, ...f } : x)) });
  return (
    <>
      <Section title={t("Template")}>
        <Row label={t("Name")}><Text value={template.name} onChange={(name) => set({ name })} /></Row>
        <Row label={t("Size")}>
          <Num value={template.width} label={t("W")} min={1} onChange={(width) => set({ width })} />
          <Num value={template.height} label={t("H")} min={1} onChange={(height) => set({ height })} />
        </Row>
        <NumRow label={t("FPS")} value={template.fps} min={1} max={240} onChange={(fps) => set({ fps })} />
        <NumRow label={t("In length")} value={template.durationIn} step={0.05} min={0} onChange={(durationIn) => set({ durationIn })} />
        <NumRow label={t("Out length")} value={template.durationOut} step={0.05} min={0} onChange={(durationOut) => set({ durationOut })} />
        <NumRow label={t("Update length")} value={template.durationUpdate ?? 0} step={0.05} min={0} onChange={(durationUpdate) => set({ durationUpdate })} />
      </Section>
      <Section title={t("Fields")} actions={<button className="insp-add" onClick={() => set({ fields: [...fields, { key: `field${fields.length + 1}`, label: 'Field' }] })}><Glyph name="plus" size={13}/>{t("Add field")}</button>}>
        {fields.map((f, i) => (
          <div className="insp-card" key={i}>
            <Row label={t("Key")}><Text value={f.key} onChange={(key) => setField(i, { key })} /></Row>
            <Row label={t("Label")}><Text value={f.label} onChange={(label) => setField(i, { label })} /></Row>
            <Row label={t("Default")}><Text value={f.default ?? ''} onChange={(d) => setField(i, { default: d })} /></Row>
            <button className="insp-remove" onClick={() => set({ fields: fields.filter((_, n) => n !== i) })}>{t("Remove")}</button>
          </div>
        ))}
      </Section>
    </>
  );
}
