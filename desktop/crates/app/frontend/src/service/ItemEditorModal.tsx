import { useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEventHandler, type ReactNode } from 'react';
import { Icon } from '../ui/Icons';
import type { MediaFile, Passage, ServiceItem, Song } from '../api/models';
import { invoke } from '../api/tauri';
import ServiceItemEditor from './ServiceItemEditor';
import PresentationEditor from './PresentationEditor';
import './item-editor.css';

type Props = { item: ServiceItem; songs: Song[]; media: MediaFile[]; activeItemId?: string | null; isNew?: boolean; onSave: (item: ServiceItem) => Promise<void>; onClose: () => void };

const FOCUSABLE = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])';
const kindNames: Record<ServiceItem['content']['kind'], string> = { song: 'Song', text: 'Text', media: 'Media', presentation: 'Presentation', capture: 'Screen capture', scripture: 'Bible passage', header: 'Section' };

export function FocusTrap({ children, className, onKeyDown, onMouseDown }: { children: ReactNode; className?: string; onKeyDown?: (e: KeyboardEvent<HTMLDivElement>) => void; onMouseDown?: MouseEventHandler<HTMLDivElement> }) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    const root = box.current;
    if (root && !root.contains(document.activeElement)) (root.querySelector<HTMLElement>('[autofocus]') ?? root.querySelector<HTMLElement>(FOCUSABLE))?.focus({ preventScroll: true });
    return () => { if (previous?.isConnected) previous.focus({ preventScroll: true }); };
  }, []);
  return <div ref={box} className={className} onMouseDown={onMouseDown} onKeyDown={e => {
    onKeyDown?.(e);
    if (e.key !== 'Tab' || !box.current) return;
    const all = [...box.current.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(el => !el.closest('[inert]') && (el.offsetParent !== null || el === document.activeElement));
    const dialogs = [...box.current.querySelectorAll<HTMLElement>('[role=alertdialog]')];
    const scope = dialogs.length ? all.filter(el => dialogs.at(-1)!.contains(el)) : all;
    if (!scope.length) return;
    const first = scope[0], last = scope[scope.length - 1];
    if (e.shiftKey && (document.activeElement === first || !scope.includes(document.activeElement as HTMLElement))) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && (document.activeElement === last || !scope.includes(document.activeElement as HTMLElement))) { e.preventDefault(); first.focus(); }
  }}>{children}</div>;
}

function problem(item: ServiceItem) {
  const content = item.content;
  if (content.kind === 'text' && !content.steps.some(step => step.trim())) return 'Type the text for at least one slide.';
  if (content.kind === 'scripture' && !content.reference.trim()) return 'Type a Bible reference, like John 3:16.';
  if (content.kind === 'scripture' && !content.translation) return 'Choose a translation.';
  if (content.kind === 'presentation' && !content.slides.length) return 'Add at least one slide.';
  if (content.kind === 'presentation' && !item.title?.trim()) return 'Give the presentation a title.';
  if (content.kind === 'header' && !item.title?.trim()) return 'Give the section a name.';
  if (content.kind === 'media' && content.options.end_ms !== null && content.options.end_ms <= content.options.start_ms) return 'The end time must be after the start time.';
  return '';
}

const same = (a: ServiceItem, b: ServiceItem) => JSON.stringify(a) === JSON.stringify(b);

export default function ItemEditorModal({ item, songs, media, activeItemId, isNew, onSave, onClose }: Props) {
  const [draft, setDraft] = useState(item);
  const [slides, setSlides] = useState(false);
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
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 's') { e.preventDefault(); e.stopPropagation(); if (!discarding) void save(); return; }
    if (e.key !== 'Escape') return;
    e.stopPropagation();
    if (e.defaultPrevented) return;
    e.preventDefault();
    if (discarding) setDiscarding(false); else close();
  }

  if (slides && draft.content.kind === 'presentation') return <FocusTrap key="slides" onKeyDown={e => { if (e.key === 'Escape') e.stopPropagation(); }}>
    <PresentationEditor images={media} item={draft} onClose={() => setSlides(false)} onSave={async saved => { setDraft(saved); setError(''); setSlides(false); }}/>
  </FocusTrap>;

  return <FocusTrap key="item" className="modal-backdrop" onMouseDown={e => { if (e.target === e.currentTarget) close(); }} onKeyDown={keys}>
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
        <ServiceItemEditor key={item.id} item={draft} songs={songs} media={media} onChange={change => { setError(''); setDraft(change); }} onEditSlides={() => setSlides(true)}/>
      </div>
    </section>
    {discarding && <div className="modal-backdrop" onMouseDown={e => { if (e.target === e.currentTarget) setDiscarding(false); }}>
      <section className="compact-modal confirm-modal" role="alertdialog" aria-modal="true" aria-label="Discard changes">
        <p>Discard your changes to “{name}”? The service stays as it was.</p>
        <div className="modal-actions">
          <button autoFocus onClick={() => setDiscarding(false)}>Keep editing</button>
          <button className="primary-action" onClick={onClose}>Discard</button>
        </div>
      </section>
    </div>}
  </FocusTrap>;
}
