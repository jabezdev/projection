import type { Cleared, LayerCommand, ProgramState } from '../api/useEngine';

const NONE: Cleared = { background: false, slide: false, audio: false, messages: false, graphics: false };
const any = (cleared: Cleared) => Object.values(cleared).some(Boolean);
const same = (a: Cleared, b: Cleared) => (Object.keys(a) as (keyof Cleared)[]).every(key => a[key] === b[key]);

export class DemoLayers {
  private restore: Cleared | null = null;

  apply(program: ProgramState, command: LayerCommand) {
    const old = { ...NONE, ...program.cleared };
    if (command.type === 'set_frozen') { program.frozen = command.payload.frozen; return; }
    if (command.type === 'restore_clears') {
      if (this.restore) this.set(program, this.restore, null);
      return;
    }
    const next = command.type === 'clear_all' ? { background: true, slide: true, audio: true, messages: old.messages, graphics: true }
      : { ...old, [command.payload.layer]: !old[command.payload.layer] };
    if (!same(next, old)) this.set(program, next, any(next) ? old : null);
  }

  navigated(program: ProgramState, itemChanged: boolean, stepChanged: boolean) {
    const old = { ...NONE, ...program.cleared };
    const next = { ...old, slide: old.slide && !itemChanged && !stepChanged, background: old.background && !itemChanged, audio: old.audio && !itemChanged };
    if (!same(next, old)) this.set(program, next, null);
  }

  private set(program: ProgramState, cleared: Cleared, restore: Cleared | null) {
    this.restore = restore;
    program.cleared = cleared;
    program.can_restore = !!restore;
  }
}
