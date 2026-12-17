import { useCallback, useMemo, useState } from 'react';
import type { Layout } from '../../api/layout';
import { duplicate, newElement, nudge, patch, remove, reorder, restyle, type ElementKind } from '../../layout/ops';

type History = { layout: Layout; past: Layout[]; future: Layout[] };

export function useLayoutEditor(initial: Layout) {
  const [history, setHistory] = useState<History>({ layout: initial, past: [], future: [] });
  const [selected, setSelected] = useState<string | null>(initial.elements.at(-1)?.id ?? null);
  const [saved, setSaved] = useState(() => JSON.stringify(initial));
  const layout = history.layout;

  const set = useCallback((next: Layout, record = true) => {
    setHistory(h => record ? { layout: next, past: [...h.past.slice(-99), h.layout], future: [] } : { ...h, layout: next });
  }, []);
  const begin = useCallback(() => setHistory(h => ({ ...h, past: [...h.past.slice(-99), h.layout], future: [] })), []);
  const undo = useCallback(() => setHistory(h => h.past.length ? { layout: h.past[h.past.length - 1], past: h.past.slice(0, -1), future: [h.layout, ...h.future] } : h), []);
  const redo = useCallback(() => setHistory(h => h.future.length ? { layout: h.future[0], past: [...h.past, h.layout], future: h.future.slice(1) } : h), []);

  const actions = useMemo(() => ({
    add(kind: ElementKind) {
      const element = newElement(kind, layout);
      set({ ...layout, elements: [...layout.elements, element] });
      setSelected(element.id);
    },
    patch: (id: string, change: Parameters<typeof patch>[2], record = true) => set(patch(layout, id, change), record),
    style: (id: string, key: string, value: string | null) => set(restyle(layout, id, key, value)),
    remove(id: string) {
      set(remove(layout, id));
      setSelected(null);
    },
    duplicate(id: string) {
      const copy = duplicate(layout, id);
      set(copy.layout);
      setSelected(copy.id);
    },
    reorder: (id: string, by: -1 | 1) => set(reorder(layout, id, by)),
    nudge(id: string, dx: number, dy: number) {
      const element = layout.elements.find(e => e.id === id);
      if (element) set(patch(layout, id, nudge(element, dx, dy)));
    },
  }), [layout, set]);

  return {
    layout, set, begin, undo, redo, canUndo: history.past.length > 0, canRedo: history.future.length > 0,
    dirty: JSON.stringify(layout) !== saved, markSaved: () => setSaved(JSON.stringify(layout)),
    selected, select: setSelected, element: layout.elements.find(e => e.id === selected) ?? null, ...actions,
  };
}

export type LayoutEditorState = ReturnType<typeof useLayoutEditor>;
