import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke, listen } from '../api/tauri';
import type { MediaFile, Service, Song } from '../api/models';

export type Catalog = { songs: Song[]; refresh: () => Promise<void>; refreshServices: () => Promise<void> };

export function useCatalog(setMedia: (media: MediaFile[]) => void, setServices: (services: Service[]) => void): Catalog {
  const [songs, setSongs] = useState<Song[]>([]);
  const refresh = useCallback(async () => {
    const [list, assets] = await Promise.all([invoke<Song[]>('list_songs'), invoke<MediaFile[]>('list_media')]);
    setSongs(list); setMedia(assets);
  }, [setMedia]);
  const refreshServices = useCallback(async () => { setServices(await invoke<Service[]>('list_services')); }, [setServices]);
  const refreshAll = useRef(async () => {});
  useEffect(() => { refreshAll.current = async () => { await Promise.all([refreshServices(), refresh()]); }; });
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let timer: number | undefined;
    void listen<string[]>('library:changed', () => { window.clearTimeout(timer); timer = window.setTimeout(() => void refreshAll.current().catch(() => {}), 400); }).then(u => { unlisten = u; });
    return () => { unlisten?.(); window.clearTimeout(timer); };
  }, []);
  return { songs, refresh, refreshServices };
}
