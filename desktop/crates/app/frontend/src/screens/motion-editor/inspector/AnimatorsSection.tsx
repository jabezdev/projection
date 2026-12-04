import type { AnimatorProps, RangeBasis, SelectorShape, TextAnimator } from '../../../api/motion';
import { Check, Num, Pick, Row, Section, Text } from './Fields';
import { PropRow, type PropKind } from './PropRow';
import { move } from './list';
import type { LayerCtx } from './props';

const BASES: RangeBasis[] = ['chars', 'charsNoSpaces', 'words', 'lines'];
const SHAPES: SelectorShape[] = ['square', 'rampUp', 'rampDown', 'triangle', 'round', 'smooth'];
const PROPS: { key: keyof AnimatorProps; label: string; kind: PropKind; init: unknown; step?: number }[] = [
  { key: 'position', label: 'Position', kind: 'vec2', init: [0, 0] },
  { key: 'scale', label: 'Scale', kind: 'vec2', init: [1, 1], step: 0.01 },
  { key: 'rotation', label: 'Rotation', kind: 'number', init: 0 },
  { key: 'opacity', label: 'Opacity', kind: 'number', init: 1, step: 0.01 },
  { key: 'fill', label: 'Fill', kind: 'color', init: [1, 1, 1, 1] },
  { key: 'strokeWidth', label: 'Stroke', kind: 'number', init: 0 },
  { key: 'tracking', label: 'Tracking', kind: 'number', init: 0, step: 0.1 },
  { key: 'blur', label: 'Blur', kind: 'number', init: 0 },
];

const blank = (n: number): TextAnimator => ({
  name: `Animator ${n}`,
  selector: { basis: 'chars', start: 0, end: 100, offset: 0, shape: 'square', easeHigh: 0, easeLow: 0, amount: 100, randomize: false, seed: 0 },
  props: { opacity: 0 },
});

export function AnimatorsSection({ ctx }: { ctx: LayerCtx }) {
  const { layer, onLayer } = ctx;
  if (layer.kind.kind !== 'text') return null;
  const list = layer.animators ?? [];
  const save = (a: TextAnimator[]) => onLayer({ ...layer, animators: a });
  const patch = (i: number, p: Partial<TextAnimator>) => save(list.map((a, n) => (n === i ? { ...a, ...p } : a)));
  return (
    <Section title="Text animators" actions={<button onClick={() => save([...list, blank(list.length + 1)])}>+</button>}>
      {list.map((a, i) => {
        const base = `animators.${i}`;
        const sel = a.selector;
        const setSel = (p: Partial<typeof sel>) => patch(i, { selector: { ...sel, ...p } });
        return (
          <div className="insp-card" key={i}>
            <div className="insp-card-head">
              <Text value={a.name} onChange={(name) => patch(i, { name })} />
              <button onClick={() => save(move(list, i, -1))}>↑</button>
              <button onClick={() => save(move(list, i, 1))}>↓</button>
              <button onClick={() => save(list.filter((_, n) => n !== i))}>×</button>
            </div>
            <Row label="Basis"><Pick value={sel.basis} options={BASES} onChange={(basis) => setSel({ basis })} /></Row>
            <PropRow ctx={ctx} path={`${base}.selector.start`} label="Start" kind="number" />
            <PropRow ctx={ctx} path={`${base}.selector.end`} label="End" kind="number" />
            <PropRow ctx={ctx} path={`${base}.selector.offset`} label="Offset" kind="number" />
            <Row label="Shape"><Pick value={sel.shape} options={SHAPES} onChange={(shape) => setSel({ shape })} /></Row>
            <Row label="Ease">
              <Num value={sel.easeHigh} label="Hi" min={0} max={100} onChange={(easeHigh) => setSel({ easeHigh })} />
              <Num value={sel.easeLow} label="Lo" min={0} max={100} onChange={(easeLow) => setSel({ easeLow })} />
            </Row>
            <PropRow ctx={ctx} path={`${base}.selector.amount`} label="Amount" kind="number" />
            <Row label="Random">
              <Check label="On" value={sel.randomize} onChange={(randomize) => setSel({ randomize })} />
              <Num value={sel.seed} label="Seed" onChange={(seed) => setSel({ seed })} />
            </Row>
            {PROPS.map((p) =>
              a.props[p.key] === undefined ? null : (
                <div className="insp-prop-remove" key={p.key}>
                  <PropRow ctx={ctx} path={`${base}.props.${p.key}`} label={p.label} kind={p.kind} step={p.step} />
                  <button title="Remove property" onClick={() => { const rest = Object.fromEntries(Object.entries(a.props).filter(([k]) => k !== p.key)); patch(i, { props: rest }); }}>×</button>
                </div>
              ),
            )}
            <select className="insp-pick" value="" onChange={(e) => { const p = PROPS.find((x) => x.key === e.target.value); if (p) patch(i, { props: { ...a.props, [p.key]: p.init } }); }}>
              <option value="">Add property</option>
              {PROPS.filter((p) => a.props[p.key] === undefined).map((p) => <option key={p.key} value={p.key}>{p.label}</option>)}
            </select>
          </div>
        );
      })}
    </Section>
  );
}
