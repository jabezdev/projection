import type { LiveService } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import { onAirMessage } from './onAirMessage';

export default function OnAirAnnouncer({ live, program }: { live: LiveService | null; program: ProgramState | null }) {
  return <div className="sr-only" role="status" aria-live="polite" aria-atomic="true">{onAirMessage(live?.items, program)}</div>;
}
