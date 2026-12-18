import { CROSSFADE_LENGTHS, type PlaylistPlaybackState } from '../../../api/audio';
import { Icon } from '../../../ui/Icons';

type Props = {
  playlist: PlaylistPlaybackState;
  onJump: (orderIndex: number) => void;
  onCrossfade: (ms: number) => void;
  onEdit?: () => void;
  onDone: () => void;
};

export default function PlaylistQueue({ playlist, onJump, onCrossfade, onEdit, onDone }: Props) {
  return <div className="audio-sheet" role="group" aria-label="Playlist queue">
    <h3>Crossfade</h3>
    <div className="audio-choices is-three">
      {CROSSFADE_LENGTHS.map(ms => <button key={ms} aria-pressed={playlist.crossfade_ms === ms} onClick={() => onCrossfade(ms)}>{ms === 0 ? 'Off' : `${ms / 1000}s`}</button>)}
    </div>
    <div className="playlist-queue-head">
      <h3>Up next</h3>
      {onEdit && <button type="button" onClick={onEdit}>Edit</button>}
    </div>
    <div className="music-list">
      {playlist.order.map((trackIndex, orderIndex) => {
        const track = playlist.tracks[trackIndex];
        if (!track) return null;
        const current = orderIndex === playlist.current_index;
        return <button key={`${orderIndex}-${track.id}`} className="music-row" aria-pressed={current} onClick={() => onJump(orderIndex)}>
          <span>{orderIndex + 1}. {track.title}</span>
          {current && <Icon name="volume"/>}
        </button>;
      })}
    </div>
    <button className="audio-sheet-done" onClick={onDone}>Done</button>
  </div>;
}
