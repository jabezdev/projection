import { Icon } from '../../ui/Icons';

type Props = { label: string; disabled: boolean; dragging: boolean; onInsert: (anchor: HTMLElement) => void };

export default function InsertGap({ label, disabled, dragging, onInsert }: Props) {
  return <div className={`schedule-gap${dragging ? ' is-dragging' : ''}`}>
    <button data-rundown-insert="" disabled={disabled} aria-label={label} onClick={event => onInsert(event.currentTarget)}><Icon name="plus"/><span>Insert here</span></button>
  </div>;
}
