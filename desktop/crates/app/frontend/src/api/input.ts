import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from './tauri';

export type InputAction = 'next' | 'previous' | 'next_item' | 'previous_item' | 'live' | 'black' | 'clear' | 'logo' | 'play_pause' | 'stop'
  | 'clear_all' | 'clear_slide' | 'clear_background' | 'clear_audio' | 'clear_messages' | 'clear_graphics' | 'restore_clears' | 'freeze'
  | 'obs_start_stream' | 'obs_stop_stream' | 'obs_start_recording' | 'obs_stop_recording' | 'projectors_on' | 'projectors_off' | 'projectors_blank' | 'projectors_unblank' | 'atem_cut' | 'atem_auto' | 'lights_off';
export type MidiMessage = 'note' | 'control' | 'program';
export type InputTrigger =
  | { device: 'key'; key: string; ctrl: boolean; alt: boolean; shift: boolean }
  | { device: 'midi'; message: MidiMessage; channel: number; number: number }
  | { device: 'stream_deck'; button: number };
export type InputBinding = { trigger: InputTrigger; action: InputAction };
export type InputBindings = { version: number; bindings: InputBinding[] };

export const actionLabels: Record<InputAction, string> = {
  next: 'Next', previous: 'Previous', next_item: 'Next item', previous_item: 'Previous item',
  live: 'Live', black: 'Black (toggle)', clear: 'Clear text (toggle)', logo: 'Logo (toggle)', play_pause: 'Play / pause media', stop: 'Stop media',
  clear_all: 'Clear text and graphics', clear_slide: 'Clear text, layer key (toggle)', clear_background: 'Clear background (toggle)', clear_audio: 'Clear audio (toggle)',
  clear_messages: 'Clear messages (toggle)', clear_graphics: 'Clear graphics (toggle)', restore_clears: 'Restore last clear', freeze: 'Freeze outputs (toggle)',
  obs_start_stream: 'OBS: start stream', obs_stop_stream: 'OBS: stop stream', obs_start_recording: 'OBS: start recording', obs_stop_recording: 'OBS: stop recording',
  projectors_on: 'Projectors: switch on', projectors_off: 'Projectors: switch off', projectors_blank: 'Projectors: blank picture', projectors_unblank: 'Projectors: show picture',
  atem_cut: 'ATEM: cut', atem_auto: 'ATEM: auto transition', lights_off: 'Lights off',
};
export const inputActions = Object.keys(actionLabels) as InputAction[];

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
  return `Stream Deck key ${trigger.button + 1}`;
}

export const sameTrigger = (a: InputTrigger, b: InputTrigger) => JSON.stringify(a) === JSON.stringify(b);

function ignored(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null;
  if (event.defaultPrevented || event.isComposing || event.repeat) return true;
  if (target?.closest('input, textarea, select, [contenteditable=""], [contenteditable="true"]')) return true;
  return !!document.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]');
}

export function useInputBindings(): InputBindings | null {
  const [bindings, setBindings] = useState<InputBindings | null>(null);
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<InputBindings>('input:bindings', ({ payload }) => { if (!disposed) setBindings(payload); }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    void invoke<InputBindings>('get_input_bindings').then(value => { if (!disposed) setBindings(value); }).catch(console.error);
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return bindings;
}

export function useKeyboardInput(bindings: InputBindings | null, onError: (message: string) => void) {
  useEffect(() => {
    if (!bindings) return;
    const onKey = (event: KeyboardEvent) => {
      if (ignored(event)) return;
      const trigger = keyTrigger(event);
      const binding = bindings.bindings.find(b => sameTrigger(b.trigger, trigger));
      if (!binding) return;
      event.preventDefault();
      void invoke('trigger_action', { action: binding.action }).catch(e => onError(String(e)));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [bindings, onError]);
}
