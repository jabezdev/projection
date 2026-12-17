import { useState } from 'react';
import type { Layout } from '../../api/layout';
import type { MediaFile } from '../../api/models';
import Modal from '../../ui/modal/Modal';
import { Glyph } from '../motion-editor/glyphs';
import Canvas from './Canvas';
import ElementInspector from './ElementInspector';
import ElementList from './ElementList';
import LayoutInspector from './LayoutInspector';
import { useLayoutEditor } from './useLayoutEditor';

type Props = {
  heading: string;
  layout: Layout;
  name?: string;
  images?: MediaFile[];
  steps?: number;
  confirm?: (message: string, action: string) => Promise<boolean>;
  onSave: (layout: Layout, name: string) => Promise<void> | void;
  onClose: () => void;
};

const typing = (target: EventTarget) => target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));

export default function LayoutEditor({ heading, layout, name, images = [], steps = 1, confirm, onSave, onClose }: Props) {
  const ed = useLayoutEditor(layout);
  const [snap, setSnap] = useState(true);
  const [error, setError] = useState('');
  const [title, setTitle] = useState(name ?? '');

  async function save() {
    setError('');
    try {
      const chosen = title.trim() || name || '';
      await onSave(ed.layout, chosen);
      setTitle(chosen);
      ed.markSaved();
    } catch (e) { setError(String(e)); }
  }
  async function close() {
    if (ed.dirty && !(await (confirm?.('This layout has changes that are not saved. Close without saving?', 'Discard changes') ?? Promise.resolve(true)))) return;
    onClose();
  }
  function key(e: React.KeyboardEvent) {
    if (typing(e.target)) return;
    const id = ed.selected;
    const step = e.shiftKey ? 10 : 1;
    const nudges: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] };
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); if (e.shiftKey) ed.redo(); else ed.undo(); }
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') { e.preventDefault(); ed.redo(); }
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'd' && id) { e.preventDefault(); ed.duplicate(id); }
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); void save(); }
    else if ((e.key === 'Delete' || e.key === 'Backspace') && id) { e.preventDefault(); ed.remove(id); }
    else if (nudges[e.key] && id && !ed.element?.locked) { e.preventDefault(); ed.nudge(id, ...nudges[e.key]); }
  }

  return <Modal onDismiss={() => void close()} onKeyDown={key}>
    <section className="le-modal me-root" role="dialog" aria-modal="true" aria-label={heading}>
      <header className="me-top">
        {name !== undefined
          ? <input className="me-name" value={title} onChange={e => setTitle(e.target.value)} aria-label="Name"/>
          : <strong className="le-heading">{heading}</strong>}
        <button className="me-btn me-square" onClick={ed.undo} disabled={!ed.canUndo} title="Undo (Ctrl+Z)" aria-label="Undo"><Glyph name="undo"/></button>
        <button className="me-btn me-square" onClick={ed.redo} disabled={!ed.canRedo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo"><Glyph name="redo"/></button>
        <label className="me-btn le-snap" title="Snap boxes to a 1% grid"><input type="checkbox" checked={snap} onChange={e => setSnap(e.target.checked)}/>Snap</label>
        <span className="me-spacer"/>
        <button className={`me-btn me-save${ed.dirty ? ' dirty' : ''}`} onClick={() => void save()} disabled={!ed.dirty && title.trim() === (name ?? '')}>{ed.dirty ? 'Save' : 'Saved'}</button>
        <button className="me-btn me-square" onClick={() => void close()} title="Close" aria-label="Close"><Glyph name="close"/></button>
      </header>
      {error && <p role="alert" className="ui-error">{error}</p>}
      <div className="me-main">
        <ElementList ed={ed}/>
        <Canvas ed={ed} snap={snap}/>
        <aside className="me-inspector">{ed.element ? <ElementInspector ed={ed} element={ed.element} images={images}/> : <LayoutInspector ed={ed} steps={steps}/>}</aside>
      </div>
    </section>
  </Modal>;
}
