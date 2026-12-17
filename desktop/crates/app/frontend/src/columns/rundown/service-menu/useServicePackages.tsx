import { useState, type ReactNode } from 'react';
import ResultDialog from '../../../data/ResultDialog';
import { count, exportServicePackage, importServicePackage, type PackageExported, type PackageImported } from '../../../data/api';

type Props = { serviceId?: string; onImported: () => Promise<void>; onOpen: (serviceId: string) => Promise<unknown>; onError: (message: string) => void };

function exported(result: PackageExported, includeMedia: boolean, close: () => void): ReactNode {
  const lead = `Saved to ${result.path}. It holds ${count(result.songs, 'song')} and ${count(result.media, 'media file')}${includeMedia ? '' : ' (media was left out on purpose)'}.`;
  return <ResultDialog title="Service package saved" lead={lead} onClose={close}
    groups={[{ heading: 'Not included', items: result.missing.map(name => includeMedia ? `${name} (the file was not found on this computer)` : name) }]}/>;
}

function imported(result: PackageImported, open: () => void, close: () => void): ReactNode {
  const lead = `Added the service “${result.title}”: ${count(result.songsAdded, 'new song')} (${count(result.songsReused, 'song')} already in the library) and ${count(result.mediaAdded, 'new media file')} (${count(result.mediaReused, 'file')} already here).`;
  return <ResultDialog title="Service package imported" lead={lead} onClose={close} closeLabel="Done"
    groups={[{ heading: 'Media that was not in the package', items: result.mediaMissing }]}>
    <button className="primary-action" onClick={open}>Open the service</button>
  </ResultDialog>;
}

export function useServicePackages({ serviceId, onImported, onOpen, onError }: Props) {
  const [dialog, setDialog] = useState<ReactNode>(null);
  const [busy, setBusy] = useState(false);
  const close = () => setDialog(null);
  const run = async (work: () => Promise<void>) => { setBusy(true); try { await work(); } catch (e) { onError(String(e)); } finally { setBusy(false); } };
  const exportPackage = (includeMedia: boolean) => serviceId && run(async () => {
    const result = await exportServicePackage(serviceId, includeMedia);
    if (result) setDialog(exported(result, includeMedia, close));
  });
  const importPackage = () => run(async () => {
    const result = await importServicePackage();
    if (!result) return;
    await onImported();
    setDialog(imported(result, () => { close(); void onOpen(result.serviceId); }, close));
  });
  return { busy, dialog, exportPackage, importPackage };
}
