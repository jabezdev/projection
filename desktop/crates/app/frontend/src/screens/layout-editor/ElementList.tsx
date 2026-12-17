import { useState } from 'react';
import { Glyph, type GlyphName } from '../motion-editor/glyphs';
import { MenuButton } from '../motion-editor/inspector/Menu';
import { KIND_LABELS, kindOf, type ElementKind } from '../../layout/ops';
import type { LayoutEditorState } from './useLayoutEditor';

const GLYPHS: Record<ElementKind, GlyphName> = { text: 'text', field: 'text', image: 'image', qr: 'solid', shape: 'shape' };
const KINDS = (['text', 'field', 'image', 'qr', 'shape'] as const).map(key => ({ key, label: KIND_LABELS[key] }));

export default function ElementList({ ed }: { ed: LayoutEditorState }) {
  const [renaming, setRenaming] = useState<string | null>(null);
  const rows = [...ed.layout.elements].reverse();
  const stop = (fn: () => void) => (e: React.MouseEvent) => { e.stopPropagation(); fn(); };
  return <aside className="me-layers">
    <div className="me-panel-head"><span>Elements</span><MenuButton label="Add" items={KINDS} onPick={key => ed.add(key as ElementKind)}/></div>
    {!rows.length && <p className="me-empty-note">Nothing on this layout yet. Add a text box to start.</p>}
    <ul>{rows.map(element => {
      const kind = kindOf(element);
      return <li key={element.id} className={`${ed.selected === element.id ? 'selected' : ''}${element.hidden ? ' hidden' : ''}`} onClick={() => ed.select(element.id)}>
        <div className="me-layer-row">
          <span className="me-layer-kind" title={KIND_LABELS[kind]}><Glyph name={GLYPHS[kind]}/></span>
          {renaming === element.id
            ? <input autoFocus defaultValue={element.name} onClick={e => e.stopPropagation()} onBlur={e => { ed.patch(element.id, { name: e.target.value || element.name }); setRenaming(null); }} onKeyDown={e => e.key === 'Enter' && e.currentTarget.blur()}/>
            : <span className="me-layer-name" title="Double-click to rename" onDoubleClick={() => setRenaming(element.id)}>{element.name}</span>}
          <span className="me-layer-tools">
            <button className="me-icon" title="Bring forward" onClick={stop(() => ed.reorder(element.id, 1))}><Glyph name="up"/></button>
            <button className="me-icon" title="Send back" onClick={stop(() => ed.reorder(element.id, -1))}><Glyph name="down"/></button>
          </span>
          <button className="me-icon me-eye" title={element.hidden ? 'Show element' : 'Hide element'} onClick={stop(() => ed.patch(element.id, { hidden: !element.hidden }))}><Glyph name={element.hidden ? 'eyeOff' : 'eye'}/></button>
        </div>
      </li>;
    })}</ul>
  </aside>;
}
