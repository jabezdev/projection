import type { AnimatorProps, RangeBasis, SelectorShape, TextAnimator } from '../../../api/motion';
import { Check, Num, Pick, Row, Section, Text } from './Fields';
import { PropRow, type PropKind } from './PropRow';
import { move } from './list';
import { Glyph } from '../glyphs';
import { MenuButton } from './Menu';
import { CardHead } from './CardHead';
import type { LayerCtx } from './props';
import { t } from '../../../i18n';

const BASES: RangeBasis[] = ['chars', 'charsNoSpaces', 'words', 'lines'];
const SHAPES: SelectorShape[] = ['square', 'rampUp', 'rampDown', 'triangle', 'round', 'smooth'];
const PROPS: { key: keyof AnimatorProps; label: string; kind: PropKind; init: unknown; step?: number }[] = [
  { key: 'position', label: t("Position"), kind: 'vec2', init: [0, 0] },
  { key: 'scale', label: t("Scale"), kind: 'vec2', init: [1, 1], step: 0.01 },
  { key: 'rotation', label: t("Rotation"), kind: 'number', init: 0 },
  { key: 'opacity', label: t("Opacity"), kind: 'number', init: 1, step: 0.01 },
  { key: 'fill', label: t("Fill"), kind: 'color', init: [1, 1, 1, 1] },
  { key: 'strokeWidth', label: t("Stroke"), kind: 'number', init: 0 },
  { key: 'tracking', label: t("Tracking"), kind: 'number', init: 0, step: 0.1 },
  { key: 'blur', label: t("Blur"), kind: 'number', init: 0 },
];

const blank = (n: number): TextAnimator => ({
  name: t("Animator {n}", { n }),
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
    <Section title={t("Text animators")} actions={<button className="insp-add" onClick={() => save([...list, blank(list.length + 1)])}><Glyph name="plus" size={13}/>{t("Add animator")}</button>}>
      {list.map((a, i) => {
        const base = `animators.${i}`;
        const sel = a.selector;
        const setSel = (p: Partial<typeof sel>) => patch(i, { selector: { ...sel, ...p } });
        return (
          <div className="insp-card" key={i}>
            <CardHead title={<Text value={a.name} onChange={(name) => patch(i, { name })} />} onUp={() => save(move(list, i, -1))} onDown={() => save(move(list, i, 1))} onRemove={() => save(list.filter((_, n) => n !== i))} />
            <Row label={t("Basis")}><Pick value={sel.basis} options={BASES} onChange={(basis) => setSel({ basis })} /></Row>
            <PropRow ctx={ctx} path={`${base}.selector.start`} label={t("Start")} kind="number" />
            <PropRow ctx={ctx} path={`${base}.selector.end`} label={t("End")} kind="number" />
            <PropRow ctx={ctx} path={`${base}.selector.offset`} label={t("Offset")} kind="number" />
            <Row label={t("Shape")}><Pick value={sel.shape} options={SHAPES} onChange={(shape) => setSel({ shape })} /></Row>
            <Row label={t("Ease")}>
              <Num value={sel.easeHigh} label={t("Hi")} min={0} max={100} onChange={(easeHigh) => setSel({ easeHigh })} />
              <Num value={sel.easeLow} label={t("Lo")} min={0} max={100} onChange={(easeLow) => setSel({ easeLow })} />
            </Row>
            <PropRow ctx={ctx} path={`${base}.selector.amount`} label={t("Amount")} kind="number" />
            <Row label={t("Random")}>
              <Check label={t("On")} value={sel.randomize} onChange={(randomize) => setSel({ randomize })} />
              <Num value={sel.seed} label={t("Seed")} onChange={(seed) => setSel({ seed })} />
            </Row>
            {PROPS.map((p) =>
              a.props[p.key] === undefined ? null : (
                <div className="insp-prop-remove" key={p.key}>
                  <PropRow ctx={ctx} path={`${base}.props.${p.key}`} label={p.label} kind={p.kind} step={p.step} />
                  <button className="insp-x" title={t("Remove property")} onClick={() => { const rest = Object.fromEntries(Object.entries(a.props).filter(([k]) => k !== p.key)); patch(i, { props: rest }); }}><Glyph name="close" size={12}/></button>
                </div>
              ),
            )}
            <MenuButton className="insp-card-add" label={t("Add property")} items={PROPS.filter((p) => a.props[p.key] === undefined).map((p) => ({ key: p.key, label: p.label }))} onPick={(k) => { const p = PROPS.find((x) => x.key === k); if (p) patch(i, { props: { ...a.props, [p.key]: p.init } }); }} />
          </div>
        );
      })}
    </Section>
  );
}
