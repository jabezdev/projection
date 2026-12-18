import { useContext, useEffect, useState } from 'react';
import { defaultVideoOptions } from '../../../api/models';
import { MusicContext } from '../../../api/musicContext';
import { closeMusic, running, sendMedia } from '../../../api/playback';
import { Icon } from '../../../ui/Icons';
import { useFadeOut } from '../../outputs/audio/useFadeOut';
import { useFadeSettings } from '../../outputs/audio/useFadeSettings';
import { clock, durationOf, rememberDuration } from './durations';
import type { CardProps } from './types';
import { t } from '../../../i18n';

export default function AudioCard({ item, onCue, onError }: CardProps) {
  const music = useContext(MusicContext);
  const [fade] = useFadeSettings();
  const { fading, fadeOut } = useFadeOut(onError);
  const mine = music?.item_id === item.id ? music : null;
  const playing = !!mine && running(mine) && mine.phase === 'playing';
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!playing) return;
    const timer = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, [playing]);
  if (item.kind.kind !== 'audio') return null;
  const path = item.kind.data.path;
  if (mine) rememberDuration(path, mine.duration_ms);
  const options = { ...defaultVideoOptions, ...item.kind.data.options };
  const duration = durationOf(path);
  const position = mine ? mine.position_ms + (playing ? Math.max(0, now - mine.position_at_ms) * mine.rate_percent / 100 : 0) : 0;
  const report = (e: unknown) => onError(String(e));
  const toggle = () => mine ? void sendMedia(mine.session_id, { type: playing ? 'pause' : 'play' }).catch(report) : onCue();
  return <div className={`music-row ${mine ? 'is-loaded' : ''}`} data-step-index={0}>
    <Icon name="audio"/>
    <div className="music-body">
      <div className="music-head"><b>{item.title || t("Audio")}</b><span className="music-tag" title={t("Keeps playing under the slides until you stop, fade or clear it")}>{t("Music layer")}</span>{options.looping && <span className="music-tag">{t("Loops")}</span>}</div>
      <div className="music-progress">
        <span>{clock(position)}</span>
        <span className="music-track"><span style={{ width: duration ? `${Math.min(100, (position / duration) * 100)}%` : 0 }}/></span>
        <span>{duration ? clock(duration) : '–:––'}</span>
      </div>
    </div>
    <div className="music-keys seam-row">
      <button aria-label={playing ? t("Pause") : t("Play as music")} aria-pressed={playing} disabled={fading} onClick={toggle}><Icon name={playing ? 'pause' : 'play'}/></button>
      <button disabled={!playing || fading} onClick={() => mine && fadeOut(mine, fade)}>{fading ? t("Fading…") : t("Fade")}</button>
      <button aria-label={t("Stop")} disabled={!mine || fading} onClick={() => void closeMusic().catch(report)}><Icon name="stop"/></button>
    </div>
  </div>;
}
