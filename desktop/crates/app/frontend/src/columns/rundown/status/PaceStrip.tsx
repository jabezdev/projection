import { clockText, paceText, type Pace, type Slot } from '../../../service/timing';

export default function PaceStrip({ pace, slots }: { pace: Pace | 'waiting'; slots: Slot[] }) {
  if (pace === 'waiting') return <div className="run-pace is-waiting" role="status"><b>Starts {clockText(slots[0].startMs)}</b><span>Planned end {clockText(slots.at(-1)?.endMs ?? slots[0].startMs)}</span></div>;
  return <div className={`run-pace is-${pace.state}`} role="status" title="Compares when each item went live with the planned times">
    <b>{paceText(pace)}</b><span>{pace.state === 'on' ? `Ends ${clockText(pace.plannedEndMs)}` : `Ends about ${clockText(pace.projectedEndMs)}, planned ${clockText(pace.plannedEndMs)}`}</span>
  </div>;
}
