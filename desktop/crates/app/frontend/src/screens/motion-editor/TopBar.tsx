import { Icon } from '../../ui/Icons';
import type { Editor } from './useEditor';

export default function TopBar({ ed, onSave, onClose }: { ed: Editor; onSave: () => void; onClose: () => void }) {
  const { template } = ed;
  return (
    <header className="me-top">
      <input className="me-name" value={template.name} onChange={e => ed.set({ ...template, name: e.target.value }, false)} onFocus={ed.begin} aria-label="Template name"/>
      <button className="me-btn" onClick={ed.undo} disabled={!ed.canUndo} title="Undo"><Icon name="undo"/></button>
      <button className="me-btn" onClick={ed.redo} disabled={!ed.canRedo} title="Redo"><Icon name="redo"/></button>
      <div className="me-fields">
        {(template.fields ?? []).map(f => (
          <label key={f.key} className="me-field">
            <span>{f.label}</span>
            <input value={ed.fields[f.key] ?? ''} onChange={e => ed.setFields({ ...ed.fields, [f.key]: e.target.value })}/>
          </label>
        ))}
      </div>
      <span className="me-spacer"/>
      <button className="me-btn me-primary" onClick={onSave} disabled={!ed.dirty}>Save</button>
      <button className="me-btn" onClick={onClose} title="Close"><Icon name="close"/></button>
    </header>
  );
}
