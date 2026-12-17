import type { Cleared, LayerCommand, ProgramState } from '../api/useEngine';

type Visual = [boolean, boolean, boolean, boolean, boolean];
const NONE: Cleared = { background: false, slide: false, audio: false, messages: false, graphics: false, lower_third: false, overlays: false };
const BLACK: Visual = [true, true, true, true, true];
const CLEAR: Visual = [false, true, true, true, true];
const any = (cleared: Cleared) => Object.values(cleared).some(Boolean);
const same = (a: Cleared, b: Cleared) => (Object.keys(a) as (keyof Cleared)[]).every(key => a[key] === b[key]);
const visual = (c: Cleared): Visual => [c.background, c.slide, c.graphics, c.lower_third, c.overlays];
const is = (c: Cleared, preset: Visual) => visual(c).every((v, i) => v === preset[i]);
const isPreset = (c: Cleared) => is(c, BLACK) || is(c, CLEAR);
const withVisual = (c: Cleared, [background, slide, graphics, lower_third, overlays]: Visual): Cleared => ({ ...c, background, slide, graphics, lower_third, overlays });

export class DemoLayers {
  private restore: Cleared | null = null;
  private presetFrom: Cleared | null = null;

  apply(program: ProgramState, command: LayerCommand) {
    const old = { ...NONE, ...program.cleared };
    if (command.type === 'set_frozen') { program.frozen = command.payload.frozen; return; }
    if (command.type === 'restore_clears') {
      if (this.restore) this.set(program, this.restore, null);
      return;
    }
    if (command.type === 'clear_all' || command.type === 'toggle_black') {
      this.set(program, this.toggle(old, command.type === 'clear_all' ? CLEAR : BLACK), old);
      return;
    }
    const next = { ...old, [command.payload.layer]: !old[command.payload.layer] };
    if (!isPreset(next)) this.presetFrom = null;
    else if (!isPreset(old)) this.presetFrom = old;
    if (!same(next, old)) this.set(program, next, any(next) ? old : null);
  }

  private toggle(now: Cleared, preset: Visual): Cleared {
    if (is(now, preset)) {
      const from = this.presetFrom && !isPreset(this.presetFrom) ? visual(this.presetFrom) : [false, false, false, false, false] as Visual;
      this.presetFrom = null;
      return withVisual(now, from);
    }
    if (!isPreset(now)) this.presetFrom = now;
    return withVisual(now, preset);
  }

  navigated(program: ProgramState, itemChanged: boolean, stepChanged: boolean) {
    const old = { ...NONE, ...program.cleared };
    if (is(old, BLACK)) return;
    const next = {
      ...old,
      slide: old.slide && !itemChanged && !stepChanged,
      lower_third: old.lower_third && !itemChanged && !stepChanged,
      background: old.background && !itemChanged,
      audio: old.audio && !itemChanged,
    };
    if (!isPreset(next)) this.presetFrom = null;
    if (!same(next, old)) this.set(program, next, null);
  }

  private set(program: ProgramState, cleared: Cleared, restore: Cleared | null) {
    this.restore = restore;
    program.cleared = cleared;
    program.can_restore = !!restore;
  }
}
