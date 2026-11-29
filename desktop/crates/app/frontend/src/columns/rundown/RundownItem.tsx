import { memo, useId, useState, type CSSProperties } from 'react';
import type { ServiceItem, SessionItem } from '../../api/models';
import { Icon, type IconName } from '../../ui/Icons';
import { ItemThumb } from '../../library/Thumbs';
import { Background } from '../../song/SlidePreview';
import { occurrences, sectionCode, sectionColor, sectionLabel } from '../../song/song';
import { itemSummary, type cueStatus } from './rundown';
import RunTools from './RunTools';
import { dragPropsFor, type RunHandlers } from './runHandlers';

type Props = {
  item: SessionItem; source?: ServiceItem; number: number; active: boolean; next: boolean; busy: boolean; status: ReturnType<typeof cueStatus>;
  step?: number | null; dragging: boolean; dropClass: string; earlier: boolean; later: boolean; handlers: RunHandlers;
};

export default memo(function RundownItem({ item, source, number, active, next, busy, status, step, dragging, dropClass, earlier, later, handlers }: Props) {
  const [details, setDetails] = useState({ active, open: active });
  if (details.active !== active) setDetails({ active, open: active });
  const detailId = useId();
  const kind = item.kind;
  const title = item.title?.replaceAll(' · ', ' / ') || 'Untitled item';
  const canExpand = kind.kind === 'text' || kind.kind === 'presentation';
  const icon: IconName = source?.content.kind === 'scripture' ? 'bible' : item.song ? 'audio' : kind.kind === 'capture' ? 'capture' : kind.kind === 'audio' ? 'audio' : 'text';
  const thumbnail = kind.kind === 'image' || kind.kind === 'video' || kind.kind === 'presentation';
  const parts = details.open && kind.kind === 'text' ? occurrences(item) : [];
  const dragProps = dragPropsFor(item.id, busy, handlers);
  const onCue = (index = 0) => handlers.cue(item, index);

  return <article className={`run-item${active ? ` is-current is-${status.tone}` : ''}${next && !active ? ' is-next' : ''}${dragging ? ' is-dragging' : ''}${dropClass}`} data-rundown-item={item.id} aria-current={active ? 'step' : undefined}
    onDragOver={dragProps.onDragOver} onDrop={dragProps.onDrop}>
    <div className="run-item-head" data-current-anchor={active || undefined}>
      <div className="run-position"><span>{String(number).padStart(2, '0')}</span><button className="icon-button run-grip" aria-label={`Reorder ${title}`} title="Drag to reorder" {...dragProps}><Icon name="grip"/></button></div>
      <button className="run-item-cue" aria-label={`Cue ${title}`} title={`Click to cue ${title}`} onClick={() => onCue(0)}>
        <span className={`run-art${thumbnail ? ' has-thumbnail' : ''}`}>{thumbnail ? <ItemThumb item={item}/> : <Icon name={icon}/>}</span>
        <span className="run-item-copy"><strong>{title}</strong><small>{itemSummary(item, source).map(detail => <span key={detail}>{detail}</span>)}</small></span>
      </button>
      <div className="run-item-controls">
        {active ? <span className={`run-state is-${status.tone}`} title={status.description} role="status">{status.label}</span>
          : next && <span className="run-state is-next">Next</span>}
        <span className="run-row-actions">
          <button className="icon-button run-edit" aria-label={`Edit ${title}`} title="Edit for this service" disabled={busy} onClick={() => handlers.edit(item.id)}><Icon name="edit"/></button>
          {canExpand && <button className="icon-button run-expand" aria-label={`${details.open ? 'Hide' : 'Show'} ${item.song ? 'parts' : 'slides'} for ${title}`} aria-expanded={details.open} aria-controls={details.open ? detailId : undefined}
            title={details.open ? 'Collapse item' : 'Expand item without cueing'} onClick={() => setDetails({ active, open: !details.open })}><Icon name="chevron"/></button>}
          <RunTools id={item.id} title={item.title} busy={busy} earlier={earlier} later={later} handlers={handlers}/>
        </span>
      </div>
    </div>
    {canExpand && details.open && <div className="run-item-details" id={detailId}>
      {kind.kind === 'text' && !item.song && !kind.data.captions?.length ? <div className="run-text-slides">{kind.data.steps.map((text, index) => <button key={index} className={active && step === index ? 'is-active' : ''} aria-pressed={active && step === index} aria-label={`Cue slide ${index + 1} of ${title}`} onClick={() => onCue(index)}><b>{index + 1}</b><span>{text.split('\n')[0] || 'Blank slide'}</span></button>)}</div>
        : kind.kind === 'text' && <div className="part-keys" aria-label={`${title} parts`}>{parts.map(({ key, section, lines, start }, occurrence) => {
        const on = active && step != null && step >= start && step < start + lines.length;
        return <button key={key} className={`part-key${on ? ' is-active' : ''}`} style={{ '--part-color': sectionColor(section) } as CSSProperties} aria-pressed={on} disabled={!lines.length}
          aria-label={`Cue ${sectionCode(section)}, ${title}, occurrence ${occurrence + 1}`} onClick={() => onCue(start)}
          onContextMenu={event => { if (!item.song) return; event.preventDefault(); handlers.editPart({ itemId: item.id, occurrence, label: `${title}: ${sectionLabel(section)}`, lyrics: section.lyrics }); }}
          title={`${sectionLabel(section)}${item.song ? '. Right-click to edit words' : ''}`}>{sectionCode(section)}</button>;
      })}</div>}
      {kind.kind === 'presentation' && <div className="slide-keys">{(kind.data.slides ?? [kind.data.path]).map((path, index) => <button key={`${index}-${path}`} className={`slide-key${active && step === index ? ' is-active' : ''}`} aria-pressed={active && step === index} aria-label={`Cue slide ${index + 1} of ${title}`} onClick={() => onCue(index)}>
        <span className="thumb"><Background path={path} fit="contain"/></span><span className="slide-key-number tabular">{index + 1}</span>
      </button>)}</div>}
    </div>}
  </article>;
});
