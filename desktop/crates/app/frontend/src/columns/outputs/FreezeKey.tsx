import { Icon } from '../../ui/Icons';

type Props = { frozen: boolean; onFreeze: (frozen: boolean) => void };

export default function FreezeKey({ frozen, onFreeze }: Props) {
  return <button className="projection-key freeze-key" aria-pressed={frozen}
    title={frozen ? 'The outputs are frozen. Click to show what you have cued (F8).' : 'Hold the outputs still while you get the next thing ready (F8)'}
    onClick={() => onFreeze(!frozen)}>
    <Icon name="freeze"/><span>{frozen ? 'Unfreeze' : 'Freeze'}</span>
  </button>;
}
