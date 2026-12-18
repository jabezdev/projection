import { invoke } from './tauri';

export type AudioBus = 'video' | 'music';

export type ChannelRoute =
  | { mode: 'stereo'; first: number }
  | { mode: 'mono'; channel: number }
  | { mode: 'mono_sum' };

export type BusRoute = {
  device: string | null;
  channels: ChannelRoute;
};

export type AudioRouting = {
  video: BusRoute;
  music: BusRoute;
};

export type AudioDeviceInfo = {
  name: string;
  channels: number;
  rate: number;
  is_default: boolean;
};

export type BusStatus = {
  active_device: string | null;
  channels: number;
  rate: number;
  fallback: boolean;
  unavailable: boolean;
};

export type AudioRoutingStatus = {
  video: BusStatus;
  music: BusStatus;
};

export type AudioLevels = {
  video: number;
  music: number;
  master: number;
};

export type AudioDevices = {
  outputs: AudioDeviceInfo[];
  inputs: AudioDeviceInfo[];
};

export type AudioRoutingState = {
  routing: AudioRouting;
  status: AudioRoutingStatus;
};

export const DEFAULT_CHANNEL_ROUTE: ChannelRoute = { mode: 'stereo', first: 0 };

export const DEFAULT_AUDIO_ROUTING: AudioRouting = {
  video: { device: null, channels: DEFAULT_CHANNEL_ROUTE },
  music: { device: null, channels: DEFAULT_CHANNEL_ROUTE },
};

export type ChannelOption = { key: string; label: string; value: ChannelRoute };

export function channelRouteKey(route: ChannelRoute): string {
  if (route.mode === 'stereo') return `stereo:${route.first}`;
  if (route.mode === 'mono') return `mono:${route.channel}`;
  return 'mono_sum';
}

export function channelOptions(channelCount: number): ChannelOption[] {
  const count = Math.max(2, channelCount);
  const options: ChannelOption[] = [];
  for (let first = 0; first + 1 < count; first += 2) {
    options.push({
      key: `stereo:${first}`,
      label: `Stereo (Ch ${first + 1}-${first + 2})`,
      value: { mode: 'stereo', first },
    });
  }
  options.push({
    key: 'mono_sum',
    label: 'Mono sum (Ch 1+2)',
    value: { mode: 'mono_sum' },
  });
  for (let channel = 0; channel < count; channel++) {
    const side = channel === 0 ? ' (Left)' : channel === 1 ? ' (Right)' : '';
    options.push({
      key: `mono:${channel}`,
      label: `Mono Ch ${channel + 1}${side}`,
      value: { mode: 'mono', channel },
    });
  }
  return options;
}

export function getAudioDevices(): Promise<AudioDevices> {
  return invoke<AudioDevices>('get_audio_devices');
}

export function getAudioRouting(): Promise<AudioRoutingState> {
  return invoke<AudioRoutingState>('get_audio_routing');
}

export function setAudioRouting(routing: AudioRouting): Promise<AudioRoutingStatus> {
  return invoke<AudioRoutingStatus>('set_audio_routing', { routing });
}

export function testAudioBus(bus: AudioBus): Promise<void> {
  return invoke('test_audio_bus', { bus });
}

export function getAudioLevels(): Promise<AudioLevels> {
  return invoke<AudioLevels>('get_audio_levels');
}

export type AudioPlaylistTrack = {
  id: string;
  title: string;
  path: string;
  media_id?: string | null;
};

export type AudioPlaylist = {
  id: string;
  name: string;
  tracks: AudioPlaylistTrack[];
  looping: boolean;
  shuffle: boolean;
  crossfade_ms: number;
};

export type PlaylistPlaybackState = {
  playlist_id: string;
  name: string;
  tracks: AudioPlaylistTrack[];
  order: number[];
  current_index: number;
  looping: boolean;
  shuffle: boolean;
  crossfade_ms: number;
};

export const CROSSFADE_LENGTHS = [0, 2000, 4000, 6000, 8000, 10000];

export function listAudioPlaylists(): Promise<AudioPlaylist[]> {
  return invoke<AudioPlaylist[]>('list_audio_playlists');
}

export function saveAudioPlaylist(playlist: AudioPlaylist): Promise<AudioPlaylist> {
  return invoke<AudioPlaylist>('save_audio_playlist', { playlist });
}

export function deleteAudioPlaylist(id: string): Promise<void> {
  return invoke('delete_audio_playlist', { id });
}

export const PLAYLISTS_CHANGED_EVENT = 'palto:playlists-changed';

export function notifyPlaylistsChanged(): void {
  window.dispatchEvent(new Event(PLAYLISTS_CHANGED_EVENT));
}
