import { useState } from 'react';
import { itemById } from '../../data/service';
import { partsOf } from '../schedule-column/shell';
import { useLive } from '../_slide-cards/frame';

export const song = itemById('morning');
export const parts = partsOf(song);
export const graphicsAt = (i: number) => song.graphics?.filter(g => g.under === i) ?? [];
export const steps = (start: number, count: number) => Array.from({ length: count }, (_, k) => start + k);

export function useSong() {
  const live = useLive(2);
  const [graphic, setGraphic] = useState<string | null>(null);
  return { ...live, graphic, toggle: (id: string) => setGraphic(g => g === id ? null : id) };
}
export type SongState = ReturnType<typeof useSong>;
