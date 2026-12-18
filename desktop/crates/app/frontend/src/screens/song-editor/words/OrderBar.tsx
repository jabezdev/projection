import { useState, type CSSProperties } from 'react';
import type { Section } from '../../../api/models';
import { sectionCode, sectionColor, sectionLabel } from '../../../song/song';
import { orderCodes, orderFromCodes } from '../../../song/sheet';
import { t } from '../../../i18n';

type Props = { sections: Section[]; arrangement: string[]; active?: string; onJump: (sectionId: string) => void; onOrder: (arrangement: string[]) => void };

export default function OrderBar({ sections, arrangement, active, onJump, onOrder }: Props) {
  const codes = orderCodes(sections, arrangement);
  const [text, setText] = useState<string | null>(null);
  const commit = () => { if (text !== null && text.trim() !== codes) { const next = orderFromCodes(text, sections); if (next.length) onOrder(next); } setText(null); };
  return <div className="song-order">
    <span className="label-text">{t("Order")}</span>
    <div className="song-order-chips">{arrangement.map((id, i) => {
      const section = sections.find(s => s.id === id);
      return section ? <button key={`${id}-${i}`} style={{ '--part-color': sectionColor(section) } as CSSProperties} aria-pressed={active === id} title={sectionLabel(section)} onClick={() => onJump(id)}>{sectionCode(section)}</button> : null;
    })}</div>
    <input aria-label={t("Order as part codes")} title={t("Type the order, for example V1 C V2 C BR C")} value={text ?? codes} onChange={e => setText(e.target.value)} onBlur={commit} onKeyDown={e => { if (e.key === 'Enter') { e.preventDefault(); commit(); } if (e.key === 'Escape') { e.stopPropagation(); setText(null); } }}/>
  </div>;
}
