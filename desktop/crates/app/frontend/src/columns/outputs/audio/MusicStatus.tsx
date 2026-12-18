import { useEffect, useState } from 'react';
import type { PlaylistPlaybackState } from '../../../api/audio';
import { running, type PlaybackState } from '../../../api/playback';

const clock = (ms: number) => { const s = Math.max(0, Math.floor(ms / 1000)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };

export default function MusicStatus({ music, playlist }: { music: PlaybackState | null; playlist?: PlaylistPlaybackState | null }) {
  const [now, setNow] = useState(() => Date.now());
  const playing = !!music && running(music) && music.phase === 'playing';
  useEffect(() => {
    if (!playing) return;
    const timer = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(timer);
  }, [playing]);
  if (!music) return <p className="audio-status">No music playing</p>;
  if (music.error) return <p className="audio-status is-problem" title={music.error}>{music.error}</p>;
  const position = playing ? music.position_ms + Math.max(0, now - music.position_at_ms) * music.rate_percent / 100 : music.position_ms;
  const end = music.end_ms ?? music.duration_ms;
  const state = music.phase === 'preparing' ? 'Loading…' : playing ? null : 'Paused';
  const trackTag = playlist ? `${playlist.current_index + 1}/${playlist.order.length}` : null;
  return <p className="audio-status tabular">
    <span>{state ?? clock(position - music.start_ms)}{end ? ` / ${clock(end - music.start_ms)}` : ''}</span>
    {trackTag ? <span className="audio-status-tag" title={playlist?.crossfade_ms ? `${playlist.crossfade_ms / 1000}s crossfade` : undefined}>{trackTag}</span>
      : music.looping && <span className="audio-status-tag">Loops</span>}
  </p>;
}
