import type { ReactNode } from 'react';
import type { Change } from './types';
import { Icon } from '../../../ui/Icons';
import type { EmphasisCue, MediaFile, ServiceItem, Song, SongItem, SongVersion } from '../../../api/models';
import { fromServiceDraft, serviceDraft, type SongDraft } from '../../../song/song';
import SongWorkspace from '../../song-editor/SongWorkspace';


const edited = (item: ServiceItem) => item.content.kind === 'song' && (!!item.content.arrangement || !!item.content.arrangementId || !!item.content.cues || item.title !== undefined || item.background !== undefined || item.content.key !== undefined);

export default function SongItemEditor({ item, song, library, version, media, onChange, notes, onError }: { item: ServiceItem; song: SongItem; library: Song; version: SongVersion; media: MediaFile[]; onChange: (change: Change) => void; notes?: ReactNode; onError?: (message: string) => void }) {
  const draft: SongDraft = { ...serviceDraft(song, version), background: item.background ?? version.background };
  const title = item.title ?? library.title;
  const write = (next: SongDraft, nextTitle = title, key = song.key, arrangementId = song.arrangementId) => onChange(i => i.content.kind !== 'song' ? i : {
    ...i,
    title: nextTitle === library.title ? undefined : nextTitle,
    background: next.background === version.background ? undefined : next.background,
    content: { ...i.content, key, arrangementId, arrangement: fromServiceDraft(next, version, arrangementId) },
  });
  const setCues = (cues: EmphasisCue[]) => onChange(i => i.content.kind !== 'song' ? i : { ...i, content: { ...i.content, cues } });
  const resetCues = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, content: { ...i.content, cues: undefined } });
  const revert = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, title: undefined, background: undefined, content: { ...i.content, key: undefined, arrangement: undefined, arrangementId: undefined, cues: undefined } });
  const notice = <>
    {song.versionId && <div className="edited-notice" role="status"><Icon name="edit"/><span>This service keeps version {version.number} of the song. Library changes don't reach it.</span></div>}
    {library.archived && <div className="edited-notice" role="status"><Icon name="edit"/><span>This song is archived in the library. The service still shows it.</span></div>}
    {edited(item) && <div className="edited-notice" role="status"><Icon name="edit"/><span>Edited for this service. The library song is unchanged.</span><button onClick={revert}>Use library version</button></div>}
  </>;
  const details = <>
    {(version.arrangements?.length ?? 0) > 0 && <label className="song-field">Arrangement
      <select aria-label="Arrangement for this service" value={song.arrangementId ?? ''} onChange={e => {
        const nextId = e.target.value || undefined;
        onChange(i => i.content.kind !== 'song' ? i : { ...i, content: { ...i.content, arrangementId: nextId, arrangement: undefined } });
      }}>
        <option value="">Default</option>
        {version.arrangements!.map(a => <option key={a.id} value={a.id}>{a.name}</option>)}
      </select>
    </label>}
    <label className="song-field">Key for this service<input aria-label="Key for this service" placeholder={library.key ?? 'Library key'} value={song.key ?? ''} onChange={e => write(draft, title, e.target.value.trim() || undefined)}/></label>
    {notes}
    {song.cues && <div className="edited-notice" role="status"><Icon name="sparkle"/><span>Graphics changed for this service only.</span><button onClick={resetCues}>Use the song's graphics</button></div>}
  </>;
  return <SongWorkspace title={title} onTitle={next => write(draft, next)} song={draft} onSong={next => write(next)} backgrounds={media} notice={notice} details={details}
    cues={song.cues ?? version.cues ?? []} onCues={setCues} onError={onError}/>;
}
