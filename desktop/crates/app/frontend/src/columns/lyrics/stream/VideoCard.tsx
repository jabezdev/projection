import { useEffect, useState, type CSSProperties } from 'react';
import { defaultVideoOptions } from '../../../api/models';
import { running, usePlayback } from '../../../api/playback';
import { MediaThumb } from '../../../library/Thumbs';
import { clock, durationOf, rememberDuration } from './durations';
import { itemTone, type CardProps } from './types';
import { t } from '../../../i18n';

function usePosition(playing: boolean, base: number, at: number, rate: number) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!playing) return;
    const timer = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, [playing]);
  return playing ? base + Math.max(0, now - at) * rate / 100 : base;
}

export default function VideoCard({ item, marks, onCue }: CardProps) {
  const playback = usePlayback();
  const kind = item.kind.kind === 'video' ? item.kind : null;
  const mine = !!kind && playback?.item_id === item.id && playback.path === kind.data.path ? playback : null;
  const playing = !!mine && running(mine) && mine.phase === 'playing';
  const position = usePosition(playing, mine?.position_ms ?? 0, mine?.position_at_ms ?? 0, mine?.rate_percent ?? 100);
  if (!kind) return null;
  if (mine) rememberDuration(kind.data.path, mine.duration_ms);
  const options = { ...defaultVideoOptions, ...kind.data.options };
  const duration = durationOf(kind.data.path);
  const end = options.end_ms ?? duration;
  const notes = [
    options.start_ms > 0 && t("From {time}", { time: clock(options.start_ms) }),
    options.end_ms !== null && t("To {time}", { time: clock(options.end_ms) }),
    options.looping && t("Loops"),
    options.confidence && t("On confidence"),
    options.rate_percent !== 100 && t("{rate}× speed", { rate: options.rate_percent / 100 }),
    options.volume !== 100 && t("Volume {volume}%", { volume: options.volume }),
  ].filter(Boolean) as string[];
  const pct = (ms: number) => duration ? `${Math.min(100, (ms / duration) * 100)}%` : '0%';
  const trim = { '--in': pct(options.start_ms), '--out': end && duration ? `${100 - Math.min(100, (end / duration) * 100)}%` : '0%', '--head': pct(position) } as CSSProperties;
  return <button className="media-row" data-item-tone={itemTone(marks)} data-step-index={0} aria-label={t("Put {title} on air", { title: item.title || t("video") })} onClick={() => onCue()}>
    <MediaThumb kind="video" path={kind.data.path} small/>
    <span className="media-row-body">
      <span className="media-row-head">
        <b>{item.title || t("Video")}</b>
        <span className="media-row-time">{mine && end ? `${clock(position - options.start_ms)} / −${clock(end - position)}` : end ? clock(end - options.start_ms) : ''}</span>
      </span>
      {duration && <span className={`trim-bar ${mine ? 'has-head' : ''}`} style={trim}/>}
      {notes.length > 0 && <span className="note-chips">{notes.map(n => <span key={n}>{n}</span>)}</span>}
    </span>
  </button>;
}
