import { useState } from 'react';
import type { BlendMode, Layer, LayerKind, MatteMode } from '../../api/motion';
import { Icon } from '../../ui/Icons';
import { mapLayer, newLayer } from './model';
import type { Editor } from './useEditor';

const BLENDS: BlendMode[] = ['normal', 'add', 'screen', 'multiply', 'overlay'];
const MATTES: MatteMode[] = ['alpha', 'alphaInverted', 'luma', 'lumaInverted'];
const KINDS: LayerKind['kind'][] = ['text', 'shape', 'solid', 'image'];

export default function LayersPanel({ ed }: { ed: Editor }) {
  const { template } = ed;
  const layers = template.layers ?? [];
  const [adding, setAdding] = useState(false);
  const [menu, setMenu] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);

  const patch = (id: string, fn: (l: Layer) => Layer) => ed.set(mapLayer(template, id, fn));
  const put = (next: Layer[]) => ed.set({ ...template, layers: next });
  function add(kind: LayerKind['kind']) {
    const layer = newLayer(kind, template);
    put([layer, ...layers]);
    ed.setSelection({ layerId: layer.id, propPath: null, keyframeIndex: null });
    setAdding(false);
  }
  function shift(i: number, d: number) {
    const j = i + d;
    if (j < 0 || j >= layers.length) return;
    const next = [...layers];
    [next[i], next[j]] = [next[j], next[i]];
    put(next);
  }
  function remove(id: string) {
    put(layers.filter(l => l.id !== id).map(l => (l.parent === id ? { ...l, parent: undefined } : l)));
    ed.setSelection({ layerId: null, propPath: null, keyframeIndex: null });
  }

  return (
    <aside className="me-layers">
      <div className="me-panel-head">
        <span>Layers</span>
        <button className="me-btn" onClick={() => setAdding(a => !a)} title="Add layer"><Icon name="plus"/></button>
      </div>
      {adding && <div className="me-add">{KINDS.map(k => <button key={k} className="me-btn" onClick={() => add(k)}>{k}</button>)}</div>}
      <ul>
        {layers.map((l, i) => (
          <li key={l.id} className={ed.selection.layerId === l.id ? 'selected' : ''} onClick={() => ed.setSelection({ layerId: l.id, propPath: null, keyframeIndex: null })}>
            <div className="me-layer-row">
              <button className="me-icon" onClick={e => { e.stopPropagation(); patch(l.id, x => ({ ...x, hidden: !x.hidden })); }} title="Visibility">{l.hidden ? '○' : '●'}</button>
              {renaming === l.id
                ? <input autoFocus defaultValue={l.name} onClick={e => e.stopPropagation()} onBlur={e => { patch(l.id, x => ({ ...x, name: e.target.value || x.name })); setRenaming(null); }} onKeyDown={e => e.key === 'Enter' && e.currentTarget.blur()}/>
                : <span className="me-layer-name" onDoubleClick={() => setRenaming(l.id)}>{l.name}</span>}
              <button className="me-icon" onClick={e => { e.stopPropagation(); shift(i, -1); }}><Icon name="up"/></button>
              <button className="me-icon" onClick={e => { e.stopPropagation(); shift(i, 1); }}><Icon name="down"/></button>
              <button className="me-icon" onClick={e => { e.stopPropagation(); setMenu(menu === l.id ? null : l.id); }}><Icon name="more"/></button>
            </div>
            {menu === l.id && (
              <div className="me-layer-menu" onClick={e => e.stopPropagation()}>
                <label>Parent<select value={l.parent ?? ''} onChange={e => patch(l.id, x => ({ ...x, parent: e.target.value || undefined }))}>
                  <option value="">None</option>
                  {layers.filter(o => o.id !== l.id).map(o => <option key={o.id} value={o.id}>{o.name}</option>)}
                </select></label>
                <label>Blend<select value={l.blend ?? 'normal'} onChange={e => patch(l.id, x => ({ ...x, blend: e.target.value as BlendMode }))}>
                  {BLENDS.map(b => <option key={b}>{b}</option>)}
                </select></label>
                <label>Matte<select value={l.matte ? `${l.matte.mode}` : ''} onChange={e => patch(l.id, x => ({ ...x, matte: e.target.value ? { layer: layers[i + 1]?.id ?? '', mode: e.target.value as MatteMode } : undefined }))}>
                  <option value="">None</option>
                  {MATTES.map(m => <option key={m}>{m}</option>)}
                </select></label>
                <button className="me-btn" onClick={() => remove(l.id)}><Icon name="trash"/> Delete</button>
              </div>
            )}
          </li>
        ))}
      </ul>
    </aside>
  );
}
