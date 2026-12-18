import type { ReactNode } from 'react';
import type { Widget } from '../../../api/models';
import { newWidget, widgetSteps, widgetTypes, type WidgetType } from '../../../service/widgets';
import { ItemLayout } from '../ItemLayout';
import QuizQuestions from './QuizQuestions';
import type { ContentChange, ContentOf } from './types';

type Props = { content: ContentOf<'widget'>; title: ReactNode; notes: ReactNode; onContent: ContentChange };

const online = 'PALTO fetches this in the background and shows the last good update. The service never waits for the network.';

export default function WidgetEditor({ content, title, notes, onContent }: Props) {
  const widget = content.widget;
  const set = (next: Widget) => onContent(c => c.kind === 'widget' ? { ...c, widget: next } : c);
  const preview = widgetSteps(widget)[0] ?? '';
  return <ItemLayout preview={<div className="thumb"><span className="thumb-tile widget-preview"><small>{preview.split('\n')[0]}</small></span></div>} kindLabel="Widget" title={title}>
    <label className="item-field">Kind
      <select aria-label="Widget kind" value={widget.type} onChange={e => set(newWidget(e.target.value as WidgetType))}>{widgetTypes.map(([type, label]) => <option key={type} value={type}>{label}</option>)}</select>
    </label>
    {widget.type === 'quiz' && <QuizQuestions questions={widget.questions} onChange={questions => set({ ...widget, questions })}/>}
    {widget.type === 'feed' && <>
      <label className="item-field">Feed address <small>An RSS or Atom link</small><input aria-label="Feed address" value={widget.url} placeholder="https://example.org/feed.xml" onChange={e => set({ ...widget, url: e.target.value })}/></label>
      <label className="item-field">Headlines <small>One slide each</small><input type="number" aria-label="Headlines" min={1} max={20} value={widget.count ?? 5} onChange={e => set({ ...widget, count: Math.min(20, Math.max(1, Number(e.target.value) || 5)) })}/></label>
      <p className="field-hint">{online}</p>
    </>}
    {widget.type === 'weather' && <>
      <label className="item-field">Place <small>A town or city</small><input aria-label="Place" value={widget.place} placeholder="Cebu City" onChange={e => set({ ...widget, place: e.target.value })}/></label>
      <label className="item-field">Days ahead <small>After the slide for now</small><input type="number" aria-label="Days ahead" min={1} max={5} value={widget.days ?? 3} onChange={e => set({ ...widget, days: Math.min(5, Math.max(1, Number(e.target.value) || 3)) })}/></label>
      <label className="widget-check"><input type="checkbox" checked={!!widget.fahrenheit} onChange={e => set({ ...widget, fahrenheit: e.target.checked })}/>Show degrees Fahrenheit</label>
      <p className="field-hint">{online} Weather comes from Open-Meteo.</p>
    </>}
    {widget.type === 'giving' && <>
      <label className="item-field">Heading<input aria-label="Giving heading" value={widget.label} onChange={e => set({ ...widget, label: e.target.value })}/></label>
      <label className="item-field">Link <small>Shown on the slide as typed, without https://</small><input aria-label="Giving link" value={widget.url} placeholder="https://example.org/give" onChange={e => set({ ...widget, url: e.target.value })}/></label>
      <label className="item-field">Note<input aria-label="Giving note" value={widget.note ?? ''} placeholder="Optional, such as: or scan the code on the screen" onChange={e => set({ ...widget, note: e.target.value || undefined })}/></label>
    </>}
    {notes}
  </ItemLayout>;
}
