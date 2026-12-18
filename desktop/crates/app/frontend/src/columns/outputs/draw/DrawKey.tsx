import { useEffect, useRef, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import DrawPad from './DrawPad';
import { isEmpty, type Drawing } from './drawing';

type Props = { aspect: number; text: string; drawing?: Drawing };

export default function DrawKey({ aspect, text, drawing }: Props) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (event: PointerEvent) => { if (!root.current?.contains(event.target as Node)) setOpen(false); };
    const escape = (event: KeyboardEvent) => { if (event.key === 'Escape') setOpen(false); };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape); };
  }, [open]);
  const marked = !isEmpty(drawing);
  return <div className="draw-key" ref={root}>
    <button className={marked ? 'is-marked' : ''} aria-haspopup="dialog" aria-expanded={open} title={marked ? 'There are marks on the projection. Click to draw or clear them.' : 'Draw on the projection: pen, highlight or spotlight'} onClick={() => setOpen(!open)}>
      <Icon name="draw"/><span>Draw</span>
    </button>
    {open && <div className="draw-popover" role="dialog" aria-label="Draw on the projection" data-covers-monitors=""><DrawPad aspect={aspect} text={text} shown={drawing}/></div>}
  </div>;
}
