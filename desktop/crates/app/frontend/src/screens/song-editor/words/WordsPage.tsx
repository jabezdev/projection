import { useRef, useState } from 'react';
import type { MediaFile } from '../../../api/models';
import { backgroundPath } from '../../../api/resolve';
import type { Landing } from '../../../song/landing';
import { sectionCode, slides } from '../../../song/song';
import { SlidePreview } from '../../../song/SlidePreview';
import BackgroundButton from '../BackgroundButton';
import OrderBar from './OrderBar';
import PartsList from './PartsList';
import { useLanding } from './useLanding';
import type { SongState } from '../useSongState';

const perOptions: [string, number | null][] = [['As typed', null], ['1', 1], ['2', 2], ['3', 3], ['4', 4]];

export default function WordsPage({ s, backgrounds, land }: { s: SongState; backgrounds: MediaFile[]; land?: Landing }) {
  const area = useRef<HTMLTextAreaElement>(null);
  const [line, setLine] = useState(0);
  const at = s.parsed.at(line);
  const section = s.parsed.sections.find(x => x.id === at?.sectionId) ?? s.parsed.sections[0];
  const shown = section ? slides(section) : [];
  const index = Math.min(at?.slide ?? 0, Math.max(0, shown.length - 1));
  const caret = () => { const t = area.current; if (t) setLine(t.value.slice(0, t.selectionStart).split('\n').length - 1); };
  const jumpTo = (target: number) => {
    const t = area.current;
    if (!t) return;
    const offset = t.value.split('\n').slice(0, target).reduce((n, l) => n + l.length + 1, 0);
    t.focus(); t.setSelectionRange(offset, offset); setLine(target);
    t.scrollTop = Math.max(0, target * 24 - 60);
  };
  useLanding(land, s.sheet, s.parsed.found, jumpTo);
  const jumpToSection = (id: string) => { const part = s.parsed.found.find(f => f.id === id); if (part) jumpTo(part.line); };
  return <div className="song-page song-words">
    <OrderBar sections={s.parsed.sections} arrangement={s.parsed.arrangement} active={section?.id} onJump={jumpToSection} onOrder={s.setOrder}/>
    <div className="song-words-body">
      <PartsList found={s.parsed.found} sections={s.parsed.sections} active={section?.id} onJump={part => jumpTo(part.line)}/>
      <section className="song-sheet" aria-label="Lyrics">
        <div className="song-sheet-head">
          <span className="label-text">Lyrics<small>Paste anything. A blank line starts a new part; [Heading] names a part and keeps blank lines inside it as new slides.</small></span>
          <div className="seam-row song-per-slide" role="group" aria-label="Lines per slide"><span>Lines per slide</span>{perOptions.map(([label, value]) => <button key={label} aria-pressed={s.perSlide === value} onClick={() => s.setPerSlide(value)}>{label}</button>)}</div>
        </div>
        <textarea ref={area} aria-label="Song lyrics" spellCheck value={s.sheet} placeholder={'Paste the lyrics here.\n\nVerses, choruses and the order are found for you.'}
          onChange={e => { s.setSheet(e.target.value); caret(); }} onSelect={caret} onClick={caret} onKeyUp={caret}/>
      </section>
      <aside className="song-words-side">
        <div className="song-preview">
          <SlidePreview text={shown[index] ?? ''} background={backgroundPath(s.background || undefined, backgrounds)}/>
          <div className="song-preview-caption"><span>As on the projection</span>{section && <span className="tabular">{sectionCode(section)}: slide {index + 1} of {Math.max(1, shown.length)}</span>}</div>
        </div>
        <div className="song-field">Background<BackgroundButton value={s.background} backgrounds={backgrounds} onChange={s.setBackground}/></div>
      </aside>
    </div>
  </div>;
}
