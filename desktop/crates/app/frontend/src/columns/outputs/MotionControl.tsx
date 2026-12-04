import { motionNext, motionOut, motionPlay, useMotionState } from '../../api/motionControl';
import { Icon } from '../../ui/Icons';
import { useMotionKeys } from './useMotionKeys';
import { useLiveTheme } from './useLiveTheme';
import { useMotionPhase } from './useMotionPhase';

const REGIONS = [['in', 'In'], ['hold', 'Hold'], ['out', 'Out']] as const;

type Props = { itemId?: string | null; itemThemeId?: string | null; onPickTheme?: (itemId: string) => void; onError: (message: string) => void };

export default function MotionControl({ itemId, itemThemeId, onPickTheme, onError }: Props) {
  const motion = useMotionState();
  const themeId = motion?.theme_id ?? itemThemeId ?? null;
  const theme = useLiveTheme(themeId);
  const name = themeId ? theme?.name ?? 'Theme' : null;
  const region = useMotionPhase(motion, theme?.motion);
  useMotionKeys(onError);
  const run = (work: () => Promise<unknown>) => void work().catch(e => onError(String(e)));
  return <section className="motion-row" aria-label="Theme">
    <span className="motion-label">Theme</span>
    <button className={`motion-theme ${name ? '' : 'is-empty'}`} disabled={!itemId || !onPickTheme}
      title={itemId ? 'Choose the theme for the live item' : 'Cue an item first'} onClick={() => itemId && onPickTheme?.(itemId)}>
      <Icon name="theme"/><span>{name ?? 'No theme'}</span>{!name && <em>Set theme…</em>}
    </button>
    {name && <>
      <span className="motion-progress" role="status" aria-label={`Theme is at ${region ?? 'rest'}`}>
        {REGIONS.map(([id, label]) => <span key={id} className="motion-segment" aria-current={region === id}>{label}</span>)}
      </span>
      <span className="motion-buttons">
        <button title="Play the theme in (Alt+P)" onClick={() => run(motionPlay)}>Play</button>
        <button title="Next step (Alt+N)" onClick={() => run(motionNext)}>Next</button>
        <button title="Play the theme out (Alt+O)" onClick={() => run(motionOut)}>Out</button>
      </span>
    </>}
  </section>;
}
