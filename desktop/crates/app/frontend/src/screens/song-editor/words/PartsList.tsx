import type { CSSProperties } from 'react';
import type { Section } from '../../../api/models';
import { sectionColor } from '../../../song/song';
import type { Found } from '../../../song/sheet';

export default function PartsList({ found, sections, active, onJump }: { found: Found[]; sections: Section[]; active?: string; onJump: (part: Found) => void }) {
  return <nav className="song-parts" aria-label="Parts">
    <span className="label-text">Parts</span>
    {found.map(part => {
      const section = sections.find(s => s.id === part.id);
      return <button key={part.id} aria-pressed={active === part.id} style={{ '--part-color': section ? sectionColor(section) : undefined } as CSSProperties} title={part.auto ? `Found automatically: ${part.auto}` : undefined} onClick={() => onJump(part)}>
        <span className="part-code-badge">{part.code}</span><span>{part.label}</span>{part.auto && <small>auto</small>}
      </button>;
    })}
    {!found.length && <p className="field-hint">Paste or type the lyrics. Parts appear here.</p>}
    <p className="field-hint">“auto” parts were guessed. Add a heading like [Chorus] above them to set them yourself.</p>
  </nav>;
}
