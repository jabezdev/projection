import type { ReactNode } from 'react';
import type { Change } from './types';
import { Icon } from '../../../ui/Icons';
import type { MediaFile, ServiceItem, Song, SongItem, SongVersion } from '../../../api/models';
import { fromServiceDraft, serviceDraft, type SongDraft } from '../../../song/song';
import SongWorkspace from '../../song-editor/SongWorkspace';


const edited = (item: ServiceItem) => item.content.kind === 'song' && (!!item.content.arrangement || item.title !== undefined || item.background !== undefined || item.content.key !== undefined);

export default function SongItemEditor({ item, song, library, version, media, onChange, notes }: { item: ServiceItem; song: SongItem; library: Song; version: SongVersion; media: MediaFile[]; onChange: (change: Change) => void; notes?: ReactNode }) {
  const draft: SongDraft = { ...serviceDraft(song, version), background: item.background ?? version.background };
  const title = item.title ?? library.title;
  const write = (next: SongDraft, nextTitle = title, key = song.key) => onChange(i => i.content.kind !== 'song' ? i : {
    ...i,
    title: nextTitle === library.title ? undefined : nextTitle,
    background: next.background === version.background ? undefined : next.background,
    content: { ...i.content, key, arrangement: fromServiceDraft(next, version) },
  });
  const revert = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, title: undefined, background: undefined, content: { ...i.content, key: undefined, arrangement: undefined } });
  const notice = <>
    {song.versionId && <div className="edited-notice" role="status"><Icon name="edit"/><span>This service keeps version {version.number} of the song. Library changes don't reach it.</span></div>}
    {library.archived && <div className="edited-notice" role="status"><Icon name="edit"/><span>This song is archived in the library. The service still shows it.</span></div>}
    {edited(item) && <div className="edited-notice" role="status"><Icon name="edit"/><span>Edited for this service. The library song is unchanged.</span><button onClick={revert}>Use library version</button></div>}
  </>;
  const details = <>
    <label className="song-field">Key for this service<input aria-label="Key for this service" placeholder={library.key ?? 'Library key'} value={song.key ?? ''} onChange={e => write(draft, title, e.target.value.trim() || undefined)}/></label>
    {notes}
  </>;
  return <SongWorkspace title={title} onTitle={next => write(draft, next)} song={draft} onSong={next => write(next)} backgrounds={media} notice={notice} details={details}/>;
}
