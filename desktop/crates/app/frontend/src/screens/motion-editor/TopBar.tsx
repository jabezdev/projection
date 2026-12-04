import { Glyph } from './glyphs';
import type { Editor } from './useEditor';

export default function TopBar({ ed, onSave, onClose }: { ed: Editor; onSave: () => void; onClose: () => void }) {
  const { template } = ed;
  return (
    <header className="me-top">
      <input className="me-name" value={template.name} onChange={e => ed.set({ ...template, name: e.target.value }, false)} onFocus={ed.begin} aria-label="Template name"/>
      <button className="me-btn me-square" onClick={ed.undo} disabled={!ed.canUndo} title="Undo (Ctrl+Z)"><Glyph name="undo"/></button>
      <button className="me-btn me-square" onClick={ed.redo} disabled={!ed.canRedo} title="Redo (Ctrl+Shift+Z)"><Glyph name="redo"/></button>
      <span className="me-spacer"/>
      <button className={`me-btn me-save${ed.dirty ? ' dirty' : ''}`} onClick={onSave} disabled={!ed.dirty}>{ed.dirty ? 'Save' : 'Saved'}</button>
      <button className="me-btn me-square" onClick={onClose} title="Close editor"><Glyph name="close"/></button>
    </header>
  );
}
