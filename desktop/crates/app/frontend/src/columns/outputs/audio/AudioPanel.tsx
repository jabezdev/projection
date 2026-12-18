import { useContext, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import type { MediaFile, SessionItem } from '../../../api/models';
import type { Cleared, LayerCommand } from '../../../api/useEngine';
import { MusicContext } from '../../../api/musicContext';
import { closeMusic, playMusic, sendMedia, usePlayback, type MediaAction } from '../../../api/playback';
import FadeOptions from './FadeOptions';
import Fader from './Fader';
import MusicPicker from './MusicPicker';
import MusicStatus from './MusicStatus';
import { musicChoices, musicKey } from './musicSources';
import { useFadeOut } from './useFadeOut';
import { useFadeSettings } from './useFadeSettings';
import { useMasterVolume } from './useMasterVolume';
import { t } from '../../../i18n';

type Props = { items?: SessionItem[]; media: MediaFile[]; cleared?: Cleared; onLayer: (command: LayerCommand) => void; onError: (message: string) => void };
type View = 'mixer' | 'pick' | 'fade';

export default function AudioPanel({ items, media, cleared, onLayer, onError }: Props) {
  const music = useContext(MusicContext);
  const playback = usePlayback();
  const video = playback?.kind === 'video' ? playback : null;
  const [master, setMaster] = useMasterVolume(onError);
  const [fade, setFade] = useFadeSettings();
  const { fading, fadeOut } = useFadeOut(onError);
  const [view, setView] = useState<View>('mixer');
  const [choice, setChoice] = useState('');
  const choices = musicChoices(items, media, music);
  const current = music ? musicKey(music) : '';
  const selected = choices.some(c => c.key === choice) ? choice : current || choices[0]?.key || '';
  const label = choices.find(c => c.key === selected)?.label ?? t("No audio files");
  const loaded = !!music && selected === current;
  const playing = loaded && !music.paused;
  const report = (e: unknown) => onError(String(e));
  const send = (session: number, action: MediaAction) => void sendMedia(session, action).catch(report);
  const play = () => {
    if (loaded) { send(music.session_id, { type: playing ? 'pause' : 'play' }); return; }
    const pick = choices.find(c => c.key === selected);
    if (pick) void playMusic(pick.source).then(() => setChoice('')).catch(report);
  };
  const audioOn = !cleared?.audio;
  const toggle = (next: View) => setView(view === next ? 'mixer' : next);
  return <section className="output-panel audio-panel" aria-label={t("Audio")}>
    <header className="output-bar"><h2>{t("Audio")}</h2><span className="output-bar-fill"/></header>
    <div className="audio-console">
      <button className="audio-source" aria-expanded={view === 'pick'} title={t("Choose the music to play")} onClick={() => toggle('pick')}>
        <span>{label}</span><Icon name="chevron"/>
      </button>
      <MusicStatus music={music}/>
    </div>
    {view === 'pick' && <MusicPicker choices={choices} selected={selected} playing={current} onPick={key => { setChoice(key); setView('mixer'); }} onDone={() => setView('mixer')}/>}
    {view === 'fade' && <FadeOptions settings={fade} onChange={setFade} onDone={() => setView('mixer')}/>}
    {view === 'mixer' && <>
      <div className="audio-console">
        <div className="audio-transport">
          <button aria-label={playing ? t("Pause music") : t("Play music")} aria-pressed={playing} disabled={!selected || fading} title={loaded ? (playing ? t("Pause") : t("Play")) : t("Play the chosen music")} onClick={play}><Icon name={playing ? 'pause' : 'play'}/></button>
          <button aria-label={t("Stop music")} disabled={!music || fading} title={t("Stop and take the music off")} onClick={() => void closeMusic().catch(report)}><Icon name="stop"/></button>
          <button className="audio-fade" disabled={!music || !playing || fading} title={t("Lower the music over {v}s, then {then}", { v: fade.ms / 1000, then: fade.then })} onClick={() => music && fadeOut(music, fade)}>{fading ? t("Fading…") : t("Fade")}</button>
          <button className="audio-fade-more" aria-label={t("Fade options")} title={t("Fade options")} onClick={() => toggle('fade')}><Icon name="chevron"/></button>
        </div>
        <button className="layer-key audio-layer" aria-pressed={audioOn} title={audioOn ? t("Audio is on. Click to silence all audio (F4).") : t("Audio is off. Click to bring it back (F4).")}
          onClick={() => onLayer({ type: 'clear_layer', payload: { layer: 'audio' } })}>{audioOn ? t("Audio on") : t("Audio off")}</button>
      </div>
      <div className="audio-faders">
        <Fader label={t("Video")} value={video?.volume ?? 0} muted={video?.muted} disabled={!video}
          onChange={volume => video && send(video.session_id, { type: 'set_volume', payload: { volume } })}
          onMute={() => video && send(video.session_id, { type: 'set_muted', payload: { muted: !video.muted } })}/>
        <Fader label={t("Music")} value={music?.volume ?? 0} muted={music?.muted} disabled={!music || fading}
          onChange={volume => music && send(music.session_id, { type: 'set_volume', payload: { volume } })}
          onMute={() => music && send(music.session_id, { type: 'set_muted', payload: { muted: !music.muted } })}/>
        <Fader label={t("Master")} value={master} onChange={setMaster}/>
      </div>
    </>}
  </section>;
}
