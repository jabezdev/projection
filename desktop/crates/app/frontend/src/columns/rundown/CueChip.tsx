import { Icon } from '../../ui/Icons';

export default function CueChip({ count, onOpen }: { count: number; onOpen: () => void }) {
  const label = `${count} graphic${count === 1 ? '' : 's'}`;
  return <button className="run-theme-chip" title={`${label}. Click to edit them for this service`} aria-label={`${label}, edit`} onClick={onOpen}><Icon name="sparkle"/><span>{count}</span></button>;
}
