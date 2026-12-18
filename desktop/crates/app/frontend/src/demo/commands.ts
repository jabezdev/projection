import type { UiOnlyOutput, UiOnlyPair, UiOnlyProgramState } from './types';
import { saveUiOnlyStore } from './store';
import { emitUiOnly } from './events';
import { UI_ONLY_MONITORS, UiOnlyEngine } from './engine';
import { runTemplateCommand } from './templates';
import { runThemeCommand } from './themes';
import { runBibleCommand } from './bible';
import { runLibraryCommand } from './libraryCommands';
import { runServiceCommand } from './serviceCommands';
import { runProgramCommand } from './programCommands';
import type { Handled } from './records';

const runners: ((engine: UiOnlyEngine, command: string, args: Record<string, unknown> | undefined, now: number) => Handled)[] = [runLibraryCommand, runServiceCommand, runProgramCommand];

export async function runDemoCommand<T = unknown>(engine: UiOnlyEngine, command: string, args?: Record<string, unknown>): Promise<T> {
  const now = Date.now();

  try {
    for (const run of runners) {
      const handled = run(engine, command, args, now);
      if (handled.done) return handled.value as T;
    }
    switch (command) {
      case 'set_display': {
        const display = args?.display as UiOnlyProgramState['display'];
        if (!display || !['logo', 'black', 'clear', 'live'].includes(display)) throw new Error('Invalid display mode');
        engine.store.program_state.display = display;
        engine.bumpVersion(); engine.persistAndBroadcast(); return undefined as T;
      }
      case 'get_engine_snapshot': return engine.snapshot() as T;

      case 'cue': {
        const itemId = String(args?.itemId);
        if (engine.items().some(i => i.id === itemId && i.kind.kind === 'audio')) { engine.music.play({ type: 'item', item_id: itemId }, engine.items(), engine.store.media); return undefined as T; }
        engine.setActiveItem(itemId, Number(args?.index ?? 0));
        engine.bumpVersion(); engine.persistAndBroadcast(); return undefined as T;
      }
      case 'go_to_item': {
        engine.setActiveItem(String(args?.itemId));
        engine.bumpVersion(); engine.persistAndBroadcast(); return undefined as T;
      }
      case 'go_to_step': {
        const index = Number(args?.index);
        if (!Number.isFinite(index)) throw new Error('go_to_step requires { index }');
        engine.setActiveItem(engine.store.program_state.active_item_id, index);
        engine.bumpVersion(); engine.persistAndBroadcast(); return undefined as T;
      }
      case 'nav_next':
      case 'nav_prev': {
        const dir = command === 'nav_next' ? 1 : -1;
        const items = engine.items();
        if (!items.length) return undefined as T;
        const activeId = engine.store.program_state.active_item_id;
        if (activeId == null) engine.setActiveItem(items[0].id);
        else {
          const activeIndex = items.findIndex(it => it.id === activeId);
          const item = activeIndex >= 0 ? items[activeIndex] : null;
          const steps = item?.kind.kind === 'text' ? item.kind.data.steps : item?.kind.kind === 'presentation' ? item.kind.data.slides ?? [] : [];
          const current = engine.store.program_state.active_step_index ?? 0;
          if (steps.length && current + dir >= 0 && current + dir < steps.length) {
            engine.setActiveItem(activeId, current + dir);
          } else if (activeIndex >= 0) {
            let target = activeIndex + dir;
            while (target >= 0 && target < items.length && ['section', 'audio'].includes(items[target].kind.kind)) target += dir;
            if (target >= 0 && target < items.length) engine.setActiveItem(items[target].id);
          }
        }
        engine.bumpVersion(); engine.persistAndBroadcast(); return undefined as T;
      }

      case 'get_output_displays': return engine.displays() as T;
      case 'get_outputs': return structuredClone(engine.outputsConfig) as T;
      case 'add_output': {
        const next = engine.addDemoOutput(args?.kind as 'audience' | 'stage' | 'lowerThird');
        emitUiOnly('output:list-changed', next);
        emitUiOnly('output:displays-changed', null);
        return next as T;
      }
      case 'add_feed_output': {
        const next = engine.addDemoFeed(args?.kind as 'audience' | 'stage' | 'lowerThird');
        emitUiOnly('output:list-changed', next);
        return next as T;
      }
      case 'get_feed_status': return [] as T;
      case 'start_recording': case 'stop_recording': throw new Error('Recording needs the desktop app.');
      case 'get_output_links': throw new Error('Sharing needs the desktop app.');
      case 'update_output': {
        const updated = args?.output as { id: string };
        engine.outputsConfig = {
          ...engine.outputsConfig,
          outputs: engine.outputsConfig.outputs.map(o => o.id === updated.id ? { ...o, ...updated } : o),
        };
        const next = structuredClone(engine.outputsConfig);
        emitUiOnly('output:list-changed', next);
        return next as T;
      }
      case 'remove_output': {
        const id = String(args?.id);
        engine.outputsConfig = {
          ...engine.outputsConfig,
          outputs: engine.outputsConfig.outputs.filter(o => o.id !== id),
        };
        delete engine.screens[id];
        const next = structuredClone(engine.outputsConfig);
        emitUiOnly('output:list-changed', next);
        emitUiOnly('output:displays-changed', null);
        return next as T;
      }
      case 'get_output_patterns': {
        const map: Record<string, string> = {};
        for (const [id, screen] of Object.entries(engine.screens)) {
          if (screen.pattern && screen.pattern !== 'none') map[id] = screen.pattern;
        }
        return map as T;
      }
      case 'set_output_pattern': {
        const output = String(args?.output);
        if (engine.screens[output]) engine.screens[output].pattern = String(args?.pattern ?? 'none');
        emitUiOnly('output:displays-changed', null);
        const map: Record<string, string> = {};
        for (const [id, screen] of Object.entries(engine.screens)) {
          if (screen.pattern && screen.pattern !== 'none') map[id] = screen.pattern;
        }
        return map as T;
      }
      case 'identify_outputs': return undefined as T;
      case 'set_output_display': {
        const output = String(args?.output);
        if (!(output in engine.screens)) throw new Error('Unknown output');
        const monitor = Number(args?.monitor);
        if (UI_ONLY_MONITORS[monitor]?.key !== args?.key) throw new Error('The connected displays changed. Choose the display again.');
        engine.screens[output] = {
          ...engine.screens[output],
          monitor,
          shown: engine.screens[output].shown,
          fullscreen: Boolean(args?.fullscreen),
          size: (args?.size as UiOnlyPair | null) ?? null,
          aspect: (args?.aspect as UiOnlyPair | null) ?? null,
          geometry: (args?.geometry as UiOnlyOutput['geometry']) ?? null,
          decorations: Boolean(args?.decorations),
          allowOperatorFullscreen: Boolean(args?.allowOperatorFullscreen),
        };
        return engine.displays() as T;
      }
      case 'set_output_shown': {
        const output = String(args?.output);
        if (!(output in engine.screens)) throw new Error('Unknown output');
        engine.screens[output] = { ...engine.screens[output], shown: Boolean(args?.shown) };
        emitUiOnly('output:shown', Object.values(engine.screens).some(screen => screen.shown));
        return engine.displays() as T;
      }

      default: {
        const bible = runBibleCommand(command, args);
        if (bible.done) return bible.value as T;
        const themes = runThemeCommand(engine.store, command, args);
        if (themes.done) return themes.value as T;
        const handled = runTemplateCommand(engine.store, command, args);
        if (handled.done) { saveUiOnlyStore(engine.store); return handled.value as T; }
        console.debug('[ui-only] unhandled invoke', command, args);
        return undefined as T;
      }
    }
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    console.warn('[ui-only] invoke error', command, message);
    engine.emit({
      type: 'error',
      payload: { source: command, message, recoverable: true },
    });
    throw e;
  }
}
