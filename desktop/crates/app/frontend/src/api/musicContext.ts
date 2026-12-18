import { createContext, useContext } from 'react';
import type { PlaylistPlaybackState } from './audio';
import type { PlaybackState } from './playback';

export const MusicContext = createContext<PlaybackState | null>(null);
export const MusicPlaylistContext = createContext<PlaylistPlaybackState | null>(null);
export const useMusicOn = (itemId: string) => useContext(MusicContext)?.item_id === itemId;
