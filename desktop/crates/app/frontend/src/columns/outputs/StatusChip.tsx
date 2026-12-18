import type { DisplayMode } from '../../api/useEngine';
import { t } from '../../i18n';

type Props = { display: DisplayMode; frozen?: boolean; loading?: boolean };

export default function StatusChip({ display, frozen, loading }: Props) {
  const [tone, text] = frozen ? ['frozen', t("Frozen")] : display === 'black' ? ['black', t("Black")] : display === 'logo' ? ['logo', t("Logo")] : loading ? ['loading', t("Loading…")] : [null, null];
  if (!tone) return null;
  return <span className={`output-chip is-${tone}`} role="status">{text}</span>;
}
