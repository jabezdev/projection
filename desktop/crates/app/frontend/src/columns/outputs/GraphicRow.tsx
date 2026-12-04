import type { MotionState } from '../../api/motion';
import type { SessionItem } from '../../api/models';
import { hideEmphasis } from '../../api/motionControl';
import { cueLabel } from '../../song/cues';
import { useLiveTheme } from './useLiveTheme';
import { useMotionKeys } from './useMotionKeys';
import { useMotionPhase } from './useMotionPhase';

const PHASES = [['in', 'In'], ['hold', 'On'], ['out', 'Out']] as const;

type Props = { motion?: MotionState; items?: SessionItem[]; cleared?: boolean; onError: (message: string) => void };

export default function GraphicRow({ motion, items, cleared, onError }: Props) {
  const theme = useLiveTheme(motion?.theme_id ?? null);
  const phase = useMotionPhase(motion, theme?.motion);
  useMotionKeys(onError);
  const cue = items?.find(i => i.id === motion?.item_id)?.song?.cues?.find(c => c.cue.id === motion?.cue_id)?.cue;
  const up = !cleared && (phase === 'in' || phase === 'hold');
  const label = cue ? cueLabel(cue) : motion?.fields ? Object.values(motion.fields)[0] : undefined;
  return <section className="graphic-row" aria-label="Emphasis graphic">
    <span className="motion-label">Graphic</span>
    <span className={`graphic-name ${up ? 'is-up' : ''}`}>
      <span>{up ? label ?? 'Graphic' : cleared && phase && phase !== 'done' ? 'Graphics layer is off' : 'None on screen'}</span>
      {up && theme && <small>{theme.name}{cue?.autoOutMs !== undefined ? ` · out after ${cue.autoOutMs / 1000}s` : ''}</small>}
    </span>
    {up && <span className="motion-progress" role="status" aria-label={`Graphic is ${phase}`}>
      {PHASES.map(([id, text]) => <span key={id} className="motion-segment" aria-current={phase === id}>{text}</span>)}
    </span>}
    <button className="graphic-out" disabled={!up} title="Take the graphic out (Alt+O)" onClick={() => void hideEmphasis().catch(e => onError(String(e)))}>Take out</button>
  </section>;
}
