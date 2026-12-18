import type { Layer } from '../../api/motion';
import { isKeyed, layerProps, propLabel, propValue } from './model';
import { keyId, moveKeys, parseKey, sortKeys, toggleAnimated, type KeyRef } from './keyframes';
import type { Editor } from './useEditor';
import { Glyph } from './glyphs';
import { KIND_GLYPH } from './kinds';
import { t } from '../../i18n';

type Props = { ed: Editor; pps: number; width: number; open: Set<string>; setOpen: (s: Set<string>) => void };

export default function TimelineRows({ ed, pps, width, open, setOpen }: Props) {
  const { template } = ed;

  function toggleOpen(id: string) {
    const next = new Set(open);
    if (next.has(id)) next.delete(id); else next.add(id);
    setOpen(next);
  }

  function barDrag(e: React.PointerEvent, l: Layer, edge: 'in' | 'out' | 'both') {
    e.stopPropagation();
    ed.setSelection({ layerId: l.id, propPath: null, keyframeIndex: null });
    const x0 = e.clientX;
    const base = template;
    const len = ed.length;
    ed.begin();
    const move = (ev: PointerEvent) => {
      const d = Math.round(((ev.clientX - x0) / pps) * template.fps) / template.fps;
      const a = Math.max(0, Math.min(len, l.inPoint + d));
      const b = Math.max(0, Math.min(len, l.outPoint + d));
      const upd = (patch: Partial<Layer>) => ed.set({ ...base, layers: (base.layers ?? []).map(o => (o.id === l.id ? { ...o, ...patch } : o)) }, false);
      if (edge === 'in') upd({ inPoint: Math.min(a, l.outPoint) });
      else if (edge === 'out') upd({ outPoint: Math.max(b, l.inPoint) });
      else upd({ inPoint: a, outPoint: b });
    };
    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  function keyDown(e: React.PointerEvent, ref: KeyRef) {
    e.stopPropagation();
    const id = keyId(ref);
    const picked = e.shiftKey ? (ed.multi.includes(id) ? ed.multi.filter(k => k !== id) : [...ed.multi, id]) : ed.multi.includes(id) ? ed.multi : [id];
    ed.setMulti(picked);
    ed.setSelection({ layerId: ref.layerId, propPath: ref.path, keyframeIndex: ref.index });
    const x0 = e.clientX;
    const base = template;
    const refs = picked.map(parseKey);
    let moved = false;
    const move = (ev: PointerEvent) => {
      const dt = Math.round(((ev.clientX - x0) / pps) * template.fps) / template.fps;
      if (!moved && Math.abs(ev.clientX - x0) < 3) return;
      if (!moved) { ed.begin(); moved = true; }
      ed.set(moveKeys(base, refs, dt, ed.length), false);
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      if (moved) { ed.set(sortKeys(ed.template), false); ed.setMulti([]); ed.setSelection({ ...ed.selection, keyframeIndex: null }); }
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  const select = (l: Layer, path: string | null) => ed.setSelection({ layerId: l.id, propPath: path, keyframeIndex: null });

  return (
    <>
      {(template.layers ?? []).map(l => {
        const expanded = open.has(l.id);
        const selected = ed.selection.layerId === l.id;
        return (
          <div key={l.id}>
            <div className={`me-row${selected && !ed.selection.propPath ? ' selected' : ''}`}>
              <div className="me-label" onClick={() => select(l, null)}>
                <button className="me-icon" title={expanded ? t("Hide properties") : t("Show properties")} onClick={e => { e.stopPropagation(); toggleOpen(l.id); }}><Glyph name={expanded ? 'down' : 'right'}/></button>
                <span className="me-tl-kind"><Glyph name={KIND_GLYPH[l.kind.kind]} size={12}/></span>
                <span className="me-tl-name">{l.name}</span>
              </div>
              <div className="me-track" style={{ width }}>
                <div className="me-bar" style={{ left: l.inPoint * pps, width: Math.max(2, (Math.min(l.outPoint, ed.length) - l.inPoint) * pps) }} onPointerDown={e => barDrag(e, l, 'both')}>
                  <i className="me-edge in" onPointerDown={e => barDrag(e, l, 'in')}/>
                  <i className="me-edge out" onPointerDown={e => barDrag(e, l, 'out')}/>
                </div>
              </div>
            </div>
            {expanded && layerProps(l).map(path => {
              const v = propValue(template, l, path);
              const keyed = isKeyed(v);
              return (
                <div key={path} className={`me-row me-prop${selected && ed.selection.propPath === path ? ' selected' : ''}`}>
                  <div className="me-label" onClick={() => select(l, path)}>
                    <span className="me-tl-name">{propLabel(path)}</span>
                    <button className={`me-icon me-tl-key${keyed ? ' on' : ''}`} title={keyed ? t("Stop animating (keeps the current value)") : t("Animate: add keyframe at {v}s", { v: ed.time.toFixed(2) })} onClick={e => { e.stopPropagation(); ed.set(toggleAnimated(template, l.id, path, ed.time)); }}><Glyph name="key" size={12} filled={keyed}/></button>
                  </div>
                  <div className="me-track me-prop-track" style={{ width }}>
                    {keyed && (v as { t: number }[]).map((k, i) => {
                      const ref = { layerId: l.id, path, index: i };
                      return <button key={i} className={`me-key${ed.multi.includes(keyId(ref)) ? ' selected' : ''}`} style={{ left: k.t * pps }} onPointerDown={e => keyDown(e, ref)}/>;
                    })}
                  </div>
                </div>
              );
            })}
          </div>
        );
      })}
    </>
  );
}
