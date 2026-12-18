import type { Health } from './gearTypes';

export default function StatusLine({ health, detail }: { health: Health | undefined; detail?: string | null }) {
  if (!health || health.state === 'off') return <small className="gear-status">Not saved yet. Choose Apply to connect.</small>;
  return <small className={`gear-status is-${health.state}`} role="status">{health.message}{detail ? ` ${detail}` : ''}</small>;
}
