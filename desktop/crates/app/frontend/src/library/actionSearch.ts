import { triggerLabel } from '../api/triggers.ts';
import type { Action, ActionInfo, InputBindings } from '../api/input';

export type ActionResult = { kind: 'action'; label: string; detail: string; action: Action };

const variants: [string, boolean | undefined][] = [['switch', undefined], ['turn on', true], ['turn off', false]];

function entries(catalog: ActionInfo[], bindings: InputBindings | null): ActionResult[] {
  const keyOf = (action: Action) => {
    const found = bindings?.bindings.find(b => b.action === action.action && (!('on' in action) || (b as { on?: boolean }).on === action.on));
    return found ? triggerLabel(found.trigger) : 'Not bound to a key';
  };
  return catalog.filter(info => info.params.length === 0).flatMap(info => info.stateful
    ? variants.map(([word, on]) => { const action = (on === undefined ? { action: info.id } : { action: info.id, on }) as Action; return { kind: 'action' as const, label: `${info.label}: ${word}`, detail: keyOf(action), action }; })
    : [{ kind: 'action' as const, label: info.label, detail: keyOf({ action: info.id } as Action), action: { action: info.id } as Action }]);
}

export function searchActions(query: string, catalog: ActionInfo[], bindings: InputBindings | null, limit = 8): ActionResult[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return [];
  return entries(catalog, bindings).filter(entry => words.every(word => entry.label.toLowerCase().includes(word))).slice(0, limit);
}

export function allActions(catalog: ActionInfo[], bindings: InputBindings | null): ActionResult[] {
  return entries(catalog, bindings);
}

