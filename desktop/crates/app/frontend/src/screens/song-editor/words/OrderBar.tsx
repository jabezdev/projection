import { useState, type CSSProperties } from 'react';
import type { NamedArrangement, Section } from '../../../api/models';
import { expandAutoChorus, sectionCode, sectionColor, sectionLabel } from '../../../song/song';
import { orderCodes, orderFromCodes } from '../../../song/sheet';

type Props = {
  sections: Section[];
  arrangement: string[];
  autoChorus?: boolean;
  onAutoChorus?: (enabled: boolean) => void;
  arrangements?: NamedArrangement[];
  active?: string;
  onJump: (sectionId: string) => void;
  onOrder: (arrangement: string[]) => void;
};

export default function OrderBar({ sections, arrangement, autoChorus = false, onAutoChorus, arrangements = [], active, onJump, onOrder }: Props) {
  const effective = autoChorus ? expandAutoChorus(sections, arrangement) : arrangement;
  const codes = orderCodes(sections, arrangement);
  const hasChorus = sections.some(s => s.kind === 'chorus');
  const [text, setText] = useState<string | null>(null);
  const commit = () => { if (text !== null && text.trim() !== codes) { const next = orderFromCodes(text, sections); if (next.length) onOrder(next); } setText(null); };
  return <div className="song-order">
    <span className="label-text">Order</span>
    <div className="song-order-chips">{effective.map((id, i) => {
      const section = sections.find(s => s.id === id);
      return section ? <button key={`${id}-${i}`} style={{ '--part-color': sectionColor(section) } as CSSProperties} aria-pressed={active === id} title={sectionLabel(section)} onClick={() => onJump(id)}>{sectionCode(section)}</button> : null;
    })}</div>
    {hasChorus && onAutoChorus && <button className="song-order-toggle" aria-pressed={autoChorus} title="Repeat the primary chorus after each verse automatically" onClick={() => onAutoChorus(!autoChorus)}>Auto chorus</button>}
    {arrangements.length > 0 && <select className="song-order-select" aria-label="Load named arrangement" value="" onChange={e => { const picked = arrangements.find(a => a.id === e.target.value); if (picked) onOrder(picked.sections); }}>
      <option value="">Arrangements…</option>
      {arrangements.map(a => <option key={a.id} value={a.id}>{a.name}</option>)}
    </select>}
    <input aria-label="Order as part codes" title="Type the order, for example V1 C V2 C BR C" value={text ?? codes} onChange={e => setText(e.target.value)} onBlur={commit} onKeyDown={e => { if (e.key === 'Enter') { e.preventDefault(); commit(); } if (e.key === 'Escape') { e.stopPropagation(); setText(null); } }}/>
  </div>;
}
