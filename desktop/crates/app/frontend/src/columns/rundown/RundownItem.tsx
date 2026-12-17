import { memo, useId, useState, type CSSProperties, type KeyboardEvent } from 'react';
import type { MediaFile, ServiceItem, SessionItem } from '../../api/models';
import { Icon, type IconName } from '../../ui/Icons';
import { ItemThumb } from '../../library/Thumbs';
import { Background } from '../../song/SlidePreview';
import { occurrences, sectionCode, sectionColor, sectionLabel } from '../../song/song';
import { itemSummary, type cueStatus } from './rundown';
import { clockText, type Slot } from '../../service/timing';
import RunTools from './RunTools';
import ItemArt from './ItemArt';
import { useMusicOn } from '../../api/musicContext';
import { dragPropsFor, type RunHandlers } from './runHandlers';

type Props = {
  item: SessionItem; source?: ServiceItem; media: MediaFile[]; active: boolean; busy: boolean; status: ReturnType<typeof cueStatus>;
  step?: number | null; selected: number | null; dragging: boolean; dropClass: string; earlier: boolean; later: boolean; handlers: RunHandlers;
  slot?: Slot; shown?: boolean; leftOff?: boolean;
};

const dots = (count: number) => count > 1 ? <span className="part-key-dots" aria-hidden="true">{'•'.repeat(Math.min(count, 4))}</span> : null;

export default memo(function RundownItem({ item, source, media, active, busy, status, step, selected, dragging, dropClass, earlier, later, handlers, slot, shown, leftOff }: Props) {
  const [expanded, setExpanded] = useState(true);
  const detailId = useId();
  const kind = item.kind;
  const title = item.title || 'Untitled item';
  const canExpand = kind.kind === 'text' || kind.kind === 'presentation';
  const icon: IconName = source?.content.kind === 'scripture' ? 'bible' : item.song ? 'audio' : kind.kind === 'capture' ? 'capture' : kind.kind === 'audio' ? 'audio' : 'text';
  const thumbnail = kind.kind === 'image' || kind.kind === 'video' || kind.kind === 'presentation';
  const parts = expanded && kind.kind === 'text' ? occurrences(item) : [];
  const dragProps = dragPropsFor(item.id, busy, handlers);
  const music = useMusicOn(item.id);
  const within = (index: number | null | undefined, start: number, length = 1) => index != null && index >= start && index < start + length;
  const keyProps = (index: number) => ({
    onClick: () => handlers.select(item.id, index),
    onDoubleClick: () => handlers.cue(item, index),
    onKeyDown: (event: KeyboardEvent) => { if (event.key === 'Enter') { event.preventDefault(); handlers.cue(item, index); } },
  });
  const keyClass = (base: string, start: number, length?: number) => `${base}${active && within(step, start, length) ? ' is-active' : ''}${within(selected, start, length) ? ' is-selected' : ''}`;

  return <article className={`run-item${active ? ` is-current is-${status.tone}` : ''}${selected !== null ? ' is-selected' : ''}${shown ? ' is-shown' : ''}${dragging ? ' is-dragging' : ''}${dropClass}`} data-rundown-item={item.id} aria-current={active ? 'step' : undefined}
    onDragOver={dragProps.onDragOver} onDrop={dragProps.onDrop}>
    <div className="run-item-head">
      <div className="run-position"><button className="icon-button run-grip" aria-label={`Reorder ${title}`} title="Drag to reorder" {...dragProps}><Icon name="grip"/></button></div>
      {kind.kind === 'text' && <ItemArt item={item} source={source} media={media} icon={icon} onPick={background => handlers.setBackground(item.id, background)}/>}
      <button className="run-item-cue" aria-label={`Open ${title}`} aria-pressed={selected !== null} title="Click to edit, double-click to show" {...keyProps(0)}>
        {kind.kind !== 'text' && <span className={`run-art${thumbnail ? ' has-thumbnail' : ''}`}>{thumbnail ? <ItemThumb item={item}/> : <Icon name={icon}/>}</span>}
        <span className="run-item-copy"><strong>{title}</strong><small className="meta-list">{slot && <span className={`run-time${slot.overlapS ? ' is-late' : ''}`} title={slot.overlapS ? `Starts ${Math.max(1, Math.round(slot.overlapS / 60))} min before the item above is planned to end` : slot.estimated ? 'Estimated start' : 'Planned start'}>{slot.estimated ? '~' : ''}{clockText(slot.startMs)}</span>}{itemSummary(item, source).map(part => <span key={part}>{part}</span>)}</small></span>
      </button>
      <div className="run-item-controls">
        {active && status.tone !== 'cued' && <span className={`run-state is-${status.tone}`} title={status.description} role="status">{status.label}</span>}
        {leftOff && !active && <button className="run-state is-left-off" title="This is where the service left off. Click to go back to it." onClick={() => handlers.cue(item, 0)}>Left off</button>}
        {music && <span className="run-state is-music" title="Playing on the music layer, under whatever is on screen" role="status">Music</span>}
        <span className="run-row-actions">
          <RunTools id={item.id} title={item.title} song={!!item.song} busy={busy} earlier={earlier} later={later} handlers={handlers}/>
          {canExpand && <button className="icon-button run-expand" aria-label={`${expanded ? 'Hide' : 'Show'} ${item.song ? 'parts' : 'slides'} for ${title}`} aria-expanded={expanded} aria-controls={expanded ? detailId : undefined}
            title={expanded ? 'Collapse item' : 'Expand item'} onClick={() => setExpanded(!expanded)}><Icon name="chevron"/></button>}
        </span>
      </div>
    </div>
    {canExpand && expanded && <div className="run-item-details" id={detailId}>
      {kind.kind === 'text' && !item.song && !kind.data.captions?.length ? <div className="part-keys" aria-label={`${title} slides`}>{kind.data.steps.map((text, index) =>
        <button key={index} className={keyClass('part-key is-plain', index)} aria-pressed={within(selected, index)} aria-label={`Slide ${index + 1} of ${title}`} title={text.split('\n')[0] || 'Blank slide'} {...keyProps(index)}>{index + 1}</button>)}</div>
        : kind.kind === 'text' && <div className="part-keys" aria-label={`${title} parts`}>{parts.map(({ key, section, lines, start }, occurrence) =>
          <button key={key} className={keyClass('part-key', start, lines.length)} style={{ '--part-color': sectionColor(section) } as CSSProperties} aria-pressed={within(selected, start, lines.length)} disabled={!lines.length}
            aria-label={`${sectionCode(section)}, ${title}, occurrence ${occurrence + 1}`} title={`${sectionLabel(section)}: click to edit, double-click to show`} {...keyProps(start)}>{sectionCode(section)}{dots(lines.length)}</button>)}</div>}
      {kind.kind === 'presentation' && <div className="slide-keys">{(kind.data.slides ?? [kind.data.path]).map((path, index) => <button key={`${index}-${path}`} className={keyClass('slide-key', index)} aria-pressed={within(selected, index)} aria-label={`Slide ${index + 1} of ${title}`} title="Click to select, double-click to show" {...keyProps(index)}>
        <span className="thumb"><Background path={path} fit="contain" small/></span><span className="slide-key-number tabular">{index + 1}</span>
      </button>)}</div>}
    </div>}
  </article>;
});
