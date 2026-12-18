import { useCallback, useEffect, useState } from 'react';
import {
  channelOptions,
  channelRouteKey,
  DEFAULT_AUDIO_ROUTING,
  getAudioDevices,
  getAudioRouting,
  setAudioRouting,
  testAudioBus,
  type AudioBus,
  type AudioDeviceInfo,
  type AudioPlaylist,
  type AudioRouting,
  type AudioRoutingStatus,
  type BusRoute,
  type BusStatus,
} from '../../../api/audio';
import type { MediaFile } from '../../../api/models';
import { playMusicPlaylist } from '../../../api/playback';
import { invoke } from '../../../api/tauri';
import { usePlaylists } from '../../../columns/outputs/audio/usePlaylists';
import PlaylistEditorModal from '../../../modals/playlist/PlaylistEditorModal';
import { Icon } from '../../../ui/Icons';
import RecordingSettings from './RecordingSettings';

type Props = { onError: (message: string) => void };

function deviceChannels(devices: AudioDeviceInfo[], chosen: string | null, status?: BusStatus): number {
  const match = chosen ? devices.find(d => d.name === chosen) : devices.find(d => d.is_default);
  return Math.max(2, match?.channels ?? status?.channels ?? 2);
}

function statusLine(route: BusRoute, status?: BusStatus): { text: string; problem: boolean } {
  if (!status) return { text: 'Checking audio output…', problem: false };
  if (status.unavailable) return { text: 'Audio output unavailable, retrying…', problem: true };
  const details = status.rate ? ` (${status.channels} ch, ${(status.rate / 1000).toFixed(1).replace(/\.0$/, '')} kHz)` : '';
  if (status.fallback && route.device) {
    return { text: `${route.device} not found; using ${status.active_device ?? 'system default'}${details}`, problem: true };
  }
  return { text: `Active: ${status.active_device ?? 'System default'}${details}`, problem: false };
}

export default function AudioSettings({ onError }: Props) {
  const [outputs, setOutputs] = useState<AudioDeviceInfo[]>([]);
  const [inputs, setInputs] = useState<AudioDeviceInfo[]>([]);
  const [routing, setRouting] = useState<AudioRouting>(DEFAULT_AUDIO_ROUTING);
  const [status, setStatus] = useState<AudioRoutingStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [testing, setTesting] = useState<AudioBus | null>(null);
  const [media, setMedia] = useState<MediaFile[]>([]);
  const [editing, setEditing] = useState<{ playlist: AudioPlaylist | null } | null>(null);
  const { playlists } = usePlaylists(onError);

  const load = useCallback(async () => {
    const [devices, state, files] = await Promise.all([getAudioDevices(), getAudioRouting(), invoke<MediaFile[]>('list_media')]);
    return { outputs: devices.outputs, inputs: devices.inputs, routing: state.routing, status: state.status, files: files ?? [] };
  }, []);

  useEffect(() => {
    let cancelled = false;
    void load().then(data => {
      if (cancelled) return;
      setOutputs(data.outputs);
      setInputs(data.inputs);
      setRouting(data.routing);
      setStatus(data.status);
      setMedia(data.files);
    }).catch(e => {
      if (!cancelled) onError(String(e));
    }).finally(() => {
      if (!cancelled) setLoading(false);
    });
    return () => { cancelled = true; };
  }, [load, onError]);

  const refresh = async () => {
    setLoading(true);
    try {
      const data = await load();
      setOutputs(data.outputs);
      setInputs(data.inputs);
      setRouting(data.routing);
      setStatus(data.status);
      setMedia(data.files);
    } catch (e) {
      onError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const apply = async (next: AudioRouting) => {
    setRouting(next);
    try {
      const nextStatus = await setAudioRouting(next);
      setStatus(nextStatus);
    } catch (e) {
      onError(String(e));
    }
  };

  const runTest = async (bus: AudioBus) => {
    setTesting(bus);
    try {
      await testAudioBus(bus);
    } catch (e) {
      onError(String(e));
    } finally {
      window.setTimeout(() => setTesting(current => current === bus ? null : current), 600);
    }
  };

  const renderBus = (bus: AudioBus, title: string, help: string) => {
    const route = routing[bus];
    const busStatus = status?.[bus];
    const chCount = deviceChannels(outputs, route.device, busStatus);
    const options = channelOptions(chCount);
    const currentKey = channelRouteKey(route.channels);
    const hasMissingDevice = Boolean(route.device && !outputs.some(d => d.name === route.device));
    const info = statusLine(route, busStatus);
    return <div className="audio-bus-row">
      <div className="audio-bus-head">
        <strong>{title}</strong>
        <button type="button" className="audio-test-btn" disabled={testing !== null} onClick={() => void runTest(bus)}>
          <Icon name="volume"/><span>{testing === bus ? 'Playing…' : 'Test chime'}</span>
        </button>
      </div>
      <div className="audio-bus-grid">
        <label>
          Output device
          <select value={route.device ?? ''} disabled={loading} onChange={e => void apply({
            ...routing,
            [bus]: { ...route, device: e.target.value || null },
          })}>
            <option value="">System default</option>
            {hasMissingDevice && route.device && <option value={route.device}>{route.device} (disconnected)</option>}
            {outputs.map(d => <option key={d.name} value={d.name}>{d.name}{d.is_default ? ' (default)' : ''} ({d.channels} ch)</option>)}
          </select>
        </label>
        <label>
          Channels
          <select value={currentKey} disabled={loading} onChange={e => {
            const picked = options.find(o => o.key === e.target.value);
            if (picked) void apply({ ...routing, [bus]: { ...route, channels: picked.value } });
          }}>
            {!options.some(o => o.key === currentKey) && <option value={currentKey}>Saved channel route</option>}
            {options.map(o => <option key={o.key} value={o.key}>{o.label}</option>)}
          </select>
        </label>
      </div>
      <small className={info.problem ? 'audio-bus-status is-problem' : 'audio-bus-status'}>{info.text}</small>
      <small>{help}</small>
    </div>;
  };

  return <div className="settings-fields audio-settings">
    <fieldset>
      <legend>Audio devices and channels</legend>
      <div className="audio-settings-bar">
        <small>Route video sound and walk-in music to separate audio interfaces or separate stereo pairs on a multi-channel mixer. When both use the same device, PALTO mixes them on one stream.</small>
        <button type="button" disabled={loading} onClick={() => void refresh()}>Refresh devices</button>
      </div>
      {renderBus('video', 'Video and program audio', 'Carries sound from cued video items.')}
      {renderBus('music', 'Music and walk-in playlists', 'Carries audio items and walk-in playlists.')}
    </fieldset>
    <fieldset>
      <legend>Walk-in playlists</legend>
      <div className="audio-settings-bar">
        <small>Build reusable playlists with crossfade, shuffle and loop. Start any playlist from the Audio panel in the right column.</small>
        <button type="button" onClick={() => setEditing({ playlist: null })}>New playlist</button>
      </div>
      {playlists.length > 0 ? <ul className="audio-playlist-list">
        {playlists.map(pl => <li key={pl.id}>
          <div>
            <strong>{pl.name}</strong>
            <small>{pl.tracks.length} {pl.tracks.length === 1 ? 'track' : 'tracks'}, {pl.crossfade_ms ? `${pl.crossfade_ms / 1000}s crossfade` : 'no crossfade'}{pl.shuffle ? ', shuffle' : ''}{pl.looping ? ', loop' : ''}</small>
          </div>
          <div className="audio-playlist-actions">
            <button type="button" disabled={!pl.tracks.length} onClick={() => void playMusicPlaylist(pl).catch(e => onError(String(e)))}>Play</button>
            <button type="button" onClick={() => setEditing({ playlist: pl })}>Edit</button>
          </div>
        </li>)}
      </ul> : <small>No walk-in playlists yet.</small>}
    </fieldset>
    <RecordingSettings inputs={inputs} onError={onError}/>
    {editing && <PlaylistEditorModal initial={editing.playlist} media={media} onClose={() => setEditing(null)} onError={onError}/>}
  </div>;
}
