import type { ClipboardEvent, KeyboardEvent } from 'react';
import { capitalize } from '../../../song/capitalize';
import type { TidyOptions } from './useTidy';

function insert(area: HTMLTextAreaElement, text: string, onText: (value: string) => void) {
  area.setRangeText(text, area.selectionStart, area.selectionEnd, 'end');
  onText(area.value);
}

export function tidyPaste(event: ClipboardEvent<HTMLTextAreaElement>, options: TidyOptions, onText: (value: string) => void) {
  if (!options.onPaste) return;
  const pasted = event.clipboardData.getData('text');
  if (!pasted) return;
  event.preventDefault();
  insert(event.currentTarget, capitalize(pasted, options), onText);
}

export function splitSlide(event: KeyboardEvent<HTMLTextAreaElement>, onText: (value: string) => void) {
  if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return;
  event.preventDefault();
  insert(event.currentTarget, '\n\n', onText);
}
