import type { BibleBookmark, BibleInfo } from '../../api/models';
import { Icon } from '../../ui/Icons';

type Props = {
  mode: 'recent' | 'favourites';
  items: BibleBookmark[];
  bibles: BibleInfo[];
  onPick: (item: BibleBookmark, show: boolean) => void;
  onClear?: () => void;
  onDelete?: (id: string) => void;
};

export default function SavedPassages({ mode, items, bibles, onPick, onClear, onDelete }: Props) {
  const abbr = (id: string) => bibles.find(b => b.id === id)?.abbreviation ?? id.toUpperCase();
  return <div className="bible-saved">
    <div className="bible-saved-head">
      <span className="field-hint">{mode === 'recent' ? 'Passages shown or added recently' : 'Pinned passages for quick recall'}</span>
      {mode === 'recent' && items.length > 0 && onClear && <button type="button" onClick={onClear}>Clear history</button>}
    </div>
    {!items.length
      ? <p className="field-hint">{mode === 'recent' ? 'No recent passages yet. Show or add a passage and it will appear here.' : 'No favourite passages yet. Click the star next to a passage title to pin it.'}</p>
      : <ul className="bible-saved-list">{items.map(item => <li key={item.id}>
        <button type="button" className="bible-saved-pick" title="Click to load, double-click to show live"
          onClick={() => onPick(item, false)} onDoubleClick={() => onPick(item, true)}>
          <strong>{item.reference}</strong>
          <small>{item.parallel ? `${abbr(item.translation)}, ${abbr(item.parallel)}` : abbr(item.translation)}{item.label ? ` (${item.label})` : ''}</small>
        </button>
        <button type="button" className="bible-saved-go" onClick={() => onPick(item, true)}>Show</button>
        {onDelete && <button type="button" className="icon-button" aria-label={`Remove ${item.reference} from favourites`} onClick={() => onDelete(item.id)}><Icon name="trash"/></button>}
      </li>)}</ul>}
  </div>;
}
