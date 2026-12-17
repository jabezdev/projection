import type { CSSProperties } from 'react';
import { newId, type Section, type SectionKind } from '../../../api/models';
import { kindColor, sectionKinds } from '../../../song/song';
import LyricPart from '../LyricPart';
import type { SongState } from '../useSongState';

type Props = { s: SongState; active?: string; onCaret: (partId: string, slide: number) => void };

export default function PartCards({ s, active, onCaret }: Props) {
  const { sections, arrangement } = s.parsed;
  const setPart = (id: string, patch: Partial<Section>) => s.setDraft(sections.map(p => p.id === id ? { ...p, ...patch } : p), arrangement);
  function addPart(kind: SectionKind) {
    const id = newId();
    const number = kind === 'other' ? undefined : Math.max(0, ...sections.filter(p => p.kind === kind).map(p => p.number ?? 1)) + 1;
    s.setDraft([...sections, { id, kind, number, lyrics: '' }], [...arrangement, id]);
    requestAnimationFrame(() => document.getElementById(`lyrics-${id}`)?.focus());
  }
  return <div className="song-cards">
    <div className="add-parts" role="group" aria-label="Add a part">{sectionKinds.map(({ kind, label }) => <button key={kind} style={{ '--part-color': kindColor(kind) } as CSSProperties} onClick={() => addPart(kind)}><span className="part-dot"/>{label}</button>)}</div>
    <div className="song-cards-scroll">
      {!sections.length && <p className="empty-panel">Add a part above, then type or paste its lyrics. Each part is added to the order.</p>}
      {sections.map(part => <LyricPart key={part.id} part={part} active={active === part.id}
        onLyrics={lyrics => setPart(part.id, { lyrics })} onColor={color => setPart(part.id, { color })} onName={name => setPart(part.id, { name: name || undefined })}
        onCaret={slide => onCaret(part.id, slide)} onArrange={() => s.setDraft(sections, [...arrangement, part.id])}
        onDelete={() => s.setDraft(sections.filter(p => p.id !== part.id), arrangement.filter(id => id !== part.id))}/>)}
    </div>
  </div>;
}
