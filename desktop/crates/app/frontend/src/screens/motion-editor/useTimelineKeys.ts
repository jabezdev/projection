import { useEffect } from 'react';
import { copyKeys, deleteKeys, parseKey, pasteKeys, sortKeys } from './keyframes';
import type { Editor } from './useEditor';

export function useTimelineKeys(ed: Editor) {
  useEffect(() => {
    function key(e: KeyboardEvent) {
      const tag = (e.target as HTMLElement).tagName;
      if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;
      const { template } = ed;
      const refs = ed.multi.map(parseKey);
      if ((e.key === 'Delete' || e.key === 'Backspace') && refs.length) {
        ed.set(deleteKeys(template, refs));
        ed.setMulti([]);
        ed.setSelection({ ...ed.selection, keyframeIndex: null });
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'c' && refs.length) {
        ed.setClipboard(copyKeys(template, refs));
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'v' && ed.clipboard.length && ed.selection.layerId && ed.selection.propPath) {
        ed.set(sortKeys(pasteKeys(template, ed.selection.layerId, ed.selection.propPath, ed.time, ed.clipboard)));
      } else if (e.key === ' ') {
        e.preventDefault();
        ed.setPlaying(!ed.playing);
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'z') {
        e.preventDefault();
        if (e.shiftKey) ed.redo(); else ed.undo();
      }
    }
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });
}
