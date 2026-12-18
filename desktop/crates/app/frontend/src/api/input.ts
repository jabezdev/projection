import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from './tauri';

export type StateActionId = 'black' | 'logo' | 'freeze' | 'clear_all' | 'clear_slide' | 'clear_background' | 'clear_audio' | 'clear_messages' | 'clear_graphics' | 'clear_lower_third' | 'clear_overlays';
export type PressActionId = 'next' | 'previous' | 'next_item' | 'previous_item' | 'live' | 'restore_clears' | 'play' | 'pause' | 'play_pause' | 'stop' | 'stop_music'
  | 'clear_stage_message' | 'timer_pause' | 'timer_resume' | 'timer_clear' | 'hide_emphasis' | 'stop_macros';
export type Action =
  | { action: PressActionId }
  | { action: StateActionId; on?: boolean }
  | { action: 'go_to_item'; item_id: string }
  | { action: 'go_to_step'; index: number }
  | { action: 'cue'; item_id: string; index: number }
  | { action: 'stage_message'; text: string }
  | { action: 'timer_start' | 'timer_adjust'; seconds: number }
  | { action: 'show_emphasis'; item_id: string; cue_id: string }
  | { action: 'run_macro'; macro_id: string };
export type ActionGroup = 'go' | 'screen' | 'media' | 'stage' | 'graphics' | 'macros';
export type Access = 'view' | 'navigate' | 'operate';
export type ActionInfo = { id: string; label: string; group: ActionGroup; access: Access; stateful: boolean; params: { name: string; number: boolean }[] };
export type Role = 'operator' | 'presenter' | 'viewer';
export type MidiMessage = 'note' | 'control' | 'program';
export type InputTrigger =
  | { device: 'key'; key: string; ctrl: boolean; alt: boolean; shift: boolean }
  | { device: 'midi'; message: MidiMessage; channel: number; number: number }
  | { device: 'stream_deck'; button: number }
  | { device: 'hid'; name: string; report: string };
export type InputBinding = { trigger: InputTrigger } & Action;
export type InputBindings = { version: number; bindings: InputBinding[] };

export type StateDigest = {
  service: string | null; item_id: string | null; item: string | null; next_item: string | null; text: string;
  black: boolean; logo: boolean; frozen: boolean;
  cleared: { background: boolean; slide: boolean; audio: boolean; messages: boolean; graphics: boolean; lower_third: boolean; overlays: boolean };
  media: { paused: boolean; position_ms: number; duration_ms: number | null } | null;
  music: boolean; stage_message: string; timer_ms: number | null; version: number;
};

export const groupLabels: Record<ActionGroup, string> = { go: 'Move through the service', screen: 'Screen', media: 'Media', stage: 'Stage', graphics: 'Graphics', macros: 'Macros' };

export { actionOf, keyTrigger, onSuffix, sameTrigger, triggerLabel } from './triggers';
import { actionOf, keyTrigger, sameTrigger } from './triggers';

let catalog: Promise<ActionInfo[]> | null = null;
export function loadActionCatalog(): Promise<ActionInfo[]> {
  if (!isTauri()) return Promise.resolve([]);
  catalog ??= invoke<ActionInfo[]>('get_action_catalog').catch(() => { catalog = null; return []; });
  return catalog;
}

export function useActionCatalog(): ActionInfo[] {
  const [actions, setActions] = useState<ActionInfo[]>([]);
  useEffect(() => { let disposed = false; void loadActionCatalog().then(list => { if (!disposed) setActions(list); }); return () => { disposed = true; }; }, []);
  return actions;
}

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
      void invoke('trigger_action', { action: actionOf(binding) }).catch(e => onError(String(e)));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [bindings, onError]);
}
