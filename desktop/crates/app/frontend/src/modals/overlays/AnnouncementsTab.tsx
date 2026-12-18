import { useState } from 'react';
import { invoke } from '../../api/tauri';
import type { MediaFile } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import type { OutputDef } from '../../output/outputs';
import type { AnnouncementControl, AnnouncementDisplayMode, AnnouncementLoop, AnnouncementSlide, OverlaysConfig } from '../../output/overlays';
import TargetPicker from './TargetPicker';

type Props = {
  config: OverlaysConfig;
  program: ProgramState | null;
  outputs: OutputDef[];
  media: MediaFile[];
  onSaveConfig: (next: OverlaysConfig) => Promise<void>;
  onError: (message: string) => void;
};

export default function AnnouncementsTab({ config, program, outputs, media, onSaveConfig, onError }: Props) {
  const [selectedId, setSelectedId] = useState<string>(config.announcements[0]?.id ?? '');
  const current = config.announcements.find(l => l.id === selectedId) ?? config.announcements[0] ?? null;
  const activeMap = new Map((program?.announcements ?? []).map(a => [a.loop_id, a]));
  const active = current ? activeMap.get(current.id) ?? null : null;
  const images = media.filter(m => m.kind === 'image' && m.path);

  async function saveLoop(updated: AnnouncementLoop) {
    try {
      await onSaveConfig({ ...config, announcements: config.announcements.map(l => l.id === updated.id ? updated : l) });
    } catch (e) { onError(String(e)); }
  }

  async function addLoop() {
    const created: AnnouncementLoop = {
      id: `loop-${Date.now()}`,
      name: `Announcement loop ${config.announcements.length + 1}`,
      intervalSecs: 8,
      shuffle: false,
      displayMode: 'fullscreen',
      stopOnCue: true,
      targets: { mode: 'audience_only' },
      slides: [{ id: `ann-${Date.now()}`, title: 'New announcement', body: 'Add event time and location.', enabled: true }],
    };
    try {
      await onSaveConfig({ ...config, announcements: [...config.announcements, created] });
      setSelectedId(created.id);
    } catch (e) { onError(String(e)); }
  }

  async function removeLoop(id: string) {
    try {
      if (activeMap.has(id)) await invoke('control_announcement_loop', { loopId: id, action: { type: 'stop' } });
      const next = config.announcements.filter(l => l.id !== id);
      await onSaveConfig({ ...config, announcements: next });
      setSelectedId(next[0]?.id ?? '');
    } catch (e) { onError(String(e)); }
  }

  const control = (loopId: string, action: AnnouncementControl) =>
    void invoke('control_announcement_loop', { loopId, action }).catch(e => onError(String(e)));

  function updateSlide(slide: AnnouncementSlide) {
    if (!current) return;
    void saveLoop({ ...current, slides: current.slides.map(s => s.id === slide.id ? slide : s) });
  }

  function addSlide() {
    if (!current) return;
    const nextSlide: AnnouncementSlide = { id: `ann-${Date.now()}`, title: 'Announcement', body: '', enabled: true };
    void saveLoop({ ...current, slides: [...current.slides, nextSlide] });
  }

  function removeSlide(id: string) {
    if (!current) return;
    void saveLoop({ ...current, slides: current.slides.filter(s => s.id !== id) });
  }

  return <div className="overlays-body">
    <div className="overlays-pane">
      <div className="overlays-section-head">
        <h3>Announcement loops</h3>
        <button type="button" className="overlays-btn" onClick={() => void addLoop()}>+ New loop</button>
      </div>
      <div className="overlays-list">
        {config.announcements.map(loop => {
          const running = activeMap.get(loop.id);
          return <div key={loop.id} className={`overlays-list-row${current?.id === loop.id ? ' is-selected' : ''}${running ? ' is-live' : ''}`}>
            <div className="overlays-list-copy" onClick={() => setSelectedId(loop.id)} style={{ cursor: 'pointer' }}>
              <span>{loop.name}</span>
              <small>{loop.slides.filter(s => s.enabled).length} slides, every {loop.intervalSecs}s{running ? ` (slide ${running.slide_index + 1}/${running.slide_count})` : ''}</small>
            </div>
            {running ? <button type="button" className="overlays-btn is-danger" onClick={() => control(loop.id, { type: 'stop' })}>Stop</button>
              : <button type="button" className="overlays-primary" onClick={() => void invoke('start_announcement_loop', { loopId: loop.id }).catch(e => onError(String(e)))}>Start</button>}
          </div>;
        })}
      </div>

      {current && <>
        <div className="overlays-section-head">
          <h3>Loop settings</h3>
          <button type="button" className="overlays-btn is-danger" onClick={() => void removeLoop(current.id)}>Delete loop</button>
        </div>
        {active && <div className="overlays-live-card">
          <strong>Playing: {current.name} (slide {active.slide_index + 1} of {active.slide_count})</strong>
          <div className="overlays-actions">
            <button type="button" className="overlays-btn" onClick={() => control(current.id, { type: 'prev' })}>Prev</button>
            <button type="button" className="overlays-btn" onClick={() => control(current.id, { type: active.playing ? 'pause' : 'resume' })}>{active.playing ? 'Pause' : 'Resume'}</button>
            <button type="button" className="overlays-btn" onClick={() => control(current.id, { type: 'next' })}>Next</button>
            <button type="button" className="overlays-btn is-danger" onClick={() => control(current.id, { type: 'stop' })}>Stop</button>
          </div>
        </div>}

        <div className="overlays-row">
          <label>Name<input value={current.name} onChange={e => void saveLoop({ ...current, name: e.target.value })}/></label>
          <label>Rotate every (seconds)<input type="number" min={2} max={600} value={current.intervalSecs} onChange={e => void saveLoop({ ...current, intervalSecs: Math.max(2, Number(e.target.value) || 8) })}/></label>
        </div>
        <label>Display mode
          <select value={current.displayMode} onChange={e => void saveLoop({ ...current, displayMode: e.target.value as AnnouncementDisplayMode })}>
            <option value="fullscreen">Full screen (pre-service or lobby screen)</option>
            <option value="banner">Bottom banner strip</option>
            <option value="corner_card">Corner info card</option>
          </select>
        </label>
        <div className="overlays-actions">
          <label className="setting-check"><input type="checkbox" checked={current.shuffle} onChange={e => void saveLoop({ ...current, shuffle: e.target.checked })}/>Shuffle order</label>
          <label className="setting-check"><input type="checkbox" checked={current.stopOnCue} onChange={e => void saveLoop({ ...current, stopOnCue: e.target.checked })}/>Stop automatically when cueing a service item</label>
        </div>
        <TargetPicker value={current.targets} outputs={outputs} onChange={targets => void saveLoop({ ...current, targets })}/>
      </>}
    </div>

    <div className="overlays-pane">
      {current ? <>
        <div className="overlays-section-head">
          <h3>Slides ({current.slides.length})</h3>
          <button type="button" className="overlays-btn" onClick={addSlide}>+ Add slide</button>
        </div>
        {current.slides.map((slide, idx) => {
          const enabledIndex = current.slides.slice(0, idx).filter(s => s.enabled).length;
          const isCurrent = !!active && slide.enabled && active.slide_index === enabledIndex;
          return <div key={slide.id} className={`overlays-slide-item${slide.enabled ? '' : ' is-disabled'}${isCurrent ? ' is-current' : ''}`}>
            <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 6 }}>
              <div className="overlays-row">
                <input value={slide.title} placeholder="Slide heading" onChange={e => updateSlide({ ...slide, title: e.target.value })}/>
                <select value={slide.imagePath ?? ''} onChange={e => updateSlide({ ...slide, imagePath: e.target.value || undefined })}>
                  <option value="">No image (text card)</option>
                  {images.map(img => <option key={img.id} value={img.path ?? ''}>{img.title}</option>)}
                </select>
              </div>
              <textarea rows={2} value={slide.body} placeholder="Announcement details" onChange={e => updateSlide({ ...slide, body: e.target.value })}/>
              <div className="overlays-actions">
                <label className="setting-check"><input type="checkbox" checked={slide.enabled} onChange={e => updateSlide({ ...slide, enabled: e.target.checked })}/>Active</label>
                <label style={{ display: 'inline-flex', alignItems: 'center', gap: 6, fontSize: 12 }}>Seconds:
                  <input style={{ width: 64 }} type="number" min={2} max={600} placeholder={String(current.intervalSecs)} value={slide.durationSecs ?? ''}
                    onChange={e => updateSlide({ ...slide, durationSecs: e.target.value ? Math.max(2, Number(e.target.value)) : undefined })}/>
                </label>
                {active && slide.enabled && <button type="button" className="overlays-btn" onClick={() => control(current.id, { type: 'jump', index: enabledIndex })}>Show now</button>}
                <button type="button" className="overlays-btn is-danger" onClick={() => removeSlide(slide.id)}>Remove</button>
              </div>
            </div>
          </div>;
        })}
      </> : <p className="overlays-live-meta">Create an announcement loop to add slides.</p>}
    </div>
  </div>;
}
