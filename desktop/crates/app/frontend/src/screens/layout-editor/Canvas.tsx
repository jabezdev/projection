import { useRef } from 'react';
import type { Element } from '../../api/layout';
import { move, resize, type Handle, type Rect } from '../../layout/ops';
import type { LayoutEditorState } from './useLayoutEditor';
import { usePreviewImage } from './usePreviewImage';
import { isTauri } from '../../api/tauri';

const HANDLES: Handle[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];
type Drag = { id: string; handle: Handle | null; x: number; y: number; start: Rect };

const rectOf = (e: Element): Rect => ({ x: e.x, y: e.y, w: e.w, h: e.h });
const percent = (n: number) => `${n / 10}%`;

function Preview({ element }: { element: Element }) {
  const c = element.content;
  const label = c.type === 'text' ? c.text : c.type === 'qr' ? 'QR' : c.type === 'image' ? c.path.split(/[\\/]/).pop() || 'Image' : '';
  return <span className={`le-fill le-${c.type}`}>{label}</span>;
}

export default function Canvas({ ed, snap }: { ed: LayoutEditorState; snap: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  const drag = useRef<Drag | null>(null);
  const url = usePreviewImage(ed.layout);
  const native = isTauri() && !!url;

  function start(e: React.PointerEvent, element: Element, handle: Handle | null) {
    e.stopPropagation();
    ed.select(element.id);
    box.current?.focus({ preventScroll: true });
    if (element.locked) return;
    drag.current = { id: element.id, handle, x: e.clientX, y: e.clientY, start: rectOf(element) };
    box.current?.setPointerCapture(e.pointerId);
    ed.begin();
  }

  function track(e: React.PointerEvent) {
    const d = drag.current;
    const surface = box.current;
    if (!d || !surface) return;
    const bounds = surface.getBoundingClientRect();
    const dx = ((e.clientX - d.x) / bounds.width) * 1000;
    const dy = ((e.clientY - d.y) / bounds.height) * 1000;
    ed.patch(d.id, d.handle ? resize(d.start, d.handle, dx, dy, snap) : move(d.start, dx, dy, snap), false);
  }

  return <div className="me-stage"><div className="me-stage-view" onPointerDown={() => ed.select(null)}>
    <div className="me-canvas le-canvas" ref={box} tabIndex={-1} style={{ aspectRatio: '16 / 9' }} onPointerMove={track} onPointerUp={() => { drag.current = null; }} onPointerCancel={() => { drag.current = null; }}>
      {native && <img src={url} alt="" draggable={false}/>}
      {!native && <div className="me-canvas-empty">{isTauri() ? 'Rendering preview…' : 'The real preview renders in the desktop app'}</div>}
      {ed.layout.elements.map(element => element.hidden ? null : (
        <div key={element.id} className={`me-box le-box${ed.selected === element.id ? ' selected' : ''}${element.locked ? ' locked' : ''}`}
          style={{ left: percent(element.x), top: percent(element.y), width: percent(element.w), height: percent(element.h) }}
          onPointerDown={e => start(e, element, null)}>
          {!native && <Preview element={element}/>}
          {ed.selected === element.id && !element.locked && HANDLES.map(h => <i key={h} className={`le-handle le-${h}`} onPointerDown={e => start(e, element, h)}/>)}
        </div>
      ))}
    </div>
  </div></div>;
}
