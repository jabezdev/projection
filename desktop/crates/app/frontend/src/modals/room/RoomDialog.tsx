import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import type { MediaFile } from '../../api/models';
import { useRoom, type RoomSummary } from '../../api/room';
import ChatTab from './ChatTab';
import FilesTab from './FilesTab';
import PollPanel from './PollPanel';
import QuestionsPanel from './QuestionsPanel';

type Tab = 'chat' | 'files' | 'audience';
type Props = {
  summary: RoomSummary; canAdd: boolean; start?: Tab;
  onMedia: (media: MediaFile, toService: boolean) => Promise<void>; onPdf: (name: string) => void; onSettings: () => void; onClose: () => void;
};

export default function RoomDialog({ summary, canAdd, start, onMedia, onPdf, onSettings, onClose }: Props) {
  const [tab, setTab] = useState<Tab>(start ?? (summary.uploads && !summary.unread ? 'files' : 'chat'));
  const [room] = useRoom(summary);
  const [error, setError] = useState('');
  const tabs: [Tab, string, number][] = [['chat', 'Messages', room.summary.unread], ['files', 'Files', room.uploads.length], ['audience', 'Audience', room.summary.questions]];
  return <Modal onDismiss={onClose}>
    <section className="room-dialog" role="dialog" aria-modal="true" aria-label="Room">
      <header className="surface-header">
        <div><h2>Room</h2><small>Phones, guests and the congregation</small></div>
        <button className="icon-button" aria-label="Open the remote settings" title="Remote settings" onClick={onSettings}><Icon name="settings"/></button>
        <button autoFocus className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button>
      </header>
      <div className="settings-tabs" role="tablist">{tabs.map(([id, label, count]) => <button key={id} role="tab" aria-selected={tab === id} onClick={() => setTab(id)}>{label}{count > 0 ? ` (${count})` : ''}</button>)}</div>
      {error && <p role="alert" className="ui-error room-error">{error}</p>}
      <div className="room-body">
        {tab === 'chat' && <ChatTab room={room} onError={setError}/>}
        {tab === 'files' && <FilesTab uploads={room.uploads} canAdd={canAdd} onMedia={onMedia} onPdf={onPdf} onError={setError}/>}
        {tab === 'audience' && <><PollPanel poll={room.audience.poll} onError={setError}/><QuestionsPanel open={room.audience.qa_open} questions={room.audience.questions} onError={setError}/></>}
      </div>
    </section>
  </Modal>;
}
