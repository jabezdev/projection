import { useCallback, useEffect, useRef, useState } from 'react';
import type { LiveService, SessionItem } from '../../../api/models';
import type { ProgramState } from '../../../api/useEngine';
import { Icon } from '../../../ui/Icons';
import { partAt, partsOf, tabsOf, type Part } from './quickEdit';

export type Target = { itemId: string; index: number };

type Props = {
  live: LiveService | null; program: ProgramState | null; target: Target | null;
  onTarget: (target: Target | null) => void; onApply: (item: SessionItem, part: Part, text: string) => Promise<void>;
  onCue: (item: SessionItem, index: number) => void; onEdit: (itemId: string) => void; onClose: () => void;
};

function Words({ part, onType, onSave }: { part: Part; onType: () => void; onSave: (text: string) => Promise<void> }) {
  const [draft, setDraft] = useState<string | null>(null);
  const [state, setState] = useState<'idle' | 'saving' | 'saved'>('idle');
  const latest = useRef({ draft, part, onSave });
  const timer = useRef<number | undefined>(undefined);
  const chain = useRef(Promise.resolve());
  const area = useRef<HTMLTextAreaElement>(null);
  useEffect(() => { latest.current = { draft, part, onSave }; });
  const flush = useCallback(() => {
    window.clearTimeout(timer.current);
    timer.current = undefined;
    const { draft: text, part: current, onSave: save } = latest.current;
    const settle = () => { if (document.activeElement !== area.current) setDraft(null); };
    if (text === null || text === current.text) { settle(); return; }
    setState('saving');
    chain.current = chain.current.then(() => save(text)).then(() => { setState('saved'); settle(); }, () => setState('idle'));
  }, []);
  useEffect(() => () => flush(), [flush]);
  const text = draft ?? part.text;
  const hint = part.editable ? 'Changes save on their own, for this service only.' : 'Change these words in the full editor.';
  return <div className="quick-words-wrap">
    <textarea ref={area} className="quick-words" aria-label={`Words of ${part.label}`} title={hint} value={text} readOnly={!part.editable} rows={Math.min(6, Math.max(2, text.split('\n').length))}
      onChange={event => {
        if (draft === null) onType();
        setDraft(event.target.value);
        setState('idle');
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(flush, 450);
      }}
      onBlur={() => { flush(); }}/>
    {part.editable && state !== 'idle' && <small className={`quick-state is-${state}`} role="status">{state === 'saving' ? 'Saving' : 'Saved'}</small>}
  </div>;
}

export default function QuickPanel({ live, program, target, onTarget, onApply, onCue, onEdit, onClose }: Props) {
  const focus = target ?? (program?.active_item_id ? { itemId: program.active_item_id, index: program.active_step_index ?? 0 } : null);
  const item = focus ? live?.items.find(entry => entry.id === focus.itemId) : undefined;
  const close = <button className="quick-close" onClick={onClose} title="Close the quick edit panel"><Icon name="close"/>Close</button>;
  if (!focus || !item || item.kind.kind === 'section') return <section className="quick-panel is-empty" aria-label="Quick edit">
    <header><strong>Nothing on screen</strong><span className="quick-tools">{close}</span></header>
    <p>Click an item or a part to fix its words.</p>
  </section>;
  const source = live?.service.items.find(entry => entry.id === item.id);
  const parts = partsOf(item, source);
  const tabs = tabsOf(parts);
  const part = partAt(parts, focus.index);
  const title = item.title || 'Untitled item';

  return <section className={`quick-panel${target ? ' is-picked' : ''}`} aria-label="Quick edit">
    <header>
      {!target && <span className="lamp" aria-hidden="true"/>}
      <strong>{target ? title : <>On screen now<span>{title}</span></>}</strong>
      <span className="quick-tools">
        <button onClick={() => onCue(item, part?.start ?? focus.index)} title="Put this on air"><Icon name="live"/>Show</button>
        <button onClick={() => onEdit(item.id)} title="Open the full editor for this service">Full editor</button>
        {close}
      </span>
    </header>
    {tabs.length > 1 && <div className="quick-tabs" role="tablist" aria-label={`${title} parts`}>
      {tabs.map(tab => <button key={tab.id} role="tab" aria-selected={tab.id === part?.id} title={tab.label} onClick={() => onTarget({ itemId: item.id, index: tab.start })}>{tab.code}</button>)}
    </div>}
    {part ? <Words key={`${item.id}-${part.id}`} part={part} onType={() => { if (!target) onTarget({ itemId: item.id, index: part.start }); }} onSave={text => onApply(item, part, text)}/>
      : <p className="quick-note">No words to edit on this item.</p>}
  </section>;
}
