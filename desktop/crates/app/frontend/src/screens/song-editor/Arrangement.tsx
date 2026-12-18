import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { Icon } from '../../ui/Icons';
import { arranged, sectionCode, sectionColor, sectionLabel, type SongDraft } from '../../song/song';
import { t } from '../../i18n';

export default function Arrangement({ song, onChange, onPreview }: { song: SongDraft; onChange: (arrangement: string[]) => void; onPreview: (partId: string) => void }) {
  const [dragging, setDragging] = useState<number | null>(null);
  const [adding, setAdding] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!adding) return;
    const away = (e: PointerEvent) => { if (!menu.current?.contains(e.target as Node)) setAdding(false); };
    document.addEventListener('pointerdown', away);
    return () => document.removeEventListener('pointerdown', away);
  }, [adding]);
  const parts = arranged(song);
  return <div className="song-field">{t("Arrangement")}
    <div className="arrangement-chips" role="list" aria-label={t("Arrangement")}>
      {parts.map((part, index) => <span key={`${part.id}-${index}`} role="listitem" className={`arrangement-chip ${dragging === index ? 'is-dragging' : ''}`} style={{ '--part-color': sectionColor(part) } as CSSProperties} draggable
        onDragStart={e => { setDragging(index); e.dataTransfer.setData('text/plain', String(index)); e.dataTransfer.effectAllowed = 'move'; }}
        onDragEnd={() => setDragging(null)} onDragOver={e => e.preventDefault()}
        onDrop={e => { e.preventDefault(); if (dragging === null || dragging === index) return; const next = [...song.arrangement]; const [id] = next.splice(dragging, 1); next.splice(index, 0, id); onChange(next); setDragging(null); }}>
        <button className="arrangement-code" onClick={() => onPreview(part.id)} title={t("{v} (drag to reorder)", { v: sectionLabel(part) })}>{sectionCode(part)}</button>
        <button className="arrangement-remove" aria-label={t("Remove {v}, position {v2}", { v: sectionCode(part), v2: index + 1 })} onClick={() => onChange(song.arrangement.filter((_, i) => i !== index))}><Icon name="close"/></button>
      </span>)}
      <div className="arrangement-add" ref={menu}>
        <button className="arrangement-add-key" aria-haspopup="menu" aria-expanded={adding} disabled={!song.sections.length} onClick={() => setAdding(!adding)}><Icon name="plus"/>{t("Part")}</button>
        {adding && <div className="arrangement-menu" role="menu">{song.sections.map(part => <button role="menuitem" key={part.id} style={{ '--part-color': sectionColor(part) } as CSSProperties} onClick={() => { onChange([...song.arrangement, part.id]); setAdding(false); }}><span className="part-dot"/>{sectionCode(part)}<small>{sectionLabel(part)}</small></button>)}</div>}
      </div>
    </div>
    {!parts.length && <small className="field-hint">{t("Add parts to set the order they are sung in.")}</small>}
  </div>;
}
