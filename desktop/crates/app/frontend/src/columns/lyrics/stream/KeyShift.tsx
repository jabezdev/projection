import type { SessionItem } from '../../../api/models';
import { stepKey, withKey } from '../../../song/keyStep';
import type { Edit } from './types';

export default function KeyShift({ item, onEdit }: { item: SessionItem; onEdit: Edit }) {
  const song = item.song;
  if (!song?.key || !song.sections.some(s => s.chords?.length)) return null;
  const shift = (semitones: number) => {
    const next = stepKey(song.key, semitones);
    if (next) onEdit(source => withKey(source, next, song.source_key));
  };
  const changed = !!song.source_key && song.key !== song.source_key;
  return <span className="bar-key" role="group" aria-label="Key for this service">
    <button className="bar-button" title="Lower the key for this service" onClick={() => shift(-1)}>‹</button>
    <span className="bar-key-name" title={changed ? `Written in ${song.source_key}` : 'Key of the song'} aria-live="polite">{song.key}</span>
    <button className="bar-button" title="Raise the key for this service" onClick={() => shift(1)}>›</button>
  </span>;
}
