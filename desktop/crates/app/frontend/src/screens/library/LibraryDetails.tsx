import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import { mediaSource } from '../../library/media';
import type { MediaFile } from '../../api/models';
import { arranged, draftSteps, sectionCode } from '../../song/song';
import { backgroundPath } from '../../api/resolve';
import { authorsText } from '../../song/credits';
import { MediaThumb } from '../../library/Thumbs';
import { SlidePreview } from '../../song/SlidePreview';
import { isVideoPath } from '../../output/preview';
import { useVideoPoster } from '../../library/useVideoPoster';
import { kindName, type Entry } from './entries';

export default function Details({ entry, usedIn, media, busy, onAdd, onEdit, onRename, onDelete }: { entry: Entry; usedIn: string[]; media: MediaFile[]; busy: boolean; onAdd?: () => void; onEdit: () => void; onRename: (title: string) => Promise<void>; onDelete: () => void }) {
  const [title, setTitle] = useState(entry.kind === 'song' ? entry.song.title : entry.media.title);
  const original = entry.kind === 'song' ? entry.song.title : entry.media.title;
  return <aside className="library-detail" aria-label="Details">
    <div className="library-detail-preview">{entry.kind === 'song' ? <SlidePreview text={draftSteps(entry.song.current)[0] || ''} background={backgroundPath(entry.song.current.background, media)}/> : <MediaPreview media={entry.media}/>}</div>
    {entry.kind === 'media'
      ? <form className="library-rename" onSubmit={e => { e.preventDefault(); if (title.trim() && title.trim() !== original) void onRename(title.trim()); }}><label>Title<input aria-label="Title" value={title} onChange={e => setTitle(e.target.value)}/></label>{title.trim() !== original && <button className="primary-action" disabled={busy || !title.trim()}>Rename</button>}</form>
      : <h3>{original}</h3>}
    <dl className="library-facts">
      <dt>Type</dt><dd>{entry.kind === 'song' ? 'Song' : kindName[entry.media.kind]}</dd>
      {entry.kind === 'song' && <>
        {!!entry.song.credits.authors?.length && <><dt>Authors</dt><dd>{authorsText(entry.song.credits.authors)}</dd></>}
        {entry.song.credits.ccli && <><dt>CCLI</dt><dd>{entry.song.credits.ccli}</dd></>}
        {entry.song.credits.copyright && <><dt>Copyright</dt><dd>{entry.song.credits.copyright}</dd></>}
        <dt>Arrangement</dt><dd>{arranged(entry.song.current).map(sectionCode).join(' ') || 'None yet'}</dd>
      </>}
      {entry.kind === 'media' && <><dt>File</dt><dd className="library-path">{entry.media.path?.split(/[\\/]/).pop() ?? 'Missing'}</dd></>}
      <dt>Used in</dt><dd>{usedIn.length ? usedIn.join(', ') : 'No services'}</dd>
    </dl>
    <div className="library-detail-actions">
      {onAdd && <button className="primary-action" disabled={busy} onClick={onAdd}><Icon name="plus"/>Add to service</button>}
      {entry.kind === 'song' && <button className="primary-action" disabled={busy} onClick={onEdit}><Icon name="edit"/>Edit library song</button>}
      <button className="danger-action" disabled={busy} onClick={onDelete}><Icon name="trash"/>Delete</button>
    </div>
  </aside>;
}

function MediaPreview({ media }: { media: MediaFile }) {
  const path = media.path ?? '';
  const poster = useVideoPoster(media.kind === 'video' ? path : '');
  if (media.kind === 'audio') return <div className="library-audio"><Icon name="audio"/><audio controls src={mediaSource(path)} preload="none"/></div>;
  if (media.kind === 'video' || isVideoPath(path)) return <video controls muted src={mediaSource(path)} poster={poster || undefined} preload="metadata"/>;
  return <MediaThumb kind="image" path={path}/>;
}
