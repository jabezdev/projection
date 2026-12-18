import { useRef, useState, type PointerEvent } from 'react';
import { Icon } from '../../../ui/Icons';
import { colors, emptyDrawing, extend, isEmpty, polyline, spotlightAt, toSpan, undo, withStroke, type Drawing, type Stroke, type Tool } from './drawing';
import { useDrawing } from './useDrawing';

type Props = { aspect: number; text: string; shown?: Drawing };

const tools: [Tool, string, string][] = [['pen', 'Pen', 'Draw a line'], ['highlight', 'Highlight', 'Mark text with a wide see-through line'], ['spotlight', 'Spotlight', 'Dim everything except a circle you move']];

export default function DrawPad({ aspect, text, shown }: Props) {
  const { drawing, set } = useDrawing(shown);
  const [tool, setTool] = useState<Tool>('pen');
  const [color, setColor] = useState(colors[0]);
  const surface = useRef<HTMLDivElement>(null);
  const current = useRef<Stroke | null>(null);
  const point = (event: PointerEvent) => toSpan(event.clientX, event.clientY, surface.current!.getBoundingClientRect());
  const down = (event: PointerEvent) => {
    event.currentTarget.setPointerCapture(event.pointerId);
    const at = point(event);
    if (tool === 'spotlight') { set(spotlightAt(drawing, at), { hold: true }); return; }
    current.current = { kind: tool, color, points: [at] };
    set(withStroke(drawing, current.current), { hold: true });
  };
  const move = (event: PointerEvent) => {
    if (!event.buttons) return;
    if (tool === 'spotlight') { set(spotlightAt(drawing, point(event)), { hold: true }); return; }
    if (!current.current) return;
    const stroke = extend(current.current, point(event));
    if (stroke === current.current) return;
    const strokes = (drawing.strokes ?? []).slice(0, -1);
    current.current = stroke;
    set({ ...drawing, strokes: [...strokes, stroke] }, { hold: true });
  };
  const up = () => { current.current = null; set(drawing, { now: true }); };
  const view = (stroke: Stroke) => <polyline key={stroke.points.length + stroke.color + stroke.kind + stroke.points[0]?.join()} className={`draw-stroke is-${stroke.kind}`} stroke={stroke.color} points={polyline(stroke.points.length === 1 ? [stroke.points[0], [stroke.points[0][0] + 1, stroke.points[0][1]]] : stroke.points, aspect)}/>;
  const spot = drawing.spotlight;
  return <div className="draw-pad" role="group" aria-label="Draw on the projection">
    <div className="draw-tools" role="group" aria-label="Drawing tools">
      {tools.map(([id, label, hint]) => <button key={id} aria-pressed={tool === id} title={hint} onClick={() => setTool(id)}>{label}</button>)}
      <span className="draw-swatches" role="group" aria-label="Colour">{colors.map(value => <button key={value} className="draw-swatch" aria-label={`Colour ${value}`} aria-pressed={color === value} style={{ background: value }} disabled={tool === 'spotlight'} onClick={() => setColor(value)}/>)}</span>
    </div>
    <div ref={surface} className="draw-surface" style={{ aspectRatio: aspect }} onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up}>
      <p className="draw-text" aria-hidden="true">{text}</p>
      <svg viewBox={`0 0 10000 ${10000 / aspect}`} preserveAspectRatio="none" aria-hidden="true">
        {(drawing.strokes ?? []).map(view)}
        {spot && <circle className="draw-spot" cx={spot[0]} cy={spot[1] / aspect} r={1100}/>}
      </svg>
    </div>
    <div className="draw-actions">
      <button disabled={!drawing.strokes?.length} onClick={() => set(undo(drawing), { now: true })}><Icon name="undo"/>Undo</button>
      <button disabled={isEmpty(drawing)} onClick={() => set(emptyDrawing, { now: true })}><Icon name="clear-all"/>Clear drawing</button>
      <small>Marks stay until the slide changes</small>
    </div>
  </div>;
}
