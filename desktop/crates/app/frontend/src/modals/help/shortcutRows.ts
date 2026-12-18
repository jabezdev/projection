import { actionLabels, inputActions, triggerLabel, type InputBindings } from '../../api/input';

export type ShortcutRow = { label: string; keys: string[] };

export const APP_SHORTCUTS: ShortcutRow[] = [
  { label: 'Search songs and media', keys: ['Ctrl+K'] },
  { label: 'Look up a Bible verse', keys: ['Ctrl+B'] },
  { label: 'Undo, redo', keys: ['Ctrl+Z', 'Ctrl+Y'] },
  { label: 'Go to the service, slides or screens column', keys: ['Ctrl+1', 'Ctrl+2', 'Ctrl+3'] },
  { label: 'Make the control window bigger, smaller, normal', keys: ['Ctrl++', 'Ctrl+-', 'Ctrl+0'] },
  { label: 'Open this help', keys: ['?', 'Ctrl+/'] },
  { label: 'Close a dialog', keys: ['Esc'] },
];

export function shortcutRows(bindings: InputBindings | null): ShortcutRow[] {
  const bound = inputActions.map(action => ({
    label: actionLabels[action],
    keys: (bindings?.bindings ?? []).filter(binding => binding.action === action && binding.trigger.device === 'key').map(binding => triggerLabel(binding.trigger)),
  })).filter(row => row.keys.length);
  return [...bound, ...APP_SHORTCUTS];
}
