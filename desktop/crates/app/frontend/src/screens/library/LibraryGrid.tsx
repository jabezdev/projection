import type { MediaFile } from '../../api/models';
import { arranged, draftSteps, sectionCode } from '../../song/song';
import { backgroundPath } from '../../api/resolve';
import { MediaThumb } from '../../library/Thumbs';
import { SlidePreview } from '../../song/SlidePreview';
import { bookLabel } from '../../library/songLabel';
import { key, kindName, type Entry } from './entries';

type Props = { entries: Entry[]; media: MediaFile[]; selected: string | null; missing: Set<string>; empty: string; onSelect: (entry: Entry) => void; onOpen: (entry: Entry) => void };

export default function LibraryGrid({ entries, media, selected, missing, empty, onSelect, onOpen }: Props) {
  return <div className="library-grid" role="list">
    {entries.map(entry => {
      const k = key(entry);
      const lost = entry.kind === 'media' && !!entry.media.path && missing.has(entry.media.path);
      return <button key={k} role="listitem" className="library-tile" aria-pressed={selected === k} onClick={() => onSelect(entry)} onDoubleClick={() => onOpen(entry)}>
        {entry.kind === 'song'
          ? <div className="thumb"><SlidePreview text={draftSteps(entry.song.current)[0] || ''} background={backgroundPath(entry.song.current.background, media)}/></div>
          : <MediaThumb kind={entry.media.kind} path={entry.media.path ?? ''} badge={lost ? 'Missing' : undefined} small/>}
        <strong>{entry.kind === 'song' ? entry.song.title : entry.media.title}</strong>
        <span>{entry.kind === 'song' ? `Song (${arranged(entry.song.current).map(sectionCode).join(' ')})${bookLabel(entry.song) ? `, ${bookLabel(entry.song)}` : ''}` : kindName[entry.media.kind]}</span>
      </button>;
    })}
    {!entries.length && <p className="empty-panel">{empty}</p>}
  </div>;
}
