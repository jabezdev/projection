import type { Action, InputBinding, InputTrigger } from './input';

export function keyTrigger(event: KeyboardEvent): InputTrigger {
  const key = event.key === ' ' ? 'Space' : event.key.length === 1 ? event.key.toLowerCase() : event.key;
  return { device: 'key', key, ctrl: event.ctrlKey || event.metaKey, alt: event.altKey, shift: event.shiftKey };
}

const keyNames: Record<string, string> = { ArrowRight: '→', ArrowLeft: '←', ArrowUp: '↑', ArrowDown: '↓', Space: 'Space', PageDown: 'Page Down', PageUp: 'Page Up', Escape: 'Esc' };
export function triggerLabel(trigger: InputTrigger): string {
  if (trigger.device === 'key') {
    const key = keyNames[trigger.key] || (trigger.key.length === 1 ? trigger.key.toUpperCase() : trigger.key);
    return [trigger.ctrl && 'Ctrl', trigger.alt && 'Alt', trigger.shift && 'Shift', key].filter(Boolean).join('+');
  }
  if (trigger.device === 'midi') return `MIDI ${trigger.message === 'note' ? 'note' : trigger.message === 'control' ? 'CC' : 'program'} ${trigger.number} (channel ${trigger.channel})`;
  if (trigger.device === 'hid') return `USB device ${trigger.name}, button ${trigger.report}`;
  return `Stream Deck key ${trigger.button + 1}`;
}

export const sameTrigger = (a: InputTrigger, b: InputTrigger) => JSON.stringify(a) === JSON.stringify(b);

export function actionOf(binding: InputBinding): Action {
  const action: Record<string, unknown> = { ...binding };
  delete action.trigger;
  return action as Action;
}

export const onSuffix = (action: Action) => 'on' in action && action.on !== undefined ? (action.on ? ' (on)' : ' (off)') : '';
