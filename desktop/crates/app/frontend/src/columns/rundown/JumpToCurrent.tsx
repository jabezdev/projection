import { Icon } from '../../ui/Icons';
import type { cueStatus } from './rundown';

type Props = { title?: string | null; status: ReturnType<typeof cueStatus>; onJump: () => void };

export default function JumpToCurrent({ title, status, onJump }: Props) {
  return <button className="rundown-jump" aria-label="Jump to current" title="Jump to current" onClick={onJump}>
    <Icon name="right"/><strong>{title?.replaceAll(' · ', ' / ') || 'Current item'}</strong><span className={`run-state is-${status.tone}`}>{status.label}</span>
  </button>;
}
