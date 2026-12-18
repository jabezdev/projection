const COLUMNS = ['.rundown-pane', '.lyrics-pane', '.operator-controls'];
const TARGETS = ['[aria-current=step]', 'button:not(:disabled)', '[tabindex="0"]', 'input:not(:disabled)'];

export function columnIndex(key: string): number | null {
  const index = ['1', '2', '3'].indexOf(key);
  return index < 0 ? null : index;
}

export function focusColumn(index: number): boolean {
  const pane = document.querySelector<HTMLElement>(COLUMNS[index]);
  const target = pane && TARGETS.map(selector => pane.querySelector<HTMLElement>(selector)).find(Boolean);
  target?.focus({ preventScroll: false });
  return !!target;
}
