import { useCallback, useEffect, useState } from 'react';
import { listAudioPlaylists, PLAYLISTS_CHANGED_EVENT, type AudioPlaylist } from '../../../api/audio';

export function usePlaylists(onError?: (message: string) => void) {
  const [playlists, setPlaylists] = useState<AudioPlaylist[]>([]);

  const reload = useCallback(() => {
    void listAudioPlaylists()
      .then(setPlaylists)
      .catch(e => onError?.(String(e)));
  }, [onError]);

  useEffect(() => {
    reload();
    const handle = () => reload();
    window.addEventListener(PLAYLISTS_CHANGED_EVENT, handle);
    return () => window.removeEventListener(PLAYLISTS_CHANGED_EVENT, handle);
  }, [reload]);

  return { playlists, reload };
}
