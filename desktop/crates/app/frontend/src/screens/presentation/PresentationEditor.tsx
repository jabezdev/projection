import { useRef, useState } from 'react';
import { invoke, invokeBytes, isTauri } from '../../api/tauri';
import { Icon } from '../../ui/Icons';
import { useMediaUrl } from '../../library/useMediaUrl';
import { newId, type MediaFile, type ServiceItem } from '../../api/models';
import Modal from '../../ui/modal/Modal';
type SlideRow = { path: string; note: string };
function Thumbnail({ path }: { path: string }) { const url = useMediaUrl(path); return <img src={url || undefined} alt=""/>; }
export default function PresentationEditor({ images, item, onClose, onSave }: { images: MediaFile[]; item?: ServiceItem; onClose: () => void; onSave: (item: ServiceItem) => Promise<void> }) {
  const [title, setTitle] = useState(item?.title || 'Image presentation');
  const [rows, setRows] = useState<SlideRow[]>(() => item?.content.kind === 'presentation' ? item.content.slides.map((path, i) => ({ path, note: item.content.kind === 'presentation' ? item.content.notes?.[i] ?? '' : '' })) : []);
  const paths = rows.map(r => r.path);
  const add = (added: string[]) => setRows(current => [...current, ...added.map(path => ({ path, note: '' }))]);
  const setNote = (index: number, note: string) => setRows(current => current.map((r, i) => i === index ? { ...r, note } : r));
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const drag = useRef<number | null>(null);
  function move(from: number, to: number) { setRows(current => { const next = [...current]; const [row] = next.splice(from, 1); next.splice(to, 0, row); return next; }); }
  const [progress, setProgress] = useState('');
  async function browse() {
    try { const files = await invoke<string[]>('choose_presentation_images'); add(files); } catch (e) { setError(String(e)); }
  }
  async function importPdf(name: string, data: Uint8Array, save: (png: Blob, index: number) => Promise<string>) {
    setBusy(true); setError('');
    const stem = name.replace(/\.pdf$/i, '');
    try {
      const { renderPdf } = await import('../../library/pdf');
      for await (const page of renderPdf(data)) {
        setProgress(`Rendering page ${page.index} of ${page.count}…`);
        const path = await save(page.png, page.index);
        add([path]);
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
  return <Modal onDismiss={() => { if (!busy) onClose(); }}><form className="presentation-editor" role="dialog" aria-modal="true" aria-label="Image presentation" onSubmit={e => { e.preventDefault(); setBusy(true); void onSave({ ...item, id: item?.id ?? newId(), title: title.trim(), content: { kind: 'presentation', mediaId: item?.content.kind === 'presentation' ? item.content.mediaId : undefined, slides: paths, notes: rows.some(r => r.note.trim()) ? rows.map(r => r.note) : undefined } }).catch(e => { setError(String(e)); setBusy(false); }); }}>
    <header className="surface-header"><div><input aria-label="Presentation title" value={title} onChange={e => setTitle(e.target.value)} autoFocus/></div><button type="button" className="icon-button" aria-label="Close presentation editor" disabled={busy} onClick={onClose}><Icon name="close"/></button></header>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="presentation-import">{isTauri() ? <><button type="button" className="primary-action" disabled={busy} onClick={() => void browse()}><Icon name="plus"/>Import image group</button><button type="button" disabled={busy} onClick={() => void choosePdf()}><Icon name="plus"/>Import PDF…</button></> : <><label className="primary-action">Import image group<input type="file" aria-label="Import presentation images" accept="image/*" multiple onChange={e => { const files = [...(e.target.files || [])]; void Promise.all(files.map(file => new Promise<string>((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(String(reader.result)); reader.onerror = reject; reader.readAsDataURL(file); }))).then(values => add(values)).catch(e => setError(String(e))); }}/></label><label>Import PDF<input type="file" aria-label="Import a PDF" accept="application/pdf" onChange={e => { const file = e.target.files?.[0]; if (file) void file.arrayBuffer().then(buffer => importPdf(file.name, new Uint8Array(buffer), png => new Promise<string>((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(String(reader.result)); reader.onerror = reject; reader.readAsDataURL(png); }))); }}/></label></>}
      <select aria-label="Add library image" value="" onChange={e => { if (e.target.value) add([e.target.value]); }}><option value="">Add an image from the library…</option>{images.filter(media => media.kind === 'image' && media.path).map(media => <option key={media.id} value={media.path}>{media.title}</option>)}</select><small>{progress || 'Import images or a PDF (each page becomes a slide), then drag them into order.'}</small>
    </div><div className="presentation-image-list">{paths.map((path, index) => <div key={`${index}-${path}`} className="presentation-image-row" draggable onDragStart={e => { drag.current = index; e.dataTransfer.setData('text/plain', String(index)); }} onDragEnd={() => { drag.current = null; }} onDragOver={e => e.preventDefault()} onDrop={e => { e.preventDefault(); if (drag.current !== null) move(drag.current, index); drag.current = null; }}><Icon name="grip"/><Thumbnail path={path}/><span>Slide {index + 1}<small>{path.startsWith('data:') ? 'Imported image' : path.split(/[\\/]/).pop()}</small><input className="presentation-note" aria-label={`Speaker notes for slide ${index + 1}`} placeholder="Speaker notes, shown on a stage layout with {notes}" draggable={false} value={rows[index].note} onChange={e => setNote(index, e.target.value)}/></span><button type="button" className="icon-button" aria-label={`Move slide ${index + 1} up`} disabled={!index} onClick={() => move(index, index - 1)}><Icon name="up"/></button><button type="button" className="icon-button" aria-label={`Move slide ${index + 1} down`} disabled={index === paths.length - 1} onClick={() => move(index, index + 1)}><Icon name="down"/></button><button type="button" className="icon-button" aria-label={`Remove slide ${index + 1}`} onClick={() => setRows(current => current.filter((_, i) => i !== index))}><Icon name="close"/></button></div>)}{!paths.length && <p className="empty-panel">Choose your images to start the presentation.</p>}</div>
    <footer><span>{paths.length} slides</span><button type="button" disabled={busy} onClick={onClose}>Cancel</button><button className="primary-action" disabled={busy || !paths.length || !title.trim()}>{busy ? 'Saving…' : 'Save presentation'}</button></footer>
  </form></Modal>;
}
