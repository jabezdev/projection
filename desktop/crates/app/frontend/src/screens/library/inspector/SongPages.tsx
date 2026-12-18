import type { CSSProperties } from 'react';
import type { MediaFile, Song } from '../../../api/models';
import { arranged, sectionCode, sectionColor, sectionLabel, slides } from '../../../song/song';
import { backgroundPath } from '../../../api/resolve';
import { authorsText } from '../../../song/credits';
import { SlidePreview } from '../../../song/SlidePreview';
import { anchorLabel, anchorOptions } from '../../cues/anchors';
import { useThemeList } from '../../themes/useThemeList';
import { t } from '../../../i18n';

export function Slides({ song, media }: { song: Song; media: MediaFile[] }) {
  const background = backgroundPath(song.current.background, media);
  const parts = arranged(song.current);
  if (!parts.length) return <p className="empty-panel">{t("No lyrics yet.")}</p>;
  return <div className="library-slides">{parts.map((part, i) => <section key={`${part.id}-${i}`}>
    <span className="part-code-badge" style={{ '--part-color': sectionColor(part) } as CSSProperties}>{sectionCode(part)}</span>
    <div>{slides(part).map((text, j) => <div key={j} className="thumb"><SlidePreview text={text} background={background}/></div>)}</div>
  </section>)}</div>;
}

export function Arrangement({ song }: { song: Song }) {
  const parts = arranged(song.current);
  return <div className="library-arrangement">
    <ol>{parts.map((part, i) => <li key={`${part.id}-${i}`}><span className="part-code-badge" style={{ '--part-color': sectionColor(part) } as CSSProperties}>{sectionCode(part)}</span>{sectionLabel(part)}<small>{t("{length} slides", { length: slides(part).length })}</small></li>)}</ol>
    {!parts.length && <p className="empty-panel">{t("No arrangement yet.")}</p>}
    <p className="field-hint">{t("Change the order in the song editor. A service can still use its own order.")}</p>
  </div>;
}

export function Graphics({ song }: { song: Song }) {
  const themes = useThemeList(() => {});
  const cues = song.current.cues ?? [];
  const options = anchorOptions(song.current.sections);
  if (!cues.length) return <p className="empty-panel">{t("No graphics yet. Add them on the song editor’s Graphics page.")}</p>;
  return <ul className="library-list">{cues.map(cue => <li key={cue.id}>
    <strong>{Object.values(cue.fields).find(v => v.trim()) || t("Graphic")}</strong>
    <span>{anchorLabel(cue, options)}</span>
    <small>{themes.find(t => t.id === cue.themeId)?.name ?? t("No preset")}</small>
  </li>)}</ul>;
}

export function Credits({ song }: { song: Song }) {
  const c = song.credits;
  const rows: [string, string | undefined][] = [[t("Authors"), authorsText(c.authors)], [t("CCLI"), c.ccli], [t("Key"), song.key], [t("Copyright"), c.copyright], [t("Publisher"), c.publisher], [t("Year"), c.year?.toString()]];
  return <dl className="library-facts">{rows.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value || t("Not set")}</dd></div>)}</dl>;
}
