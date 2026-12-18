import type { ServiceItem, SessionItem, VerseStep } from '../../../api/models';
import type { OnAir } from '../useGraphicOnAir';

export type Marks = { live: number | null; ready: number | null; next: number | null; cleared: boolean };
export type Edit = (change: (source: ServiceItem) => ServiceItem) => void;
export type CardProps = {
  item: SessionItem;
  marks: Marks;
  grid: boolean;
  columns: number;
  advanceAt?: number;
  onCue: (index?: number) => void;
  onAir: OnAir;
  onError: (message: string) => void;
  onEdit: Edit;
  onStepBible?: (action: VerseStep) => void;
};

export function stepClass(marks: Marks, step: number) {
  if (marks.live === step) return marks.cleared ? 'is-live is-cleared' : 'is-live';
  if (marks.ready === step) return 'is-ready';
  if (marks.next === step) return 'is-next';
  return '';
}

export const itemTone = (marks: Marks) => marks.live !== null ? 'live' : marks.ready !== null ? 'ready' : marks.next !== null ? 'next' : undefined;
