import { useState, type DragEvent } from 'react';
import type { RundownGroup } from './rundown';
import type { sectionsOf } from '../../service/templates';

type Section = ReturnType<typeof sectionsOf>[number];

export type Drop = { id: string; before: boolean };

export function useRundownDrag(groups: RundownGroup[], sections: Section[]) {
  const [dragged, setDragged] = useState<string | null>(null);
  const [drop, setDrop] = useState<Drop | null>(null);
  const draggedSection = sections.find(section => section.header.id === dragged);

  function destination(id: string, event: DragEvent<HTMLElement>): Drop | null {
    if (!dragged) return null;
    if (draggedSection) {
      const group = groups.find(group => group.section?.id === id || group.items.some(item => item.id === id));
      if (!group?.section || group.section.id === dragged) return null;
      const box = event.currentTarget.closest('.run-group')!.getBoundingClientRect();
      return { id: group.section.id, before: event.clientY < box.top + box.height / 2 };
    }
    if (dragged === id) return null;
    const box = event.currentTarget.getBoundingClientRect();
    return { id, before: event.clientY < box.top + box.height / 2 };
  }
  const finish = () => { setDragged(null); setDrop(null); };
  const dropAt = (next: Drop | null) => setDrop(old => old?.id === next?.id && old?.before === next?.before ? old : next);
  const dropClass = (id: string) => !draggedSection && drop?.id === id ? (drop.before ? ' drop-above' : ' drop-below') : '';
  const sectionDropClass = (id?: string) => draggedSection && drop?.id === id ? (drop?.before ? ' is-drop-before' : ' is-drop-after') : '';
  return { dragged, setDragged, drop, setDrop, draggedSection, destination, finish, dropAt, dropClass, sectionDropClass };
}
