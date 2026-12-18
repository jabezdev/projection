import { useState } from 'react';
import type { MediaFile } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import type { OutputDef } from '../../output/outputs';
import type { OverlaysConfig } from '../../output/overlays';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import AnnouncementsTab from './AnnouncementsTab';
import MessagesTab from './MessagesTab';
import PropsTab from './PropsTab';
import SignageTab from './SignageTab';

export type OverlaysTabId = 'messages' | 'props' | 'announcements' | 'signage';

type Props = {
  config: OverlaysConfig;
  program: ProgramState | null;
  outputs: OutputDef[];
  media: MediaFile[];
  initialTab?: OverlaysTabId;
  onSaveConfig: (next: OverlaysConfig) => Promise<void>;
  onError: (message: string) => void;
  onClose: () => void;
};

export default function OverlaysModal({ config, program, outputs, media, initialTab = 'messages', onSaveConfig, onError, onClose }: Props) {
  const [tab, setTab] = useState<OverlaysTabId>(initialTab);
  const messageCount = (program?.audience_message ? 1 : 0) + (program?.audience_queue?.length ?? 0);
  const propCount = program?.active_props?.length ?? 0;
  const announcementCount = program?.announcements?.length ?? 0;

  return <Modal onDismiss={onClose}>
    <section className="overlays-modal" role="dialog" aria-modal="true" aria-label="Audience messages and overlays">
      <header className="surface-header">
        <div><h2>Messages & overlays</h2></div>
        <button autoFocus className="icon-button" aria-label="Close messages and overlays" onClick={onClose}><Icon name="close"/></button>
      </header>
      <nav className="overlays-tabs" role="tablist" aria-label="Overlay sections">
        <button type="button" role="tab" aria-selected={tab === 'messages'} onClick={() => setTab('messages')}>
          <span>Alerts & tickers</span>{messageCount > 0 && <span className="overlays-badge">{messageCount}</span>}
        </button>
        <button type="button" role="tab" aria-selected={tab === 'props'} onClick={() => setTab('props')}>
          <span>Props</span>{propCount > 0 && <span className="overlays-badge">{propCount}</span>}
        </button>
        <button type="button" role="tab" aria-selected={tab === 'announcements'} onClick={() => setTab('announcements')}>
          <span>Announcements</span>{announcementCount > 0 && <span className="overlays-badge">{announcementCount}</span>}
        </button>
        <button type="button" role="tab" aria-selected={tab === 'signage'} onClick={() => setTab('signage')}>
          <span>Signage</span>{config.signage.enabled && <span className="overlays-badge">On</span>}
        </button>
      </nav>
      {tab === 'messages' && <MessagesTab config={config} program={program} outputs={outputs} onSaveConfig={onSaveConfig} onError={onError}/>}
      {tab === 'props' && <PropsTab config={config} program={program} outputs={outputs} media={media} onSaveConfig={onSaveConfig} onError={onError}/>}
      {tab === 'announcements' && <AnnouncementsTab config={config} program={program} outputs={outputs} media={media} onSaveConfig={onSaveConfig} onError={onError}/>}
      {tab === 'signage' && <SignageTab config={config} onSaveConfig={onSaveConfig} onError={onError}/>}
    </section>
  </Modal>;
}
