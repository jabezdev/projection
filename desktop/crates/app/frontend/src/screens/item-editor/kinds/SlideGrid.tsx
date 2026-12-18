import { useState } from 'react';
import { Icon } from '../../../ui/Icons';
import { Background } from '../../../song/SlidePreview';
import { t } from '../../../i18n';

export default function SlideGrid({ paths, onChange }: { paths: string[]; onChange: (paths: string[]) => void }) {
  const [dragged, setDragged] = useState<number | null>(null);
  return <div className="slide-grid">{paths.map((path, index) => <div key={`${index}-${path}`} className={`slide-grid-item ${dragged === index ? 'is-dragging' : ''}`} draggable
    onDragStart={() => setDragged(index)} onDragEnd={() => setDragged(null)} onDragOver={e => e.preventDefault()}
    onDrop={e => { e.preventDefault(); if (dragged === null || dragged === index) return; const next = [...paths]; const [moved] = next.splice(dragged, 1); next.splice(index, 0, moved); onChange(next); setDragged(null); }}>
    <div className="thumb"><Background path={path} fit="contain"/><span className="thumb-badge">{index + 1}</span></div>
    <button className="slide-grid-remove icon-button" aria-label={t("Remove slide {v}", { v: index + 1 })} disabled={paths.length < 2} onClick={() => onChange(paths.filter((_, i) => i !== index))}><Icon name="close"/></button>
  </div>)}</div>;
}
