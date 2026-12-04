import type { Color, Prop } from '../../../api/motion';
import { ColorInput, Num } from './Fields';
import { EaseEditor } from './EaseEditor';
import { getPath, isKeys, keyIndexAt, sample, setPath, toggleAnimated, withEase, withKey, withoutKey, type LayerCtx } from './props';

export type PropKind = 'number' | 'vec2' | 'color';

export function PropRow({ ctx, path, label, kind, step = 1, min, max }: { ctx: LayerCtx; path: string; label: string; kind: PropKind; step?: number; min?: number; max?: number }) {
  const { layer, time, selection, onLayer, onSelect } = ctx;
  const prop = getPath(layer, path) as Prop<unknown>;
  if (prop === undefined) return null;
  const keys = isKeys(prop);
  const value = sample(prop, time) as number & number[] & Color;
  const commit = (p: Prop<unknown>) => onLayer(setPath(layer, path, p));
  const edit = (v: unknown) => commit(keys ? withKey(prop, time, v) : (v as Prop<unknown>));
  const atKey = keyIndexAt(prop, time);
  const selected = selection.layerId === layer.id && selection.propPath === path;
  const select = (i: number | null) => onSelect({ layerId: layer.id, propPath: path, keyframeIndex: i });
  const nav = (dir: 1 | -1) => {
    if (!keys) return;
    const list = prop.map((k, i) => ({ t: k.t, i }));
    const hit = dir > 0 ? list.find((k) => k.t > time + 1e-3) : [...list].reverse().find((k) => k.t < time - 1e-3);
    if (hit) select(hit.i);
  };
  const keyIdx = selected && selection.keyframeIndex != null && keys ? selection.keyframeIndex : null;
  return (
    <div className={`prop-row${selected ? ' selected' : ''}`}>
      <div className="insp-row" onClick={() => !selected && select(null)}>
        <span className="insp-label">{label}</span>
        <div className="insp-ctl">
          {kind === 'number' && <Num value={value} step={step} min={min} max={max} onChange={edit} />}
          {kind === 'vec2' && (
            <>
              <Num value={value[0]} step={step} label="X" onChange={(v) => edit([v, value[1]])} />
              <Num value={value[1]} step={step} label="Y" onChange={(v) => edit([value[0], v])} />
            </>
          )}
          {kind === 'color' && <ColorInput value={value as Color} onChange={edit} />}
        </div>
        <div className="prop-keys">
          <button className="prop-watch" aria-pressed={keys} title={keys ? 'Animated' : 'Static'} onClick={() => commit(toggleAnimated(prop, time))}>◷</button>
          {keys && (
            <>
              <button title="Previous keyframe" onClick={() => nav(-1)}>‹</button>
              <button aria-pressed={atKey >= 0} title={atKey >= 0 ? 'Remove keyframe' : 'Add keyframe'} onClick={() => (atKey >= 0 ? commit(withoutKey(prop, atKey)) : commit(withKey(prop, time, value)))}>◆</button>
              <button title="Next keyframe" onClick={() => nav(1)}>›</button>
            </>
          )}
        </div>
      </div>
      {keys && selected && (
        <div className="prop-frames">
          <div className="prop-chips">
            {prop.map((k, i) => (
              <button key={i} aria-pressed={keyIdx === i} onClick={() => select(i)}>{k.t.toFixed(2)}s</button>
            ))}
          </div>
          {keyIdx != null && keyIdx < prop.length - 1 && <EaseEditor ease={prop[keyIdx].ease} onChange={(e) => commit(withEase(prop, keyIdx, e))} />}
        </div>
      )}
    </div>
  );
}
