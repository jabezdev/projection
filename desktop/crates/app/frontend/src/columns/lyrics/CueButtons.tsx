import { memo } from 'react';
import type { LiveCue } from '../../api/models';
import { showEmphasis } from '../../api/motionControl';
import { Icon } from '../../ui/Icons';
import { cueLabel } from '../../song/cues';
import type { OnAir } from './useGraphicOnAir';

type Props = { itemId: string; cues: LiveCue[]; onAir: OnAir; loose?: boolean; onError: (message: string) => void };

export default memo(function CueButtons({ itemId, cues, onAir, loose = false, onError }: Props) {
  if (!cues.length) return null;
  return <div className={`cue-strip ${loose ? 'is-loose' : ''}`} role="group" aria-label="Emphasis graphics">
    {cues.map(({ cue }) => {
      const up = onAir?.itemId === itemId && onAir.cueId === cue.id;
      const label = cueLabel(cue);
      return <button key={cue.id} className={`cue-button ${up ? 'is-on-air' : ''}`} aria-pressed={up}
        title={up ? `“${label}” is on screen. Click to take it out.` : `${cue.auto ? 'Fires by itself on this slide. ' : ''}Show “${label}” in the middle of the screen${cue.autoOutMs !== undefined ? ` for ${cue.autoOutMs / 1000}s` : ''}`}
        onClick={e => { e.stopPropagation(); void showEmphasis(itemId, cue.id).catch(err => onError(String(err))); }}>
        <Icon name="sparkle"/><span>{cue.auto ? '▼ ' : ''}{label}</span>{up && <em>On air</em>}
      </button>;
    })}
  </div>;
});
