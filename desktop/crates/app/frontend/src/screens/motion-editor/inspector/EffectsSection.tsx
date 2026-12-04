import type { Effect } from '../../../api/motion';
import { Section } from './Fields';
import { PropRow, type PropKind } from './PropRow';
import { move } from './list';
import type { LayerCtx } from './props';

type Param = { key: string; label: string; kind: PropKind; step?: number };

const DEFS: Record<Effect['type'], { label: string; make(): Effect; params: Param[] }> = {
  glow: { label: 'Glow', make: () => ({ type: 'glow', radius: 20, intensity: 1, color: [1, 1, 1, 1] }), params: [{ key: 'radius', label: 'Radius', kind: 'number' }, { key: 'intensity', label: 'Intensity', kind: 'number', step: 0.05 }, { key: 'color', label: 'Color', kind: 'color' }] },
  blur: { label: 'Blur', make: () => ({ type: 'blur', radius: 8 }), params: [{ key: 'radius', label: 'Radius', kind: 'number' }] },
  dropShadow: { label: 'Drop shadow', make: () => ({ type: 'dropShadow', offset: [0, 6], radius: 10, color: [0, 0, 0, 1], opacity: 0.6 }), params: [{ key: 'offset', label: 'Offset', kind: 'vec2' }, { key: 'radius', label: 'Radius', kind: 'number' }, { key: 'color', label: 'Color', kind: 'color' }, { key: 'opacity', label: 'Opacity', kind: 'number', step: 0.05 }] },
  stroke: { label: 'Stroke', make: () => ({ type: 'stroke', width: 2, color: [1, 1, 1, 1] }), params: [{ key: 'width', label: 'Width', kind: 'number', step: 0.5 }, { key: 'color', label: 'Color', kind: 'color' }] },
  gradientFill: { label: 'Gradient fill', make: () => ({ type: 'gradientFill', from: [1, 1, 1, 1], to: [1, 0.85, 0.2, 1], angle: 90 }), params: [{ key: 'from', label: 'From', kind: 'color' }, { key: 'to', label: 'To', kind: 'color' }, { key: 'angle', label: 'Angle', kind: 'number' }] },
  tint: { label: 'Tint', make: () => ({ type: 'tint', color: [1, 0.85, 0.2, 1], amount: 1 }), params: [{ key: 'color', label: 'Color', kind: 'color' }, { key: 'amount', label: 'Amount', kind: 'number', step: 0.05 }] },
};

export function EffectsSection({ ctx }: { ctx: LayerCtx }) {
  const { layer, onLayer } = ctx;
  const list = layer.effects ?? [];
  const save = (e: Effect[]) => onLayer({ ...layer, effects: e });
  return (
    <Section
      title="Effects"
      actions={
        <select className="insp-pick insp-add" value="" onChange={(e) => e.target.value && save([...list, DEFS[e.target.value as Effect['type']].make()])}>
          <option value="">+ Add</option>
          {(Object.keys(DEFS) as Effect['type'][]).map((k) => <option key={k} value={k}>{DEFS[k].label}</option>)}
        </select>
      }
    >
      {list.map((fx, i) => (
        <div className="insp-card" key={i}>
          <div className="insp-card-head">
            <strong>{DEFS[fx.type].label}</strong>
            <button onClick={() => save(move(list, i, -1))}>↑</button>
            <button onClick={() => save(move(list, i, 1))}>↓</button>
            <button onClick={() => save(list.filter((_, n) => n !== i))}>×</button>
          </div>
          {DEFS[fx.type].params.map((p) => (
            <PropRow key={p.key} ctx={ctx} path={`effects.${i}.${p.key}`} label={p.label} kind={p.kind} step={p.step} />
          ))}
        </div>
      ))}
    </Section>
  );
}
