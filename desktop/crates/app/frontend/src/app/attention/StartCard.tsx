import { useEffect, useState } from 'react';
import type { LiveService } from '../../api/models';
import type { ScheduledStart } from '../../api/running';
import type { ProgramState } from '../../api/useEngine';
import { invoke } from '../../api/tauri';
import { clock } from '../../columns/lyrics/stream/durations';
import { clockText } from '../../service/timing';

const WARNING_MS = 60_000;

type Props = { live: LiveService | null; program: ProgramState | null; onDismiss: (start: ScheduledStart) => void; onError: (message: string) => void };

export default function StartCard({ live, program, onDismiss, onError }: Props) {
  const next = program?.starts?.[0];
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!next) return;
    const timer = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(timer);
  }, [next]);
  if (!next || next.at_ms - now > WARNING_MS || next.at_ms < now - 2_000 || program?.timers_held) return null;
  const item = live?.items.find(entry => entry.id === next.item_id);
  const title = item?.title || 'The next item';
  return <div className="toasts is-start"><div className="toast" data-tone="notice" role="status">
    <div className="toast-text"><strong>{title} starts at {clockText(next.at_ms)}, in {clock(next.at_ms - now)}</strong>
      <p>It goes on air by itself at that time. Start it now, or cancel so it stays where it is.</p></div>
    <button className="toast-action" onClick={() => { onDismiss(next); void invoke('go_to_item', { itemId: next.item_id }).catch(e => onError(String(e))); }}>Start now</button>
    <button className="toast-action" onClick={() => onDismiss(next)}>Cancel</button>
  </div></div>;
}
