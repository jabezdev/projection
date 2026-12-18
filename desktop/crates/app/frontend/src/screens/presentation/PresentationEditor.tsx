import { useRef, useState } from 'react';
import { invoke, invokeBytes, isTauri } from '../../api/tauri';
import { Icon } from '../../ui/Icons';
import { useMediaUrl } from '../../library/useMediaUrl';
import { newId, type MediaFile, type ServiceItem } from '../../api/models';
import Modal from '../../ui/modal/Modal';
function Thumbnail({ path }: { path: string }) { const url = useMediaUrl(path); return <img src={url || undefined} alt=""/>; }
export default function PresentationEditor({ images, item, onClose, onSave }: { images: MediaFile[]; item?: ServiceItem; onClose: () => void; onSave: (item: ServiceItem) => Promise<void> }) {
  const [title, setTitle] = useState(item?.title || 'Image presentation');
  const [paths, setPaths] = useState<string[]>(item?.content.kind === 'presentation' ? item.content.slides : []);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const drag = useRef<number | null>(null);
  function move(from: number, to: number) { setPaths(current => { const next = [...current]; const [path] = next.splice(from, 1); next.splice(to, 0, path); return next; }); }
  const [progress, setProgress] = useState('');
  const [order, setOrder] = useState<'name' | 'date'>('name');
  async function browseFolder() {
    setBusy(true); setError(''); setProgress('Copying the pictures into the library…');
    try {
      const found = await invoke<{ folder: string; paths: string[]; truncated: boolean } | null>('choose_presentation_folder', { order });
      if (!found) return;
      setPaths(current => [...current, ...found.paths]);
      if (!item && title === 'Image presentation' && found.folder) setTitle(found.folder);
      if (found.truncated) setError(`Only the first ${found.paths.length} pictures were added.`);
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); setProgress(''); }
  }
  async function browse() {
    try { const files = await invoke<string[]>('choose_presentation_images'); setPaths(current => [...current, ...files]); } catch (e) { setError(String(e)); }
  }
  async function importPdf(name: string, data: Uint8Array, save: (png: Blob, index: number) => Promise<string>) {
    setBusy(true); setError('');
    const stem = name.replace(/\.pdf$/i, '');
    try {
      const { renderPdf } = await import('../../library/pdf');
      for await (const page of renderPdf(data)) {
        setProgress(`Rendering page ${page.index} of ${page.count}…`);
        const path = await save(page.png, page.index);
        setPaths(current => [...current, path]);
      }
      if (!item && title === 'Image presentation') setTitle(stem);
    } catch (e) { setError(`Importing ${name}: ${String(e)}`); }
    finally { setBusy(false); setProgress(''); }
  }
  async function choosePdf() {
    try {
      const name = await invoke<string | null>('choose_pdf');
      if (!name) return;
      const data = new Uint8Array(await invoke<ArrayBuffer>('read_chosen_pdf'));
      const stem = name.replace(/\.pdf$/i, '');
      await importPdf(name, data, async (png, index) => invokeBytes<string>('save_slide_image', new Uint8Array(await png.arrayBuffer()), { 'x-slide-name': `${stem} p${index}.png` }));
    } catch (e) { setError(String(e)); }
  }
  return <Modal onDismiss={() => { if (!busy) onClose(); }}><form className="presentation-editor" role="dialog" aria-modal="true" aria-label="Image presentation" onSubmit={e => { e.preventDefault(); setBusy(true); const prev = item?.content.kind === 'presentation' ? item.content : undefined; void onSave({ ...item, id: item?.id ?? newId(), title: title.trim(), content: { kind: 'presentation', mediaId: prev?.mediaId, slides: paths, ...(prev?.sections?.length ? { sections: prev.sections } : {}), ...(prev?.advance_ms ? { advance_ms: prev.advance_ms } : {}), ...(prev?.looping ? { looping: true } : {}) } }).catch(e => { setError(String(e)); setBusy(false); }); }}>
    <header className="surface-header"><div><input aria-label="Presentation title" value={title} onChange={e => setTitle(e.target.value)} autoFocus/></div><button type="button" className="icon-button" aria-label="Close presentation editor" disabled={busy} onClick={onClose}><Icon name="close"/></button></header>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="presentation-import">{isTauri() ? <><button type="button" className="primary-action" disabled={busy} onClick={() => void browse()}><Icon name="plus"/>Import image group</button><button type="button" disabled={busy} onClick={() => void choosePdf()}><Icon name="plus"/>Import PDF…</button><button type="button" disabled={busy} onClick={() => void browseFolder()}><Icon name="plus"/>Import folder…</button><select aria-label="Folder order" value={order} disabled={busy} onChange={e => setOrder(e.target.value as 'name' | 'date')}><option value="name">Folder by name</option><option value="date">Folder by date</option></select></> : <><label className="primary-action">Import image group<input type="file" aria-label="Import presentation images" accept="image/*" multiple onChange={e => { const files = [...(e.target.files || [])]; void Promise.all(files.map(file => new Promise<string>((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(String(reader.result)); reader.onerror = reject; reader.readAsDataURL(file); }))).then(values => setPaths(current => [...current, ...values])).catch(e => setError(String(e))); }}/></label><label>Import PDF<input type="file" aria-label="Import a PDF" accept="application/pdf" onChange={e => { const file = e.target.files?.[0]; if (file) void file.arrayBuffer().then(buffer => importPdf(file.name, new Uint8Array(buffer), png => new Promise<string>((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(String(reader.result)); reader.onerror = reject; reader.readAsDataURL(png); }))); }}/></label></>}
      <select aria-label="Add library image" value="" onChange={e => { if (e.target.value) setPaths(current => [...current, e.target.value]); }}><option value="">Add an image from the library…</option>{images.filter(media => media.kind === 'image' && media.path).map(media => <option key={media.id} value={media.path}>{media.title}</option>)}</select><small>{progress || 'Import images, a folder of pictures or a PDF (each page becomes a slide), then drag them into order.'}</small>
    </div><div className="presentation-image-list">{paths.map((path, index) => <div key={`${index}-${path}`} className="presentation-image-row" draggable onDragStart={e => { drag.current = index; e.dataTransfer.setData('text/plain', String(index)); }} onDragEnd={() => { drag.current = null; }} onDragOver={e => e.preventDefault()} onDrop={e => { e.preventDefault(); if (drag.current !== null) move(drag.current, index); drag.current = null; }}><Icon name="grip"/><Thumbnail path={path}/><span>Slide {index + 1}<small>{path.startsWith('data:') ? 'Imported image' : path.split(/[\\/]/).pop()}</small></span><button type="button" className="icon-button" aria-label={`Move slide ${index + 1} up`} disabled={!index} onClick={() => move(index, index - 1)}><Icon name="up"/></button><button type="button" className="icon-button" aria-label={`Move slide ${index + 1} down`} disabled={index === paths.length - 1} onClick={() => move(index, index + 1)}><Icon name="down"/></button><button type="button" className="icon-button" aria-label={`Remove slide ${index + 1}`} onClick={() => setPaths(current => current.filter((_, i) => i !== index))}><Icon name="close"/></button></div>)}{!paths.length && <p className="empty-panel">Choose your images to start the presentation.</p>}</div>
    <footer><span>{paths.length} slides</span><button type="button" disabled={busy} onClick={onClose}>Cancel</button><button className="primary-action" disabled={busy || !paths.length || !title.trim()}>{busy ? 'Saving…' : 'Save presentation'}</button></footer>
  </form></Modal>;
}
