import type { BlendMode, Mask, MatteMode } from '../../../api/motion';
import { Check, Pick, Row, Section } from './Fields';
import { ShapeEditor } from './LayerKindSettings';
import { PropRow } from './PropRow';
import { CardHead } from './CardHead';
import { Glyph } from '../glyphs';
import type { LayerCtx } from './props';
import { t } from '../../../i18n';

const BLENDS: BlendMode[] = ['normal', 'add', 'screen', 'multiply', 'overlay'];
const MATTES: MatteMode[] = ['alpha', 'alphaInverted', 'luma', 'lumaInverted'];

export function MasksSection({ ctx }: { ctx: LayerCtx }) {
  const { layer, onLayer } = ctx;
  const list = layer.masks ?? [];
  const save = (m: Mask[]) => onLayer({ ...layer, masks: m });
  const patch = (i: number, p: Partial<Mask>) => save(list.map((m, n) => (n === i ? { ...m, ...p } : m)));
  return (
    <Section title={t("Masks")} actions={<button className="insp-add" onClick={() => save([...list, { path: { type: 'rect', w: 200, h: 100 }, feather: 0, opacity: 1 }])}><Glyph name="plus" size={13}/>{t("Add mask")}</button>}>
      {list.map((m, i) => (
        <div className="insp-card" key={i}>
          <CardHead title={t("Mask {v}", { v: i + 1 })} onRemove={() => save(list.filter((_, n) => n !== i))} />
          <ShapeEditor path={m.path} onChange={(path) => patch(i, { path })} />
          <PropRow ctx={ctx} path={`masks.${i}.feather`} label={t("Feather")} kind="number" />
          <PropRow ctx={ctx} path={`masks.${i}.opacity`} label={t("Opacity")} kind="number" step={0.01} min={0} max={1} />
          <Row label={t("Invert")}><Check label={t("Inverted")} value={!!m.inverted} onChange={(inverted) => patch(i, { inverted })} /></Row>
        </div>
      ))}
    </Section>
  );
}

export function CompositingSection({ ctx, others }: { ctx: LayerCtx; others: { id: string; name: string }[] }) {
  const { layer, onLayer } = ctx;
  return (
    <Section title={t("Compositing")}>
      <Row label={t("Blend")}><Pick value={layer.blend ?? 'normal'} options={BLENDS} onChange={(blend) => onLayer({ ...layer, blend })} /></Row>
      <Row label={t("Matte")}>
        <select className="insp-pick" value={layer.matte?.layer ?? ''} onChange={(e) => onLayer({ ...layer, matte: e.target.value ? { layer: e.target.value, mode: layer.matte?.mode ?? 'alpha' } : undefined })}>
          <option value="">{t("None")}</option>
          {others.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}
        </select>
      </Row>
      {layer.matte && <Row label={t("Mode")}><Pick value={layer.matte.mode} options={MATTES} onChange={(mode) => onLayer({ ...layer, matte: { ...layer.matte!, mode } })} /></Row>}
      <Row label={t("Motion blur")}><Check label={t("Enabled")} value={!!layer.motionBlur} onChange={(motionBlur) => onLayer({ ...layer, motionBlur })} /></Row>
    </Section>
  );
}
