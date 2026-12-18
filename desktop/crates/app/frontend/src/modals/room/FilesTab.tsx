import { useState } from 'react';
import type { MediaFile } from '../../api/models';
import { roomCommand, type Upload } from '../../api/room';

type Accepted = { media: MediaFile | null; pdf: string | null };
type Props = { uploads: Upload[]; canAdd: boolean; onMedia: (media: MediaFile, toService: boolean) => Promise<void>; onPdf: (name: string) => void; onError: (message: string) => void };

const size = (bytes: number) => bytes < 1024 * 1024 ? `${Math.max(1, Math.round(bytes / 1024))} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;
const kinds = { image: 'Picture', video: 'Video', audio: 'Audio', pdf: 'PDF slides' };

export default function FilesTab({ uploads, canAdd, onMedia, onPdf, onError }: Props) {
  const [busy, setBusy] = useState<number | null>(null);
  async function accept(upload: Upload, toService: boolean) {
    setBusy(upload.id);
    try {
      const done = await roomCommand('room_upload_accept', { id: upload.id }) as Accepted | undefined;
      if (done?.pdf) onPdf(done.pdf);
      else if (done?.media) await onMedia(done.media, toService);
    } catch (e) { onError(String(e)); }
    setBusy(null);
  }
  if (!uploads.length) return <p className="room-empty">Nothing is waiting. Phones paired as presenters can send pictures and files, and guests can use the upload links made under Settings, Remote. Nothing is used until you accept it here.</p>;
  return <ul className="room-files">{uploads.map(upload => <li key={upload.id}>
    <span><strong>{upload.name}</strong><small>{kinds[upload.kind]}, {size(upload.size)}, from {upload.from}</small></span>
    {upload.kind === 'pdf'
      ? <button className="primary-action" disabled={busy === upload.id} onClick={() => void accept(upload, false)}>Open as slides</button>
      : <>
        <button disabled={busy === upload.id} onClick={() => void accept(upload, false)}>Add to library</button>
        <button className="primary-action" disabled={busy === upload.id || !canAdd} title={canAdd ? 'Add it to the end of the service' : 'Open a service first'} onClick={() => void accept(upload, true)}>Add to service</button>
      </>}
    <button disabled={busy === upload.id} onClick={() => void roomCommand('room_upload_decline', { id: upload.id })}>Decline</button>
  </li>)}</ul>;
}
