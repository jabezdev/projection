import { useRef, useState, type KeyboardEvent } from 'react';
import { Icon } from '../../ui/Icons';
import type { MediaFile, Passage, ServiceItem, Song } from '../../api/models';
import type { Layout } from '../../api/layout';
import { invoke } from '../../api/tauri';
import ServiceItemEditor from './ServiceItemEditor';
import PresentationEditor from '../presentation/PresentationEditor';
import Modal from '../../ui/modal/Modal';
import AlertDialog from '../../ui/modal/AlertDialog';
import LayoutEditor from '../layout-editor/LayoutEditor';
import StarterPicker from '../layout-editor/StarterPicker';


type Props = { item: ServiceItem; songs: Song[]; media: MediaFile[]; activeItemId?: string | null; isNew?: boolean; onSave: (item: ServiceItem) => Promise<void>; onClose: () => void };

const kindNames: Record<ServiceItem['content']['kind'], string> = { song: 'Song', text: 'Text', media: 'Media', presentation: 'Presentation', capture: 'Screen capture', scripture: 'Bible passage', header: 'Section' };

function problem(item: ServiceItem) {
  const content = item.content;
  if (content.kind === 'text' && content.layout && !content.layout.elements.length) return 'The slide design is empty. Add a box to it, or use the standard look.';
  if (content.kind === 'text' && !content.layout && !content.steps.some(step => step.trim())) return 'Type the text for at least one slide.';
  if (content.kind === 'scripture' && !content.reference.trim()) return 'Type a Bible reference, like John 3:16.';
  if (content.kind === 'scripture' && !content.translation) return 'Choose a translation.';
  if (content.kind === 'presentation' && !content.slides.length) return 'Add at least one slide.';
  if (content.kind === 'presentation' && !item.title?.trim()) return 'Give the presentation a title.';
  if (content.kind === 'header' && !item.title?.trim()) return 'Give the section a name.';
  if (content.kind === 'media' && content.options.end_ms !== null && content.options.end_ms <= content.options.start_ms) return 'The end time must be after the start time.';
  return '';
}

const same = (a: ServiceItem, b: ServiceItem) => JSON.stringify(a) === JSON.stringify(b);

export default function ItemEditorScreen({ item, songs, media, activeItemId, isNew, onSave, onClose }: Props) {
  const [draft, setDraft] = useState(item);
  const [slides, setSlides] = useState(false);
  const [design, setDesign] = useState<'pick' | 'edit' | null>(null);
  const [discarding, setDiscarding] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const dialog = useRef<HTMLElement>(null);
  const dirty = !same(draft, item);
  const live = activeItemId === item.id;
  const content = draft.content;
  const song = content.kind === 'song';
  const name = draft.title?.trim() || (content.kind === 'song' ? songs.find(s => s.id === content.songId)?.title : '') || kindNames[content.kind];

  async function save() {
    if (busy) return;
    const invalid = dialog.current?.querySelector<HTMLInputElement>('input:invalid');
    if (invalid) { invalid.reportValidity(); invalid.focus(); return; }
    const next = { ...draft, title: draft.title !== undefined && draft.content.kind !== 'song' ? draft.title.trim() || undefined : draft.title, notes: draft.notes?.trim() ? draft.notes : undefined };
    if (!dirty && !isNew) { onClose(); return; }
    if (next.content.kind === 'text' && next.content.layout && !next.content.steps.length) next.content = { ...next.content, steps: [''] };
    const issue = problem(next);
    if (issue) { setError(issue); return; }
    setBusy(true); setError('');
    try {
      if (next.content.kind === 'scripture') {
        const { reference, translation, parallel } = next.content;
        const passage = await invoke<Passage>('bible_passage', { reference, translation, parallel: parallel || null });
        if (!passage.slides.length) throw new Error(passage.warning || 'No verses were found. Check the reference and translation.');
      }
      await onSave(next);
    }
    catch (e) { setError(String(e)); setBusy(false); }
  }
  function close() {
    if (busy) return;
    if (dirty) setDiscarding(true); else onClose();
  }
  function keys(e: KeyboardEvent<HTMLDivElement>) {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 's') { e.preventDefault(); e.stopPropagation(); if (!discarding) void save(); }
  }

  const setLayout = (layout: Layout | undefined) => setDraft(d => d.content.kind === 'text' ? { ...d, content: { ...d.content, layout } } : d);
  if (design === 'pick' && content.kind === 'text') return <StarterPicker key="starters" kind="slide" heading="Design this slide" onClose={() => setDesign(null)} onPick={layout => { setLayout(layout); setDesign('edit'); }}/>;
  if (design === 'edit' && content.kind === 'text' && content.layout) return <LayoutEditor key="layout" heading="Slide design" layout={content.layout} images={media.filter(m => m.kind === 'image')} steps={content.steps.length}
    onClose={() => setDesign(null)} onSave={layout => { setLayout(layout); setError(''); }}/>;
  if (slides && draft.content.kind === 'presentation') return <PresentationEditor key="slides" images={media} item={draft} onClose={() => setSlides(false)} onSave={async saved => { setDraft(saved); setError(''); setSlides(false); }}/>;

  return <Modal key="item" onDismiss={close} onKeyDown={keys}>
    <section ref={dialog} className={`item-editor-modal ${song ? 'is-song' : ''}`} role="dialog" aria-modal="true" aria-label={`Edit ${name} for this service`} aria-busy={busy}>
      <header className="item-editor-bar">
        <span className="item-editor-name">{name}</span>
        {dirty && <span className="item-editor-dirty">Unsaved changes</span>}
        <button disabled={busy} onClick={close}>Cancel</button>
        <button className="primary-action" disabled={busy} onClick={() => void save()}>{busy ? 'Saving…' : isNew ? 'Add to service' : 'Save'}</button>
      </header>
      {live && <div className="edited-notice item-editor-live" role="status"><Icon name="edit"/><span>This item is on the output now. Saving updates what's showing.</span></div>}
      {error && <p className="ui-error" role="alert">{error}</p>}
      <div className="item-editor-body" inert={busy || discarding}>
        <ServiceItemEditor key={item.id} item={draft} songs={songs} media={media} onChange={change => { setError(''); setDraft(change); }} onEditSlides={() => setSlides(true)} onDesign={() => setDesign(content.kind === 'text' && content.layout ? 'edit' : 'pick')}/>
      </div>
    </section>
    {discarding && <AlertDialog label="Discard changes" message={<>Discard your changes to “{name}”? The service stays as it was.</>} onDismiss={() => setDiscarding(false)}>
      <button autoFocus onClick={() => setDiscarding(false)}>Keep editing</button>
      <button className="primary-action" onClick={onClose}>Discard</button>
    </AlertDialog>}
  </Modal>;
}
