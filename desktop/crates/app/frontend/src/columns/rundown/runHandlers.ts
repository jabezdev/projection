import type { DragEvent } from 'react';
import type { SessionItem } from '../../api/models';

export type RunHandlers = {
  cue: (item: SessionItem, index?: number) => void;
  edit: (id: string) => void;
  select: (itemId: string, index: number) => void;
  setBackground: (itemId: string, background: string | undefined) => void;
  insertAfter: (id: string) => void;
  moveBy: (id: string, direction: -1 | 1) => void;
  duplicate: (id: string) => void;
  remove: (id: string) => void;
  dragStart: (id: string, event: DragEvent) => void;
  dragEnd: () => void;
  dragOver: (id: string, event: DragEvent<HTMLElement>) => void;
  drop: (id: string, event: DragEvent<HTMLElement>) => void;
};

export function dragPropsFor(id: string, busy: boolean, handlers: RunHandlers) {
  return {
    draggable: !busy,
    onDragStart: (event: DragEvent) => handlers.dragStart(id, event),
    onDragEnd: handlers.dragEnd,
    onDragOver: (event: DragEvent<HTMLElement>) => handlers.dragOver(id, event),
    onDrop: (event: DragEvent<HTMLElement>) => handlers.drop(id, event),
  };
}
