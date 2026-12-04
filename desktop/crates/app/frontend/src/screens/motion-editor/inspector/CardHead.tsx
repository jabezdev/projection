import { Glyph } from '../glyphs';

type Props = { title: React.ReactNode; onUp?(): void; onDown?(): void; onRemove(): void };

export function CardHead({ title, onUp, onDown, onRemove }: Props) {
  return (
    <div className="insp-card-head">
      <span className="insp-card-title">{title}</span>
      {onUp && <button title="Move up" onClick={onUp}><Glyph name="up" size={12}/></button>}
      {onDown && <button title="Move down" onClick={onDown}><Glyph name="down" size={12}/></button>}
      <button title="Remove" onClick={onRemove}><Glyph name="close" size={12}/></button>
    </div>
  );
}
