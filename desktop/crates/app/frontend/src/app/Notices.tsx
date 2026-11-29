import { Icon } from '../ui/Icons';
import { useSyncStatus } from '../screens/settings/sync/useSyncStatus';
import { useUpdateReady } from './useUpdateReady';

type Props = { error: string; onDismissError: () => void; onReviewSync: () => void };

export default function Notices({ error, onDismissError, onReviewSync }: Props) {
  const [updateReady, dismissUpdate] = useUpdateReady();
  const [syncStatus] = useSyncStatus();
  return <>
    {updateReady && <div role="status" className="ui-notice">PALTO {updateReady} is ready to install: Settings → System.<button aria-label="Dismiss update notice" onClick={dismissUpdate}><Icon name="close"/></button></div>}
    {!!syncStatus?.conflicts && <div role="status" className="ui-notice">{syncStatus.conflicts} change{syncStatus.conflicts > 1 ? 's were' : ' was'} made here and online at the same time.<button onClick={onReviewSync}>Review</button></div>}
    {error && <div role="alert" className="ui-error">{error}<button aria-label="Dismiss error" onClick={onDismissError}><Icon name="close"/></button></div>}
  </>;
}
