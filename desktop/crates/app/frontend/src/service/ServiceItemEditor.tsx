import { useEffect, useState, type ReactNode } from 'react';
import { Icon } from '../ui/Icons';
import { invoke } from '../api/tauri';
import { defaultCaptureOptions, defaultVideoOptions, type ItemContent, type MediaFile, type ServiceItem, type Song, type SongItem, type SongVersion, type VideoOptions } from '../api/models';
import { fromServiceDraft, serviceDraft, splitSlides, type SongDraft } from '../song/song';
import ScriptureEditor from './ScriptureEditor';
import SongWorkspace from '../song/SongWorkspace';
import { CaptureSettings } from './CaptureEditor';
import { MediaThumb } from '../library/Thumbs';
import { Background } from '../song/SlidePreview';

type Change = (item: ServiceItem) => ServiceItem;
type Props = { item: ServiceItem; songs: Song[]; media: MediaFile[]; onChange: (change: Change) => void; onEditSlides?: () => void };
type Loaded<T> = { id: string; value: T | null };

const edited = (item: ServiceItem) => item.content.kind === 'song' && (!!item.content.arrangement || item.title !== undefined || item.background !== undefined || item.content.key !== undefined);

export default function ServiceItemEditor({ item, songs, media, onChange, onEditSlides }: Props) {
  const content = item.content;
  const setTitle = (title: string) => onChange(i => ({ ...i, title }));
  const setContent = (change: (content: ItemContent) => ItemContent) => onChange(i => ({ ...i, content: change(i.content) }));
  const notes = <NotesField value={item.notes} onChange={value => onChange(i => ({ ...i, notes: value }))}/>;
  if (content.kind === 'song') return <SongSource item={item} song={content} songs={songs} media={media} onChange={onChange} notes={notes}/>;
  const titleField = <label className="item-field item-title">Title<input aria-label="Item title" value={item.title || ''} onChange={e => setTitle(e.target.value)}/></label>;
  if (content.kind === 'text') return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>Text</small></span></div>} kindLabel="Text" title={titleField}>
    <label className="item-field">Slides <small>A blank line starts a new slide</small><textarea className="item-editor-text" aria-label="Text slides" rows={8} defaultValue={content.steps.join('\n\n')} onChange={e => { const steps = splitSlides(e.target.value); setContent(c => c.kind === 'text' ? { ...c, steps } : c); }}/></label>
    {notes}
  </ItemLayout>;
  if (content.kind === 'capture') {
    const source = content.source;
    return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><Icon name="capture"/><small>{source?.name ?? 'Choose a source'}</small></span></div>} kindLabel="Screen capture" title={titleField}>
      {!source && <p className="field-hint">This capture was set up on another computer. Choose what to capture here.</p>}
      <div className="settings-fields item-capture"><CaptureSettings source={source ?? null} options={{ ...defaultCaptureOptions, ...content.options }}
        onSource={next => onChange(i => i.content.kind === 'capture' ? { ...i, title: !i.title || i.title === i.content.source?.name ? next.name : i.title, content: { ...i.content, source: next } } : i)}
        onOptions={options => setContent(c => c.kind === 'capture' ? { ...c, options } : c)}/></div>
      {notes}
    </ItemLayout>;
  }
  if (content.kind === 'presentation') {
    const paths = content.slides;
    const setPaths = (next: string[]) => setContent(c => c.kind === 'presentation' ? { ...c, slides: next } : c);
    return <ItemLayout preview={<div className="thumb"><Background path={paths[0] || ''} fit="contain"/></div>} kindLabel={`${paths.length} slides`} title={titleField}>
      <div className="item-field">Slides <small>Drag to reorder</small>
        {paths.length ? <SlideGrid paths={paths} onChange={setPaths}/> : <p className="field-hint">No slides yet.</p>}
      </div>
      {onEditSlides && <div><button onClick={onEditSlides}><Icon name="plus"/>Add slides from a PDF or images…</button></div>}
      {notes}
    </ItemLayout>;
  }
  if (content.kind === 'scripture') return <>
    <ScriptureEditor item={item} content={content} onTitle={setTitle} onContent={next => setContent(() => next)}/>
    <div className="item-layout item-notes-layout">{notes}</div>
  </>;
  if (content.kind === 'header') return <div className="item-layout section-editor">
    <label className="item-field item-title">Section name<input aria-label="Section name" value={item.title || ''} placeholder="Praise & Worship" onChange={e => setTitle(e.target.value)}/></label>
    <p className="field-hint">Groups the items below it, up to the next section. In the left column the section collapses as one, and cueing passes over its name.</p>
    {notes}
  </div>;
  return <MediaEditor content={content} media={media} title={titleField} notes={notes} onContent={setContent}/>;
}

function MediaEditor({ content, media, title, notes, onContent }: { content: Extract<ItemContent, { kind: 'media' }>; media: MediaFile[]; title: ReactNode; notes: ReactNode; onContent: (change: (content: ItemContent) => ItemContent) => void }) {
  const file = media.find(m => m.id === content.mediaId);
  const path = file?.path ?? '';
  if (!file) return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>Missing</small></span></div>} kindLabel="Media" title={title}><p className="field-hint">This file is no longer in the library.</p>{notes}</ItemLayout>;
  if (file.kind === 'image' || file.kind === 'presentation') return <ItemLayout preview={<MediaThumb kind="image" path={path}/>} kindLabel="Image" title={title}><p className="field-hint">Shown full screen on the projection, filled or fitted as set in Settings → Projection.</p>{notes}</ItemLayout>;
  const options = { ...defaultVideoOptions, ...content.options };
  const setOptions = (patch: Partial<VideoOptions>) => onContent(c => c.kind === 'media' ? { ...c, options: { ...defaultVideoOptions, ...c.options, ...patch } } : c);
  const seconds = (ms: number | null) => ms === null ? '' : String(Math.round(ms / 100) / 10);
  return <ItemLayout preview={<MediaThumb kind={file.kind} path={path}/>} kindLabel={file.kind === 'video' ? 'Video' : 'Audio'} title={title}>
    <div className="item-options">
      {file.kind === 'video' && <label className="setting-check"><input type="checkbox" checked={options.confidence} onChange={e => setOptions({ confidence: e.target.checked })}/>Show on the confidence screen <small>Muted</small></label>}
      <label className="setting-check"><input type="checkbox" checked={options.looping} onChange={e => setOptions({ looping: e.target.checked })}/>Loop <small>Repeat the clip until the next cue</small></label>
      <div className="item-option-row">
        <label>Start <span className="unit-input"><input type="number" min="0" step="0.1" inputMode="decimal" aria-label="Start, seconds" defaultValue={seconds(options.start_ms)} onChange={e => { const v = Number(e.target.value); if (Number.isFinite(v) && v >= 0) setOptions({ start_ms: Math.round(v * 1000) }); }}/>s</span></label>
        <label>End <span className="unit-input"><input type="number" min="0.1" step="0.1" inputMode="decimal" aria-label="End, seconds" placeholder="Full length" defaultValue={seconds(options.end_ms)} onChange={e => { const raw = e.target.value.trim(); const v = Number(raw); if (!raw) setOptions({ end_ms: null }); else if (Number.isFinite(v) && v > 0) setOptions({ end_ms: Math.round(v * 1000) }); }}/>s</span></label>
        <label>Speed <select aria-label="Speed" value={options.rate_percent} onChange={e => setOptions({ rate_percent: Number(e.target.value) })}>{[50, 75, 90, 100, 110, 125, 150, 200].map(v => <option key={v} value={v}>{v / 100}×</option>)}</select></label>
      </div>
      <label className="item-range">Volume <input type="range" min={0} max={100} value={options.volume} onChange={e => setOptions({ volume: Number(e.target.value) })}/><output>{options.volume}%</output></label>
    </div>
    {notes}
  </ItemLayout>;
}

export function NotesField({ value, onChange }: { value?: string; onChange: (value: string | undefined) => void }) {
  return <label className="item-field item-notes">Notes <small>For the team, never shown on the outputs</small>
    <textarea aria-label="Item notes" rows={3} value={value ?? ''} placeholder="Cues, who leads it, anything to remember" onChange={e => onChange(e.target.value || undefined)}/>
  </label>;
}

export function ItemLayout({ preview, kindLabel, title, children }: { preview: ReactNode; kindLabel: string; title: ReactNode; children: ReactNode }) {
  return <div className="item-layout" role="group" aria-label={kindLabel}>
    <div className="item-layout-top"><div className="item-preview">{preview}</div><div className="item-layout-head">{title}</div></div>
    {children}
  </div>;
}

function SongSource({ item, song, songs, media, onChange, notes }: { item: ServiceItem; song: SongItem; songs: Song[]; media: MediaFile[]; onChange: (change: Change) => void; notes: ReactNode }) {
  const listed = songs.find(s => s.id === song.songId);
  const [fetched, setFetched] = useState<Loaded<Song> | null>(null);
  const [pinned, setPinned] = useState<Loaded<SongVersion> | null>(null);
  const isListed = !!listed;
  useEffect(() => {
    if (isListed) return;
    let disposed = false;
    const id = song.songId;
    invoke<Song>('get_song', { id }).then(value => { if (!disposed) setFetched({ id, value }); }, () => { if (!disposed) setFetched({ id, value: null }); });
    return () => { disposed = true; };
  }, [isListed, song.songId]);
  const library = listed ?? (fetched?.id === song.songId ? fetched.value ?? undefined : undefined);
  const wanted = song.versionId && library && song.versionId !== library.current.id ? song.versionId : '';
  useEffect(() => {
    if (!wanted) return;
    let disposed = false;
    invoke<SongVersion>('get_song_version', { id: wanted }).then(value => { if (!disposed) setPinned({ id: wanted, value }); }, () => { if (!disposed) setPinned({ id: wanted, value: null }); });
    return () => { disposed = true; };
  }, [wanted]);
  if (!library) return <div className="item-layout"><p className="empty-panel">{fetched?.id === song.songId ? 'This song is no longer in the library.' : 'Loading this song…'}</p>{notes}</div>;
  const version = !wanted ? library.current : pinned?.id === wanted ? pinned.value : undefined;
  if (version === null) return <div className="item-layout"><p className="empty-panel">The version of this song kept by the service can't be loaded.</p>{notes}</div>;
  if (!version) return <div className="item-layout"><p className="empty-panel">Loading this song…</p></div>;
  return <SongItemEditor item={item} song={song} library={library} version={version} media={media} onChange={onChange} notes={notes}/>;
}

export function SongItemEditor({ item, song, library, version, media, onChange, notes }: { item: ServiceItem; song: SongItem; library: Song; version: SongVersion; media: MediaFile[]; onChange: (change: Change) => void; notes?: ReactNode }) {
  const draft: SongDraft = { ...serviceDraft(song, version), background: item.background ?? version.background };
  const title = item.title ?? library.title;
  const write = (next: SongDraft, nextTitle = title, key = song.key) => onChange(i => i.content.kind !== 'song' ? i : {
    ...i,
    title: nextTitle === library.title ? undefined : nextTitle,
    background: next.background === version.background ? undefined : next.background,
    content: { ...i.content, key, arrangement: fromServiceDraft(next, version) },
  });
  const revert = () => onChange(i => i.content.kind !== 'song' ? i : { ...i, title: undefined, background: undefined, content: { ...i.content, key: undefined, arrangement: undefined } });
  const notice = <>
    {song.versionId && <div className="edited-notice" role="status"><Icon name="edit"/><span>This service keeps version {version.number} of the song. Library changes don't reach it.</span></div>}
    {library.archived && <div className="edited-notice" role="status"><Icon name="edit"/><span>This song is archived in the library. The service still shows it.</span></div>}
    {edited(item) && <div className="edited-notice" role="status"><Icon name="edit"/><span>Edited for this service. The library song is unchanged.</span><button onClick={revert}>Use library version</button></div>}
  </>;
  const details = <>
    <label className="song-field">Key for this service<input aria-label="Key for this service" placeholder={library.key ?? 'Library key'} value={song.key ?? ''} onChange={e => write(draft, title, e.target.value.trim() || undefined)}/></label>
    {notes}
  </>;
  return <SongWorkspace title={title} onTitle={next => write(draft, next)} song={draft} onSong={next => write(next)} backgrounds={media} notice={notice} details={details}/>;
}

export function SlideGrid({ paths, onChange }: { paths: string[]; onChange: (paths: string[]) => void }) {
  const [dragged, setDragged] = useState<number | null>(null);
  return <div className="slide-grid">{paths.map((path, index) => <div key={`${index}-${path}`} className={`slide-grid-item ${dragged === index ? 'is-dragging' : ''}`} draggable
    onDragStart={() => setDragged(index)} onDragEnd={() => setDragged(null)} onDragOver={e => e.preventDefault()}
    onDrop={e => { e.preventDefault(); if (dragged === null || dragged === index) return; const next = [...paths]; const [moved] = next.splice(dragged, 1); next.splice(index, 0, moved); onChange(next); setDragged(null); }}>
    <div className="thumb"><Background path={path} fit="contain"/><span className="thumb-badge">{index + 1}</span></div>
    <button className="slide-grid-remove icon-button" aria-label={`Remove slide ${index + 1}`} disabled={paths.length < 2} onClick={() => onChange(paths.filter((_, i) => i !== index))}><Icon name="close"/></button>
  </div>)}</div>;
}
