import type { Effect } from '../../../api/motion';
import { Section } from './Fields';
import { MenuButton } from './Menu';
import { CardHead } from './CardHead';
import { PropRow, type PropKind } from './PropRow';
import { move } from './list';
import type { LayerCtx } from './props';
import { t } from '../../../i18n';

type Param = { key: string; label: string; kind: PropKind; step?: number };

const DEFS: Record<Effect['type'], { label: string; make(): Effect; params: Param[] }> = {
  glow: { label: t("Glow"), make: () => ({ type: 'glow', radius: 20, intensity: 1, color: [1, 1, 1, 1] }), params: [{ key: 'radius', label: t("Radius"), kind: 'number' }, { key: 'intensity', label: t("Intensity"), kind: 'number', step: 0.05 }, { key: 'color', label: t("Color"), kind: 'color' }] },
  blur: { label: t("Blur"), make: () => ({ type: 'blur', radius: 8 }), params: [{ key: 'radius', label: t("Radius"), kind: 'number' }] },
  dropShadow: { label: t("Drop shadow"), make: () => ({ type: 'dropShadow', offset: [0, 6], radius: 10, color: [0, 0, 0, 1], opacity: 0.6 }), params: [{ key: 'offset', label: t("Offset"), kind: 'vec2' }, { key: 'radius', label: t("Radius"), kind: 'number' }, { key: 'color', label: t("Color"), kind: 'color' }, { key: 'opacity', label: t("Opacity"), kind: 'number', step: 0.05 }] },
  stroke: { label: t("Stroke"), make: () => ({ type: 'stroke', width: 2, color: [1, 1, 1, 1] }), params: [{ key: 'width', label: t("Width"), kind: 'number', step: 0.5 }, { key: 'color', label: t("Color"), kind: 'color' }] },
  gradientFill: { label: t("Gradient fill"), make: () => ({ type: 'gradientFill', from: [1, 1, 1, 1], to: [1, 0.85, 0.2, 1], angle: 90 }), params: [{ key: 'from', label: t("From"), kind: 'color' }, { key: 'to', label: t("To"), kind: 'color' }, { key: 'angle', label: t("Angle"), kind: 'number' }] },
  tint: { label: t("Tint"), make: () => ({ type: 'tint', color: [1, 0.85, 0.2, 1], amount: 1 }), params: [{ key: 'color', label: t("Color"), kind: 'color' }, { key: 'amount', label: t("Amount"), kind: 'number', step: 0.05 }] },
};

export function EffectsSection({ ctx }: { ctx: LayerCtx }) {
  const { layer, onLayer } = ctx;
  const list = layer.effects ?? [];
  const save = (e: Effect[]) => onLayer({ ...layer, effects: e });
  return (
    <Section
      title={t("Effects")}
      actions={<MenuButton label={t("Add effect")} items={(Object.keys(DEFS) as Effect['type'][]).map((k) => ({ key: k, label: DEFS[k].label }))} onPick={(k) => save([...list, DEFS[k as Effect['type']].make()])} />}
    >
      {list.map((fx, i) => (
        <div className="insp-card" key={i}>
          <CardHead title={DEFS[fx.type].label} onUp={() => save(move(list, i, -1))} onDown={() => save(move(list, i, 1))} onRemove={() => save(list.filter((_, n) => n !== i))} />
          {DEFS[fx.type].params.map((p) => (
            <PropRow key={p.key} ctx={ctx} path={`effects.${i}.${p.key}`} label={p.label} kind={p.kind} step={p.step} />
          ))}
        </div>
      ))}
    </Section>
  );
}
