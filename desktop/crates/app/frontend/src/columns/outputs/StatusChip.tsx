import type { DisplayMode } from '../../api/useEngine';

type Props = { display: DisplayMode; frozen?: boolean; loading?: boolean };

export default function StatusChip({ display, frozen, loading }: Props) {
  const [tone, text] = frozen ? ['frozen', 'Frozen'] : display === 'black' ? ['black', 'Black'] : display === 'logo' ? ['logo', 'Logo'] : loading ? ['loading', 'Loading…'] : [null, null];
  if (!tone) return null;
  return <span className={`output-chip is-${tone}`} role="status">{text}</span>;
}
