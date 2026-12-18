import { useEffect, useState, type ReactNode } from 'react';
import type { Change } from './types';
import { invoke } from '../../../api/tauri';
import type { MediaFile, ServiceItem, Song, SongItem, SongVersion } from '../../../api/models';
import SongItemEditor from './SongItemEditor';
import { t } from '../../../i18n';

type Loaded<T> = { id: string; value: T | null };

export default function SongSource({ item, song, songs, media, onChange, notes }: { item: ServiceItem; song: SongItem; songs: Song[]; media: MediaFile[]; onChange: (change: Change) => void; notes: ReactNode }) {
  const listed = songs.find(s => s.id === song.songId);
  const [fetched, setFetched] = useState<Loaded<Song> | null>(null);
  const [pinned, setPinned] = useState<Loaded<SongVersion> | null>(null);
  const isListed = !!listed;
  useEffect(() => {
    if (isListed) return;
    let disposed = false;
    const id = song.songId;
    invoke<Song>('get_song', { id }).then(value => { if (!disposed) setFetched({ id, value }); }, () => { if (!disposed) setFetched({ id, value: null }); });
    return () => { disposed = true; };
  }, [isListed, song.songId]);
  const library = listed ?? (fetched?.id === song.songId ? fetched.value ?? undefined : undefined);
  const wanted = song.versionId && library && song.versionId !== library.current.id ? song.versionId : '';
  useEffect(() => {
    if (!wanted) return;
    let disposed = false;
    invoke<SongVersion>('get_song_version', { id: wanted }).then(value => { if (!disposed) setPinned({ id: wanted, value }); }, () => { if (!disposed) setPinned({ id: wanted, value: null }); });
    return () => { disposed = true; };
  }, [wanted]);
  if (!library) return <div className="item-layout"><p className="empty-panel">{fetched?.id === song.songId ? t("This song is no longer in the library.") : t("Loading this song…")}</p>{notes}</div>;
  const version = !wanted ? library.current : pinned?.id === wanted ? pinned.value : undefined;
  if (version === null) return <div className="item-layout"><p className="empty-panel">{t("The version of this song kept by the service can't be loaded.")}</p>{notes}</div>;
  if (!version) return <div className="item-layout"><p className="empty-panel">{t("Loading this song…")}</p></div>;
  return <SongItemEditor item={item} song={song} library={library} version={version} media={media} onChange={onChange} notes={notes}/>;
}
