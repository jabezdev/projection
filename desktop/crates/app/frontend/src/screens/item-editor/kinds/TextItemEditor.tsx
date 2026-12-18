import { useState, type ReactNode } from 'react';
import { splitSlides } from '../../../song/song';
import { Icon } from '../../../ui/Icons';
import { importDocumentText } from '../../../api/presentations';
import { ItemLayout } from '../ItemLayout';
import type { ContentChange, ContentOf } from './types';

type Props = { content: ContentOf<'text'>; title: ReactNode; notes: ReactNode; hasNotes: boolean; onContent: ContentChange; onNotes: (notes: string) => void };

export default function TextItemEditor({ content, title, notes, hasNotes, onContent, onNotes }: Props) {
  const [version, setVersion] = useState(0);
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState(false);
  async function importText() {
    setBusy(true); setMessage('');
    try {
      const document = await importDocumentText();
      if (!document) return;
      onContent(c => c.kind === 'text' ? { ...c, steps: document.steps } : c);
      if (document.notes && !hasNotes) onNotes(document.notes);
      setVersion(v => v + 1);
      setMessage(`${document.steps.length} slides from ${document.title}${document.left_out ? `, ${document.left_out} without words left out` : ''}.`);
    } catch (e) { setMessage(String(e instanceof Error ? e.message : e)); }
    finally { setBusy(false); }
  }
  return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>Text</small></span></div>} kindLabel="Text" title={title}>
    <label className="item-field">Slides <small>A blank line starts a new slide</small><textarea key={version} className="item-editor-text" aria-label="Text slides" rows={8} defaultValue={content.steps.join('\n\n')} onChange={e => { const steps = splitSlides(e.target.value); onContent(c => c.kind === 'text' ? { ...c, steps } : c); }}/></label>
    <div className="text-import"><button type="button" disabled={busy} onClick={() => void importText()}><Icon name="import"/>{busy ? 'Reading…' : 'Fill from a PowerPoint or Word file…'}</button>{message && <small role="status">{message}</small>}</div>
    {notes}
  </ItemLayout>;
}
