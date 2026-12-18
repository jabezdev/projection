import { useMemo, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { ProgramState } from '../../api/useEngine';
import type { OutputDef } from '../../output/outputs';
import {
  extractTokens, fillTemplate, type AudienceMessageRequest, type MessagePosition, type MessageSeverity,
  type MessageStyle, type MessageTemplate, type OverlayTargets, type OverlaysConfig,
} from '../../output/overlays';
import TargetPicker from './TargetPicker';

type Props = {
  config: OverlaysConfig;
  program: ProgramState | null;
  outputs: OutputDef[];
  onSaveConfig: (next: OverlaysConfig) => Promise<void>;
  onError: (message: string) => void;
};

const POSITIONS: [MessagePosition, string][] = [
  ['top', 'Top bar'], ['bottom', 'Bottom bar'],
  ['top_left', 'Top left'], ['top_right', 'Top right'],
  ['bottom_left', 'Bottom left'], ['bottom_right', 'Bottom right'],
];

export default function MessagesTab({ config, program, outputs, onSaveConfig, onError }: Props) {
  const [selectedId, setSelectedId] = useState<string>(config.templates[0]?.id ?? '');
  const selected = config.templates.find(t => t.id === selectedId) ?? null;
  const [templateText, setTemplateText] = useState<string>(selected?.template ?? '{message}');
  const [tokens, setTokens] = useState<Record<string, string>>({});
  const [style, setStyle] = useState<MessageStyle>(selected?.style ?? 'corner');
  const [position, setPosition] = useState<MessagePosition>(selected?.position ?? 'top_right');
  const [severity, setSeverity] = useState<MessageSeverity>(selected?.severity ?? 'notice');
  const [durationSecs, setDurationSecs] = useState<number>(selected?.durationSecs ?? 45);
  const [tickerPasses, setTickerPasses] = useState<number>(selected?.tickerPasses ?? 3);
  const [tickerSpeed, setTickerSpeed] = useState<number>(selected?.tickerSpeed ?? 120);
  const [targets, setTargets] = useState<OverlayTargets>(selected?.targets ?? { mode: 'audience_only' });
  const [savingName, setSavingName] = useState('');

  const tokenList = useMemo(() => extractTokens(templateText), [templateText]);
  const resolved = useMemo(() => fillTemplate(templateText, tokens), [templateText, tokens]);
  const missingToken = tokenList.some(t => !(tokens[t] ?? '').trim());
  const active = program?.audience_message ?? null;
  const queue = program?.audience_queue ?? [];

  function pickTemplate(tpl: MessageTemplate) {
    setSelectedId(tpl.id);
    setTemplateText(tpl.template);
    setTokens({});
    setStyle(tpl.style);
    setPosition(tpl.position);
    setSeverity(tpl.severity);
    setDurationSecs(tpl.durationSecs);
    setTickerPasses(tpl.tickerPasses);
    setTickerSpeed(tpl.tickerSpeed);
    setTargets(tpl.targets);
  }

  async function send(immediate: boolean) {
    if (!resolved.trim()) return;
    const message: AudienceMessageRequest = {
      id: `msg-${Date.now()}`,
      text: resolved,
      style,
      position,
      severity,
      duration_ms: style === 'ticker' ? 0 : Math.max(0, durationSecs) * 1000,
      ticker_passes: style === 'ticker' ? Math.max(0, tickerPasses) : 0,
      ticker_speed: Math.min(400, Math.max(40, tickerSpeed)),
      targets,
    };
    try {
      await invoke('send_audience_message', { message, templateId: selected?.id ?? null, immediate });
      setTokens({});
    } catch (e) { onError(String(e)); }
  }

  async function saveTemplate() {
    const name = savingName.trim();
    if (!name || !templateText.trim()) return;
    const nextTpl: MessageTemplate = {
      id: `tpl-${Date.now()}`,
      name,
      template: templateText.trim(),
      style,
      position,
      severity,
      durationSecs,
      tickerPasses,
      tickerSpeed,
      targets,
    };
    try {
      await onSaveConfig({ ...config, templates: [...config.templates, nextTpl] });
      setSelectedId(nextTpl.id);
      setSavingName('');
    } catch (e) { onError(String(e)); }
  }

  async function removeTemplate(id: string) {
    try {
      const next = config.templates.filter(t => t.id !== id);
      await onSaveConfig({ ...config, templates: next });
      if (selectedId === id) setSelectedId(next[0]?.id ?? '');
    } catch (e) { onError(String(e)); }
  }

  return <div className="overlays-body">
    <div className="overlays-pane">
      <div className="overlays-section-head">
        <h3>Quick templates</h3>
        {selected && <button type="button" className="overlays-btn is-danger" onClick={() => void removeTemplate(selected.id)}>Delete template</button>}
      </div>
      <div className="overlays-chips">
        {config.templates.map(tpl => <button key={tpl.id} type="button" className="overlays-chip" aria-pressed={tpl.id === selectedId} onClick={() => pickTemplate(tpl)}>{tpl.name}</button>)}
      </div>

      {tokenList.length > 0 && <div className="overlays-row">
        {tokenList.map((name, i) => <label key={name}>{name[0].toUpperCase() + name.slice(1)}
          <input autoFocus={i === 0} value={tokens[name] ?? ''} placeholder={`Enter ${name}`}
            onChange={e => setTokens(old => ({ ...old, [name]: e.target.value }))}
            onKeyDown={e => { if (e.key === 'Enter' && !missingToken) { e.preventDefault(); void send(!active); } }}/>
        </label>)}
      </div>}

      <label>Message text (use &#123;code&#125; or &#123;plate&#125; for fill-in fields)
        <input value={templateText} onChange={e => setTemplateText(e.target.value)}
          onKeyDown={e => { if (e.key === 'Enter' && !missingToken) { e.preventDefault(); void send(!active); } }}/>
      </label>

      <div className={`overlays-preview-bar is-${severity}`}>{resolved || 'Message preview appears here'}</div>

      <div className="overlays-row">
        <label>Style
          <select value={style} onChange={e => {
            const next = e.target.value as MessageStyle;
            setStyle(next);
            if (next !== 'corner' && !['top', 'bottom'].includes(position)) setPosition(next === 'ticker' ? 'bottom' : 'top');
            if (next === 'corner' && ['top', 'bottom'].includes(position)) setPosition('top_right');
          }}>
            <option value="corner">Corner badge (nursery)</option>
            <option value="banner">Static banner</option>
            <option value="ticker">Scrolling ticker</option>
          </select>
        </label>
        <label>Position
          <select value={position} onChange={e => setPosition(e.target.value as MessagePosition)}>
            {POSITIONS.filter(([p]) => style === 'corner' ? p.includes('_') : !p.includes('_')).map(([p, label]) => <option key={p} value={p}>{label}</option>)}
          </select>
        </label>
        <label>Accent
          <select value={severity} onChange={e => setSeverity(e.target.value as MessageSeverity)}>
            <option value="normal">Info (blue)</option>
            <option value="notice">Notice (amber)</option>
            <option value="urgent">Urgent (red)</option>
          </select>
        </label>
      </div>

      <div className="overlays-row">
        {style === 'ticker' ? <>
          <label>Scroll passes (0 = loop)
            <input type="number" min={0} max={50} value={tickerPasses} onChange={e => setTickerPasses(Number(e.target.value) || 0)}/>
          </label>
          <label>Speed (px/s)
            <input type="number" min={40} max={400} step={10} value={tickerSpeed} onChange={e => setTickerSpeed(Number(e.target.value) || 120)}/>
          </label>
        </> : <label>Auto-hide after seconds (0 = stay)
          <input type="number" min={0} max={3600} value={durationSecs} onChange={e => setDurationSecs(Number(e.target.value) || 0)}/>
        </label>}
      </div>

      <TargetPicker value={targets} outputs={outputs} onChange={setTargets}/>

      <div className="overlays-actions">
        <button type="button" className="overlays-primary" disabled={!resolved.trim() || missingToken} onClick={() => void send(true)}>
          {active ? 'Show now (replace)' : 'Show alert'}
        </button>
        {active && <button type="button" className="overlays-btn" disabled={!resolved.trim() || missingToken} onClick={() => void send(false)}>Add to queue</button>}
        {active && <button type="button" className="overlays-btn is-danger" onClick={() => void invoke('dismiss_audience_message').catch(e => onError(String(e)))}>Dismiss active</button>}
      </div>

      <details>
        <summary>Save as a reusable template</summary>
        <div className="overlays-actions" style={{ marginTop: 8 }}>
          <input value={savingName} placeholder="Template name (e.g. Youth pickup)" onChange={e => setSavingName(e.target.value)}/>
          <button type="button" className="overlays-btn" disabled={!savingName.trim() || !templateText.trim()} onClick={() => void saveTemplate()}>Save template</button>
        </div>
      </details>
    </div>

    <div className="overlays-pane">
      <div className="overlays-section-head"><h3>On air</h3></div>
      {active ? <div className="overlays-live-card">
        <strong>{active.text}</strong>
        <span className="overlays-live-meta">Style: {active.style}, position: {active.position.replace('_', ' ')}</span>
        <div className="overlays-actions">
          <button type="button" className="overlays-btn is-danger" onClick={() => void invoke('dismiss_audience_message').catch(e => onError(String(e)))}>
            {queue.length > 0 ? 'Next in queue' : 'Clear alert'}
          </button>
        </div>
      </div> : <p className="overlays-live-meta">No audience alert is showing.</p>}

      <div className="overlays-section-head">
        <h3>Queue ({queue.length})</h3>
        {queue.length > 0 && <button type="button" className="overlays-btn" onClick={() => void invoke('clear_audience_queue').catch(e => onError(String(e)))}>Clear queue</button>}
      </div>
      {queue.length > 0 ? <div className="overlays-list">
        {queue.map(item => <div key={item.id} className="overlays-list-row">
          <div className="overlays-list-copy"><span>{item.text}</span><small>{item.style}, {item.severity}</small></div>
          <button type="button" className="overlays-btn" onClick={() => void invoke('remove_queued_message', { id: item.id }).catch(e => onError(String(e)))}>Remove</button>
        </div>)}
      </div> : <p className="overlays-live-meta">Queued alerts play automatically in order.</p>}

      <div className="overlays-section-head"><h3>Recent history</h3></div>
      {config.history.length > 0 ? <div className="overlays-list">
        {config.history.map((entry, idx) => <div key={`${entry.sentAtMs}-${idx}`} className="overlays-list-row">
          <div className="overlays-list-copy"><span>{entry.text}</span><small>{entry.style}, {entry.severity}</small></div>
          <button type="button" className="overlays-btn" onClick={() => void invoke('send_audience_message', {
            message: {
              id: `msg-${Date.now()}`, text: entry.text, style: entry.style, position: entry.position, severity: entry.severity,
              duration_ms: entry.style === 'ticker' ? 0 : entry.durationSecs * 1000, ticker_passes: entry.tickerPasses,
              ticker_speed: entry.tickerSpeed, targets: entry.targets,
            },
            templateId: entry.templateId ?? null,
            immediate: !active,
          }).catch(e => onError(String(e)))}>Send again</button>
        </div>)}
      </div> : <p className="overlays-live-meta">Sent alerts appear here for one-click recall.</p>}
    </div>
  </div>;
}
