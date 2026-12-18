import { useContext, useState } from 'react';
import type { AudioPlaylist } from '../../../api/audio';
import type { MediaFile, SessionItem } from '../../../api/models';
import { MusicContext, MusicPlaylistContext } from '../../../api/musicContext';
import {
  closeMusic,
  jumpMusicTrack,
  nextMusicTrack,
  playMusic,
  playMusicPlaylist,
  prevMusicTrack,
  sendMedia,
  updateMusicPlaylist,
  usePlayback,
  type MediaAction,
} from '../../../api/playback';
import type { Cleared, LayerCommand } from '../../../api/useEngine';
import { formatRecordingClock } from '../../../api/recording';
import PlaylistEditorModal from '../../../modals/playlist/PlaylistEditorModal';
import { Icon } from '../../../ui/Icons';
import FadeOptions from './FadeOptions';
import Fader from './Fader';
import MusicPicker from './MusicPicker';
import MusicStatus from './MusicStatus';
import { musicChoices, musicKey } from './musicSources';
import PlaylistQueue from './PlaylistQueue';
import RecordSheet from './RecordSheet';
import { useAudioLevels } from './useAudioLevels';
import { useFadeOut } from './useFadeOut';
import { useFadeSettings } from './useFadeSettings';
import { useMasterVolume } from './useMasterVolume';
import { usePlaylists } from './usePlaylists';
import { useRecording } from './useRecording';

type Props = { items?: SessionItem[]; media: MediaFile[]; cleared?: Cleared; onLayer: (command: LayerCommand) => void; onOpenSettings?: () => void; onError: (message: string) => void };
type View = 'mixer' | 'pick' | 'fade' | 'queue' | 'record';

export default function AudioPanel({ items, media, cleared, onLayer, onOpenSettings, onError }: Props) {
  const music = useContext(MusicContext);
  const playlist = useContext(MusicPlaylistContext);
  const playback = usePlayback();
  const video = playback?.kind === 'video' ? playback : null;
  const active = Boolean((video && !video.paused && !video.suspended) || (music && !music.paused && !music.suspended));
  const levels = useAudioLevels(active);
  const [master, setMaster] = useMasterVolume(onError);
  const [fade, setFade] = useFadeSettings();
  const { fading, fadeOut } = useFadeOut(onError);
  const { playlists } = usePlaylists(onError);
  const [view, setView] = useState<View>('mixer');
  const recording = useRecording(view === 'record', onError);
  const [choice, setChoice] = useState('');
  const [editing, setEditing] = useState<{ playlist: AudioPlaylist | null } | null>(null);
  const choices = musicChoices(items, media, music);
  const current = music ? musicKey(music) : '';
  const selected = choices.some(c => c.key === choice) ? choice : current || choices[0]?.key || '';
  const activeTrack = playlist ? playlist.tracks[playlist.order[playlist.current_index]] : null;
  const label = playlist
    ? (activeTrack ? `${playlist.name}: ${activeTrack.title}` : playlist.name)
    : choices.find(c => c.key === selected)?.label ?? (playlists[0]?.name || 'No audio files');
  const loaded = !!music && (Boolean(playlist) || selected === current);
  const playing = loaded && !music.paused;
  const report = (e: unknown) => onError(String(e));
  const send = (session: number, action: MediaAction) => void sendMedia(session, action).catch(report);
  const play = () => {
    if (loaded) { send(music.session_id, { type: playing ? 'pause' : 'play' }); return; }
    const pick = choices.find(c => c.key === selected);
    if (pick) { void playMusic(pick.source).then(() => setChoice('')).catch(report); return; }
    if (playlists[0]?.tracks.length) void playMusicPlaylist(playlists[0]).catch(report);
  };
  const audioOn = !cleared?.audio;
  const toggle = (next: View) => setView(view === next ? 'mixer' : next);
  const editingActive = playlist ? playlists.find(p => p.id === playlist.playlist_id) ?? null : null;
  return <section className="output-panel audio-panel" aria-label="Audio">
    <header className="output-bar">
      <h2>Audio</h2>
      <span className="output-bar-fill"/>
      <button
        className={`audio-bar-btn${recording.status.active ? ' is-recording' : ''}`}
        aria-pressed={view === 'record'}
        aria-label={recording.status.active ? 'Recording active' : 'Record audio'}
        title={recording.status.active ? `Recording (${formatRecordingClock(recording.status.elapsed_ms)})` : 'Record sermon or service audio'}
        onClick={() => toggle('record')}
      >
        <Icon name="record"/>
        <span className="tabular">{recording.status.active ? formatRecordingClock(recording.status.elapsed_ms) : 'Rec'}</span>
      </button>
      {onOpenSettings && <button className="audio-bar-btn" aria-label="Audio settings" title="Audio devices, channels and recording" onClick={onOpenSettings}><Icon name="settings"/></button>}
    </header>
    <div className="audio-console">
      <button className="audio-source" aria-expanded={view === 'pick'} title={label} onClick={() => toggle('pick')}>
        <span>{label}</span><Icon name="chevron"/>
      </button>
      <MusicStatus music={music} playlist={playlist}/>
    </div>
    {view === 'pick' && <MusicPicker
      choices={choices}
      playlists={playlists}
      selected={selected}
      playing={current}
      activePlaylistId={playlist?.playlist_id}
      onPick={key => { setChoice(key); setView('mixer'); }}
      onPickPlaylist={pl => { void playMusicPlaylist(pl).catch(report); setView('mixer'); }}
      onEditPlaylist={pl => { setEditing({ playlist: pl }); setView('mixer'); }}
      onDone={() => setView('mixer')}
    />}
    {view === 'fade' && <FadeOptions settings={fade} onChange={setFade} onDone={() => setView('mixer')}/>}
    {view === 'queue' && playlist && <PlaylistQueue
      playlist={playlist}
      onJump={orderIndex => void jumpMusicTrack(orderIndex).catch(report)}
      onCrossfade={ms => void updateMusicPlaylist({ crossfade_ms: ms }).catch(report)}
      onEdit={editingActive ? () => { setEditing({ playlist: editingActive }); setView('mixer'); } : undefined}
      onDone={() => setView('mixer')}
    />}
    {view === 'record' && <RecordSheet
      status={recording.status}
      busy={recording.busy}
      onStart={recording.start}
      onTogglePause={recording.togglePause}
      onStop={recording.stop}
      onMark={recording.mark}
      onSettings={onOpenSettings}
      onDone={() => setView('mixer')}
    />}
    {(view === 'mixer' || (view === 'queue' && !playlist)) && <>
      <div className="audio-console">
        <div className="audio-transport">
          <button aria-label={playing ? 'Pause music' : 'Play music'} aria-pressed={playing} disabled={(!selected && !playlists.length) || fading} title={loaded ? (playing ? 'Pause' : 'Play') : 'Play the chosen music'} onClick={play}><Icon name={playing ? 'pause' : 'play'}/></button>
          <button aria-label="Stop music" disabled={!music || fading} title="Stop and take the music off" onClick={() => void closeMusic().catch(report)}><Icon name="stop"/></button>
          <button className="audio-fade" disabled={!music || !playing || fading} title={`Lower the music over ${fade.ms / 1000}s, then ${fade.then}`} onClick={() => music && fadeOut(music, fade)}>{fading ? 'Fading…' : 'Fade'}</button>
          <button className="audio-fade-more" aria-label="Fade options" title="Fade options" onClick={() => toggle('fade')}><Icon name="chevron"/></button>
        </div>
        {playlist && <div className="playlist-strip" role="group" aria-label="Playlist controls">
          <button aria-label="Previous track" title="Previous track" disabled={fading} onClick={() => void prevMusicTrack().catch(report)}><Icon name="prev-track"/></button>
          <button aria-label="Next track" title="Next track (crossfade)" disabled={fading} onClick={() => void nextMusicTrack().catch(report)}><Icon name="next-track"/></button>
          <button aria-label="Shuffle playlist" aria-pressed={playlist.shuffle} title={playlist.shuffle ? 'Shuffle is on' : 'Shuffle is off'} onClick={() => void updateMusicPlaylist({ shuffle: !playlist.shuffle }).catch(report)}><Icon name="shuffle"/></button>
          <button aria-label="Loop playlist" aria-pressed={playlist.looping} title={playlist.looping ? 'Loop is on' : 'Loop is off'} onClick={() => void updateMusicPlaylist({ looping: !playlist.looping }).catch(report)}><Icon name="repeat"/></button>
          <button aria-label="Playlist queue and crossfade" aria-expanded={view === 'queue'} title={`Queue (${playlist.crossfade_ms / 1000}s crossfade)`} onClick={() => toggle('queue')}><Icon name="playlist"/></button>
        </div>}
        <button className="layer-key audio-layer" aria-pressed={audioOn} title={audioOn ? 'Audio is on. Click to silence all audio (F4).' : 'Audio is off. Click to bring it back (F4).'}
          onClick={() => onLayer({ type: 'clear_layer', payload: { layer: 'audio' } })}>{audioOn ? 'Audio on' : 'Audio off'}</button>
      </div>
      <div className="audio-faders">
        <Fader label="Video" value={video?.volume ?? 0} meter={levels.video} muted={video?.muted} disabled={!video}
          onChange={volume => video && send(video.session_id, { type: 'set_volume', payload: { volume } })}
          onMute={() => video && send(video.session_id, { type: 'set_muted', payload: { muted: !video.muted } })}/>
        <Fader label="Music" value={music?.volume ?? 0} meter={levels.music} muted={music?.muted} disabled={!music || fading}
          onChange={volume => music && send(music.session_id, { type: 'set_volume', payload: { volume } })}
          onMute={() => music && send(music.session_id, { type: 'set_muted', payload: { muted: !music.muted } })}/>
        <Fader label="Master" value={master} meter={levels.master} onChange={setMaster}/>
      </div>
    </>}
    {editing && <PlaylistEditorModal initial={editing.playlist} media={media} onClose={() => setEditing(null)} onError={onError}/>}
  </section>;
}
