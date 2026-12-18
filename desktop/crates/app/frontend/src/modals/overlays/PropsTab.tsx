import { useState } from 'react';
import { invoke } from '../../api/tauri';
import type { MediaFile } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import type { OutputDef } from '../../output/outputs';
import type { OverlayAnchor, OverlaysConfig, PropDef, PropKind } from '../../output/overlays';
import TargetPicker from './TargetPicker';

type Props = {
  config: OverlaysConfig;
  program: ProgramState | null;
  outputs: OutputDef[];
  media: MediaFile[];
  onSaveConfig: (next: OverlaysConfig) => Promise<void>;
  onError: (message: string) => void;
};

const ANCHORS: [OverlayAnchor, string][] = [
  ['top_left', 'Top left'], ['top_center', 'Top center'], ['top_right', 'Top right'],
  ['center', 'Center'],
  ['bottom_left', 'Bottom left'], ['bottom_center', 'Bottom center'], ['bottom_right', 'Bottom right'],
];

function propSummary(kind: PropKind): string {
  switch (kind.kind) {
    case 'logo_badge': return `Logo bug (${kind.scale_pct}%)`;
    case 'clock': return kind.format_24h ? '24h clock' : '12h clock';
    case 'countdown': return kind.label || 'Stage countdown';
    case 'text_banner': return kind.text || 'Text banner';
    case 'ticker': return kind.text || 'Scrolling ticker';
    case 'image': return `Image (${kind.scale_pct}%)`;
  }
}

function defaultContent(kind: PropKind['kind']): PropKind {
  switch (kind) {
    case 'logo_badge': return { kind: 'logo_badge', path: '', scale_pct: 12, opacity: 80 };
    case 'clock': return { kind: 'clock', format_24h: false, show_seconds: false, label: '' };
    case 'countdown': return { kind: 'countdown', label: 'Starting in' };
    case 'text_banner': return { kind: 'text_banner', text: 'Welcome', subtext: '' };
    case 'ticker': return { kind: 'ticker', text: 'Welcome to church today', speed: 110 };
    case 'image': return { kind: 'image', path: '', scale_pct: 24, opacity: 90 };
  }
}

export default function PropsTab({ config, program, outputs, media, onSaveConfig, onError }: Props) {
  const [editingId, setEditingId] = useState<string>(config.props[0]?.id ?? '');
  const activeIds = new Set((program?.active_props ?? []).map(p => p.prop_id));
  const editing = config.props.find(p => p.id === editingId) ?? null;
  const images = media.filter(m => m.kind === 'image' && m.path);

  async function updateProp(updated: PropDef) {
    try {
      await onSaveConfig({ ...config, props: config.props.map(p => p.id === updated.id ? updated : p) });
    } catch (e) { onError(String(e)); }
  }

  async function addProp() {
    const created: PropDef = {
      id: `prop-${Date.now()}`,
      name: `Overlay ${config.props.length + 1}`,
      content: { kind: 'text_banner', text: 'Welcome', subtext: '' },
      anchor: 'bottom_left',
      marginX: 3,
      marginY: 4,
      style: { background: '#121316', backgroundOpacity: 84, color: '#ffffff', accent: '#f4b942', fontSizePct: 2.6 },
      locked: false,
      targets: { mode: 'audience_only' },
    };
    try {
      await onSaveConfig({ ...config, props: [...config.props, created] });
      setEditingId(created.id);
    } catch (e) { onError(String(e)); }
  }

  async function removeProp(id: string) {
    try {
      if (activeIds.has(id)) await invoke('toggle_prop', { propId: id });
      const next = config.props.filter(p => p.id !== id);
      await onSaveConfig({ ...config, props: next });
      setEditingId(next[0]?.id ?? '');
    } catch (e) { onError(String(e)); }
  }

  return <div className="overlays-body">
    <div className="overlays-pane">
      <div className="overlays-section-head">
        <h3>Persistent overlays ({activeIds.size} active)</h3>
        <div className="overlays-actions">
          <button type="button" className="overlays-btn" onClick={() => void addProp()}>+ New prop</button>
          <button type="button" className="overlays-btn" disabled={activeIds.size === 0} onClick={() => void invoke('clear_props', { includeLocked: false }).catch(e => onError(String(e)))}>Clear unlocked</button>
          <button type="button" className="overlays-btn is-danger" disabled={activeIds.size === 0} onClick={() => void invoke('clear_props', { includeLocked: true }).catch(e => onError(String(e)))}>Clear all</button>
        </div>
      </div>

      <div className="overlays-prop-grid">
        {config.props.map(prop => {
          const live = activeIds.has(prop.id);
          return <div key={prop.id} className={`overlays-prop-tile${live ? ' is-live' : ''}${editingId === prop.id ? ' is-editing' : ''}`}>
            <div className="overlays-prop-head">
              <strong>{prop.name}</strong>
              {live && <span className="overlays-tag is-live">Live</span>}
              {!live && prop.locked && <span className="overlays-tag is-lock">Lock</span>}
            </div>
            <span className="overlays-prop-desc">{propSummary(prop.content)}</span>
            <div className="overlays-prop-foot">
              <button type="button" className={live ? 'overlays-primary' : 'overlays-btn'} onClick={() => void invoke('toggle_prop', { propId: prop.id }).catch(e => onError(String(e)))}>
                {live ? 'Hide' : 'Show'}
              </button>
              <button type="button" className="overlays-btn" onClick={() => setEditingId(prop.id)}>Edit</button>
            </div>
          </div>;
        })}
      </div>
      <p className="overlays-live-meta">Locked props survive Clear (F1) and Clear Overlays (F9). Black (B) always hides all layers.</p>
    </div>

    <div className="overlays-pane">
      {editing ? <>
        <div className="overlays-section-head">
          <h3>Edit prop</h3>
          <button type="button" className="overlays-btn is-danger" onClick={() => void removeProp(editing.id)}>Delete</button>
        </div>
        <div className="overlays-row">
          <label>Name<input value={editing.name} onChange={e => void updateProp({ ...editing, name: e.target.value })}/></label>
          <label>Type
            <select value={editing.content.kind} onChange={e => void updateProp({ ...editing, content: defaultContent(e.target.value as PropKind['kind']) })}>
              <option value="text_banner">Text banner / strap</option>
              <option value="logo_badge">Logo watermark / bug</option>
              <option value="clock">Live wall clock</option>
              <option value="countdown">Stage countdown mirror</option>
              <option value="ticker">Persistent ticker</option>
              <option value="image">Image overlay</option>
            </select>
          </label>
        </div>

        {editing.content.kind === 'text_banner' && <>
          <label>Main line<input value={editing.content.text} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'text_banner' }>, text: e.target.value } })}/></label>
          <label>Secondary line (optional)<input value={editing.content.subtext} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'text_banner' }>, subtext: e.target.value } })}/></label>
        </>}
        {editing.content.kind === 'ticker' && <div className="overlays-row">
          <label>Ticker text<input value={editing.content.text} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'ticker' }>, text: e.target.value } })}/></label>
          <label>Speed (px/s)<input type="number" min={40} max={400} value={editing.content.speed} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'ticker' }>, speed: Number(e.target.value) || 110 } })}/></label>
        </div>}
        {editing.content.kind === 'clock' && <>
          <label>Prefix label (optional)<input value={editing.content.label} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'clock' }>, label: e.target.value } })}/></label>
          <div className="overlays-actions">
            <label className="setting-check"><input type="checkbox" checked={editing.content.format_24h} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'clock' }>, format_24h: e.target.checked } })}/>24-hour clock</label>
            <label className="setting-check"><input type="checkbox" checked={editing.content.show_seconds} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'clock' }>, show_seconds: e.target.checked } })}/>Show seconds</label>
          </div>
        </>}
        {editing.content.kind === 'countdown' && <label>Label<input value={editing.content.label} onChange={e => void updateProp({ ...editing, content: { kind: 'countdown', label: e.target.value } })}/></label>}
        {(editing.content.kind === 'logo_badge' || editing.content.kind === 'image') && <>
          <label>{editing.content.kind === 'logo_badge' ? 'Image (blank uses church logo)' : 'Overlay image'}
            <select value={editing.content.path} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'logo_badge' | 'image' }>, path: e.target.value } })}>
              <option value="">{editing.content.kind === 'logo_badge' ? 'Use default church logo' : 'Choose an image…'}</option>
              {images.map(img => <option key={img.id} value={img.path ?? ''}>{img.title}</option>)}
            </select>
          </label>
          <div className="overlays-row">
            <label>Scale (%)<input type="number" min={4} max={100} value={editing.content.scale_pct} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'logo_badge' | 'image' }>, scale_pct: Number(e.target.value) || 12 } })}/></label>
            <label>Opacity (%)<input type="number" min={5} max={100} value={editing.content.opacity} onChange={e => void updateProp({ ...editing, content: { ...editing.content as Extract<PropKind, { kind: 'logo_badge' | 'image' }>, opacity: Number(e.target.value) || 85 } })}/></label>
          </div>
        </>}

        <div className="overlays-row">
          <label>Anchor
            <select value={editing.anchor} onChange={e => void updateProp({ ...editing, anchor: e.target.value as OverlayAnchor })}>
              {ANCHORS.map(([a, label]) => <option key={a} value={a}>{label}</option>)}
            </select>
          </label>
          <label>Auto-clear seconds (blank = manual)
            <input type="number" min={1} max={3600} value={editing.autoClearSecs ?? ''} placeholder="Manual"
              onChange={e => void updateProp({ ...editing, autoClearSecs: e.target.value ? Number(e.target.value) : undefined })}/>
          </label>
        </div>

        <label className="setting-check">
          <input type="checkbox" checked={editing.locked} onChange={e => void updateProp({ ...editing, locked: e.target.checked })}/>
          Lock across clears (survives Clear and Clear Overlays)
        </label>

        <TargetPicker value={editing.targets} outputs={outputs} onChange={targets => void updateProp({ ...editing, targets })}/>
      </> : <p className="overlays-live-meta">Select a prop to edit or create a new one.</p>}
    </div>
  </div>;
}
