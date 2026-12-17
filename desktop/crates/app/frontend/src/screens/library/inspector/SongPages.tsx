import type { CSSProperties } from 'react';
import type { MediaFile, Song } from '../../../api/models';
import type { Hit } from '../../../library/search';
import { arranged, sectionCode, sectionColor, sectionLabel, slides } from '../../../song/song';
import { backgroundPath } from '../../../api/resolve';
import { authorsText } from '../../../song/credits';
import { SlidePreview } from '../../../song/SlidePreview';
import { anchorLabel, anchorOptions } from '../../cues/anchors';
import { useThemeList } from '../../themes/useThemeList';

export function Slides({ song, media, hit }: { song: Song; media: MediaFile[]; hit?: Hit }) {
  const background = backgroundPath(song.current.background, media);
  const parts = arranged(song.current);
  if (!parts.length) return <p className="empty-panel">No lyrics yet.</p>;
  return <div className="library-slides">{parts.map((part, i) => <section key={`${part.id}-${i}`}>
    <span className="part-code-badge" style={{ '--part-color': sectionColor(part) } as CSSProperties}>{sectionCode(part)}</span>
    <div>{slides(part).map((text, j) => <div key={j} className={`thumb${hit?.sectionId === part.id && hit.slide === j ? ' is-hit' : ''}`}><SlidePreview text={text} background={background}/></div>)}</div>
  </section>)}</div>;
}

export function Arrangement({ song }: { song: Song }) {
  const parts = arranged(song.current);
  return <div className="library-arrangement">
    <ol>{parts.map((part, i) => <li key={`${part.id}-${i}`}><span className="part-code-badge" style={{ '--part-color': sectionColor(part) } as CSSProperties}>{sectionCode(part)}</span>{sectionLabel(part)}<small>{slides(part).length} slides</small></li>)}</ol>
    {!parts.length && <p className="empty-panel">No arrangement yet.</p>}
    <p className="field-hint">Change the order in the song editor. A service can still use its own order.</p>
  </div>;
}

export function Graphics({ song }: { song: Song }) {
  const themes = useThemeList(() => {});
  const cues = song.current.cues ?? [];
  const options = anchorOptions(song.current.sections);
  if (!cues.length) return <p className="empty-panel">No graphics yet. Add them on the song editor’s Graphics page.</p>;
  return <ul className="library-list">{cues.map(cue => <li key={cue.id}>
    <strong>{Object.values(cue.fields).find(v => v.trim()) || 'Graphic'}</strong>
    <span>{anchorLabel(cue, options)}</span>
    <small>{themes.find(t => t.id === cue.themeId)?.name ?? 'No preset'}</small>
  </li>)}</ul>;
}

export function Credits({ song }: { song: Song }) {
  const c = song.credits;
  const rows: [string, string | undefined][] = [['Songbook', c.songbook], ['Number', c.number], ['Also known as', c.alternateTitle], ['Authors', authorsText(c.authors)], ['CCLI', c.ccli], ['Key', song.key], ['Tempo', c.tempo?.toString()], ['Copyright', c.copyright], ['Publisher', c.publisher], ['Year', c.year?.toString()]];
  return <dl className="library-facts">{rows.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value || 'Not set'}</dd></div>)}</dl>;
}
