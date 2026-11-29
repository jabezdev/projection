import AlertDialog from '../../ui/modal/AlertDialog';

export type Removal = { id: string; title: string; count: number };
type Props = { removal: Removal; onClose: () => void; onRemove: (withItems: boolean) => void };

export default function RemoveSectionDialog({ removal, onClose, onRemove }: Props) {
  return <AlertDialog label="Remove section" message={`Remove “${removal.title}”? It contains ${removal.count} item${removal.count === 1 ? '' : 's'}.`} onDismiss={onClose}>
    <button autoFocus onClick={onClose}>Cancel</button>
    <button onClick={() => { onClose(); onRemove(false); }}>Only the heading</button>
    <button className="primary-action" onClick={() => { onClose(); onRemove(true); }}>Section and items</button>
  </AlertDialog>;
}
