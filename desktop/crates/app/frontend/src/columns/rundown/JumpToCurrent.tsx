import type { RefObject } from 'react';
import type { LiveService, SessionItem } from '../../api/models';
import { useCurrentVisible } from './useCurrentVisible';
import { Icon } from '../../ui/Icons';
import type { cueStatus } from './rundown';

type Props = { list: RefObject<HTMLDivElement | null>; item: SessionItem; live: LiveService | null; collapsed: Set<string>; status: ReturnType<typeof cueStatus>; onJump: () => void };

export default function JumpToCurrent({ list, item, live, collapsed, status, onJump }: Props) {
  const visible = useCurrentVisible(list, item.id, live, collapsed);
  if (visible) return null;
  return <button className="rundown-jump" aria-label="Jump to current" title="Jump to current" onClick={onJump}>
    <Icon name="right"/><strong>{item.title?.replaceAll(' · ', ' / ') || 'Current item'}</strong>{status.tone !== 'cued' && <span className={`run-state is-${status.tone}`}>{status.label}</span>}
  </button>;
}
