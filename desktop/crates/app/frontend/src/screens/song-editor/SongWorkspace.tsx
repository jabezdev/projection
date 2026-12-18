import { useState, type CSSProperties, type ReactNode } from 'react';
import { newId, type EmphasisCue, type MediaFile, type Section, type SectionKind } from '../../api/models';
import CueList from '../cues/CueList';
import { arranged, kindColor, sectionCode, sectionKinds, slides, type SongDraft } from '../../song/song';
import { SlidePreview } from '../../song/SlidePreview';
import { backgroundPath } from '../../api/resolve';
import LyricPart from './LyricPart';
import Arrangement from './Arrangement';
import BackgroundButton from './BackgroundButton';
import { t } from '../../i18n';

type Props = {
  title: string;
  onTitle: (title: string) => void;
  song: SongDraft;
  onSong: (song: SongDraft) => void;
  backgrounds: MediaFile[];
  notice?: ReactNode;
  details?: ReactNode;
  autoFocusTitle?: boolean;
  cues?: EmphasisCue[];
  onCues?: (cues: EmphasisCue[]) => void;
  onError?: (message: string) => void;
};

type Part = Section;

export default function SongWorkspace({ title, onTitle, song, onSong, backgrounds, notice, details, autoFocusTitle, cues, onCues, onError = () => {} }: Props) {
  const [cursor, setCursor] = useState<{ partId: string; slide: number } | null>(null);
  const update = (patch: Partial<SongDraft>) => onSong({ ...song, ...patch });
  const setPart = (id: string, patch: Partial<Part>) => update({ sections: song.sections.map(p => p.id === id ? { ...p, ...patch } : p) });
  function addPart(kind: SectionKind) {
    const id = newId();
    const numbered = kind !== 'other';
    const number = numbered ? Math.max(0, ...song.sections.filter(p => p.kind === kind).map(p => p.number ?? 1)) + 1 : undefined;
    onSong({ ...song, sections: [...song.sections, { id, kind, number, lyrics: '' }], arrangement: [...song.arrangement, id] });
    requestAnimationFrame(() => document.getElementById(`lyrics-${id}`)?.focus());
  }
  const cursorPart = cursor && song.sections.find(p => p.id === cursor.partId);
  const shownPart = cursorPart || arranged(song)[0] || song.sections[0];
  const shownSlides = shownPart ? slides(shownPart) : [];
  const shownIndex = cursorPart ? Math.min(cursor.slide, Math.max(0, shownSlides.length - 1)) : 0;
  return <div className="song-workspace">
    <section className="song-text" aria-label={t("Lyrics")}>
      <div className="song-text-head">
        <span className="label-text">{t("Lyrics")} <small>{t("A blank line starts a new slide")}</small></span>
        <div className="add-parts" role="group" aria-label={t("Add a part")}>{sectionKinds.map(({ kind, label }) => <button key={kind} style={{ '--part-color': kindColor(kind) } as CSSProperties} onClick={() => addPart(kind)}><span className="part-dot"/>{label}</button>)}</div>
      </div>
      <div className="song-text-scroll">
        {!song.sections.length && <p className="empty-panel">{t("Add a part above, then type or paste its lyrics. Each part is added to the arrangement.")}</p>}
        {song.sections.map(part => <LyricPart key={part.id} part={part} active={shownPart?.id === part.id}
          onLyrics={lyrics => setPart(part.id, { lyrics })}
          onColor={color => setPart(part.id, { color })}
          onName={name => setPart(part.id, { name: name || undefined })}
          onCaret={slide => setCursor({ partId: part.id, slide })}
          onArrange={() => update({ arrangement: [...song.arrangement, part.id] })}
          onDelete={() => update({ sections: song.sections.filter(p => p.id !== part.id), arrangement: song.arrangement.filter(id => id !== part.id) })}/>)}
      </div>
    </section>
    <aside className="song-panel" aria-label={t("Song details and preview")}>
      {notice}
      <div className="song-preview">
        <SlidePreview text={shownSlides[shownIndex] || ''} background={backgroundPath(song.background, backgrounds)}/>
        <div className="song-preview-caption"><span>{t("As on the projection")}</span>{shownPart && <span className="tabular">{t("{v}: slide {v2} of {v3}", { v: sectionCode(shownPart), v2: shownIndex + 1, v3: Math.max(1, shownSlides.length) })}</span>}</div>
      </div>
      <label className="song-field song-title-field">{t("Title")}<input aria-label={t("Song title")} placeholder={t("Untitled song")} value={title} autoFocus={autoFocusTitle} onChange={e => onTitle(e.target.value)}/></label>
      {details}
      <Arrangement song={song} onChange={arrangement => update({ arrangement })} onPreview={partId => setCursor({ partId, slide: 0 })}/>
      <div className="song-field">{t("Background")}<BackgroundButton value={song.background ?? ''} backgrounds={backgrounds} onChange={background => update({ background: background || undefined })}/></div>
      {cues && onCues && <CueList sections={song.sections} cues={cues} onChange={onCues} anchor={shownPart ? { sectionId: shownPart.id, slide: shownIndex } : undefined} onError={onError}/>}
    </aside>
  </div>;
}

