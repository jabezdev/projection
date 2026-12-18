import { useState } from 'react';
import type { Layer, LayerKind } from '../../api/motion';
import { Glyph } from './glyphs';
import { KIND_GLYPH } from './kinds';
import { MenuButton } from './inspector/Menu';
import LayerMenu from './LayerMenu';
import { mapLayer, newLayer } from './model';
import type { Editor } from './useEditor';
import { t } from '../../i18n';

const KINDS: { key: LayerKind['kind']; label: string }[] = [
  { key: 'text', label: t("Text") }, { key: 'shape', label: t("Shape") }, { key: 'solid', label: t("Solid") }, { key: 'image', label: t("Image") },
];

export default function LayersPanel({ ed }: { ed: Editor }) {
  const { template } = ed;
  const layers = template.layers ?? [];
  const [menu, setMenu] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);

  const patch = (id: string, fn: (l: Layer) => Layer) => ed.set(mapLayer(template, id, fn));
  const put = (next: Layer[]) => ed.set({ ...template, layers: next });
  function add(kind: string) {
    const layer = newLayer(kind as LayerKind['kind'], template);
    put([layer, ...layers]);
    ed.setSelection({ layerId: layer.id, propPath: null, keyframeIndex: null });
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
  const stop = (fn: () => void) => (e: React.MouseEvent) => { e.stopPropagation(); fn(); };

  return (
    <aside className="me-layers">
      <div className="me-panel-head">
        <span>{t("Layers")}</span>
        <MenuButton label={t("Add")} items={KINDS} onPick={add}/>
      </div>
      {!layers.length && <p className="me-empty-note">{t("No layers yet. Add a text layer to start.")}</p>}
      <ul>
        {layers.map((l, i) => (
          <li key={l.id} className={`${ed.selection.layerId === l.id ? 'selected' : ''}${l.hidden ? ' hidden' : ''}`} onClick={() => ed.setSelection({ layerId: l.id, propPath: null, keyframeIndex: null })}>
            <div className="me-layer-row">
              <span className="me-layer-kind" title={t("{kind} layer", { kind: l.kind.kind })}><Glyph name={KIND_GLYPH[l.kind.kind]}/></span>
              {renaming === l.id
                ? <input autoFocus defaultValue={l.name} onClick={e => e.stopPropagation()} onBlur={e => { patch(l.id, x => ({ ...x, name: e.target.value || x.name })); setRenaming(null); }} onKeyDown={e => e.key === 'Enter' && e.currentTarget.blur()}/>
                : <span className="me-layer-name" title={t("Double-click to rename")} onDoubleClick={() => setRenaming(l.id)}>{l.name}</span>}
              <span className="me-layer-tools">
                <button className="me-icon" title={t("Move up")} onClick={stop(() => shift(i, -1))}><Glyph name="up"/></button>
                <button className="me-icon" title={t("Move down")} onClick={stop(() => shift(i, 1))}><Glyph name="down"/></button>
                <button className="me-icon" title={t("Layer options")} onClick={stop(() => setMenu(menu === l.id ? null : l.id))}><Glyph name="more"/></button>
              </span>
              <button className="me-icon me-eye" title={l.hidden ? t("Show layer") : t("Hide layer")} onClick={stop(() => patch(l.id, x => ({ ...x, hidden: !x.hidden })))}><Glyph name={l.hidden ? 'eyeOff' : 'eye'}/></button>
            </div>
            {menu === l.id && <LayerMenu layer={l} layers={layers} below={layers[i + 1]?.id} patch={fn => patch(l.id, fn)} onRemove={() => remove(l.id)}/>}
          </li>
        ))}
      </ul>
    </aside>
  );
}
