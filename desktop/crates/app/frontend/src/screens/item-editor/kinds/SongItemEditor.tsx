import type { ReactNode } from 'react';
import type { Change } from './types';
import { Icon } from '../../../ui/Icons';
import type { EmphasisCue, MediaFile, ServiceItem, Song, SongItem, SongVersion } from '../../../api/models';
import { fromServiceDraft, serviceDraft, type SongDraft } from '../../../song/song';
import SongWorkspace from '../../song-editor/SongWorkspace';
import { t } from '../../../i18n';


const edited = (item: ServiceItem) => item.content.kind === 'song' && (!!item.content.arrangement || !!item.content.cues || item.title !== undefined || item.background !== undefined || item.content.key !== undefined);

export default function SongItemEditor({ item, song, library, version, media, onChange, notes, onError }: { item: ServiceItem; song: SongItem; library: Song; version: SongVersion; media: MediaFile[]; onChange: (change: Change) => void; notes?: ReactNode; onError?: (message: string) => void }) {
  const draft: SongDraft = { ...serviceDraft(song, version), background: item.background ?? version.background };
  const title = item.title ?? library.title;
  const write = (next: SongDraft, nextTitle = title, key = song.key) => onChange(i => i.content.kind !== 'song' ? i : {
    ...i,
    title: nextTitle === library.title ? undefined : nextTitle,
    background: next.background === version.background ? undefined : next.background,
    content: { ...i.content, key, arrangement: fromServiceDraft(next, version) },
  });
  const setCues = (cues: EmphasisCue[]) => onChange(i => i.content.kind !== 'song' ? i : { ...i, content: { ...i.content, cues } });
  const resetCues = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, content: { ...i.content, cues: undefined } });
  const revert = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, title: undefined, background: undefined, content: { ...i.content, key: undefined, arrangement: undefined, cues: undefined } });
  const notice = <>
    {song.versionId && <div className="edited-notice" role="status"><Icon name="edit"/><span>{t("This service keeps version {number} of the song. Library changes don't reach it.", { number: version.number })}</span></div>}
    {library.archived && <div className="edited-notice" role="status"><Icon name="edit"/><span>{t("This song is archived in the library. The service still shows it.")}</span></div>}
    {edited(item) && <div className="edited-notice" role="status"><Icon name="edit"/><span>{t("Edited for this service. The library song is unchanged.")}</span><button onClick={revert}>{t("Use library version")}</button></div>}
  </>;
  const details = <>
    <label className="song-field">{t("Key for this service")}<input aria-label={t("Key for this service")} placeholder={library.key ?? t("Library key")} value={song.key ?? ''} onChange={e => write(draft, title, e.target.value.trim() || undefined)}/></label>
    {notes}
    {song.cues && <div className="edited-notice" role="status"><Icon name="sparkle"/><span>{t("Graphics changed for this service only.")}</span><button onClick={resetCues}>{t("Use the song's graphics")}</button></div>}
  </>;
  return <SongWorkspace title={title} onTitle={next => write(draft, next)} song={draft} onSong={next => write(next)} backgrounds={media} notice={notice} details={details}
    cues={song.cues ?? version.cues ?? []} onCues={setCues} onError={onError}/>;
}
