import type { Color, Prop } from '../../../api/motion';
import { ColorInput, Num, Row } from './Fields';
import { EaseEditor } from './EaseEditor';
import { KeyControls } from './KeyControls';
import { getPath, isKeys, sample, setPath, withEase, withKey, type LayerCtx } from './props';
import { t } from '../../../i18n';

export type PropKind = 'number' | 'vec2' | 'color';

export function PropRow({ ctx, path, label, kind, step = 1, min, max }: { ctx: LayerCtx; path: string; label: string; kind: PropKind; step?: number; min?: number; max?: number }) {
  const { layer, time, selection, onLayer, onSelect } = ctx;
  const prop = getPath(layer, path) as Prop<unknown>;
  if (prop === undefined) return null;
  const keys = isKeys(prop);
  const value = sample(prop, time) as number & number[] & Color;
  const commit = (p: Prop<unknown>) => onLayer(setPath(layer, path, p));
  const edit = (v: unknown) => commit(keys ? withKey(prop, time, v) : (v as Prop<unknown>));
  const selected = selection.layerId === layer.id && selection.propPath === path;
  const select = (i: number | null) => onSelect({ layerId: layer.id, propPath: path, keyframeIndex: i });
  const keyIdx = selected && selection.keyframeIndex != null && keys ? selection.keyframeIndex : null;
  const scrub = kind === 'number' ? { value, onChange: edit, step, min, max } : undefined;
  return (
    <div className={`prop-row${selected ? ' selected' : ''}${keys ? ' animated' : ''}`} onClick={() => !selected && select(null)}>
      <Row label={label} scrub={scrub}>
        {kind === 'number' && <Num value={value} step={step} min={min} max={max} onChange={edit} />}
        {kind === 'vec2' && (
          <>
            <Num value={value[0]} step={step} label={t("X")} onChange={(v) => edit([v, value[1]])} />
            <Num value={value[1]} step={step} label={t("Y")} onChange={(v) => edit([value[0], v])} />
          </>
        )}
        {kind === 'color' && <ColorInput value={value as Color} onChange={edit} />}
        <KeyControls prop={prop} time={time} value={value} commit={commit} select={select}/>
      </Row>
      {keys && selected && (
        <div className="prop-frames">
          <div className="prop-chips">
            {prop.map((k, i) => (
              <button key={i} aria-pressed={keyIdx === i} onClick={() => select(i)}>{t("{v}s", { v: k.t.toFixed(2) })}</button>
            ))}
          </div>
          {keyIdx != null && keyIdx < prop.length - 1 && <EaseEditor ease={prop[keyIdx].ease} onChange={(e) => commit(withEase(prop, keyIdx, e))} />}
        </div>
      )}
    </div>
  );
}
