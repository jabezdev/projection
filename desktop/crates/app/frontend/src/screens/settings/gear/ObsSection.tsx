import type { Gear } from './useGear';
import StatusLine from './StatusLine';

export default function ObsSection({ gear }: { gear: Gear }) {
  const { draft, status, edit, run } = gear;
  if (!draft) return null;
  const obs = draft.obs;
  const live = gear.saved?.obs.enabled ? status?.obs : undefined;
  const set = (change: Partial<typeof obs>) => edit(config => ({ ...config, obs: { ...config.obs, ...change } }));
  return <fieldset><legend>OBS Studio</legend>
    <label className="setting-check"><input type="checkbox" checked={obs.enabled} onChange={e => set({ enabled: e.target.checked })}/>Control OBS from PALTO</label>
    <fieldset className="setting-group" disabled={!obs.enabled}>
      <label>OBS computer (127.0.0.1 if it is this one)<input aria-label="OBS address" value={obs.host} onChange={e => set({ host: e.target.value })}/></label>
      <label>Port<input aria-label="OBS port" inputMode="numeric" value={obs.port} onChange={e => set({ port: Number(e.target.value.replace(/\D/g, '')) || 0 })}/></label>
      <label>Password (leave empty if OBS has none)<input aria-label="OBS password" type="password" autoComplete="off" value={obs.password} onChange={e => set({ password: e.target.value })}/></label>
      {obs.enabled && <StatusLine health={live?.health} detail={live?.problem}/>}
      {live?.health.state === 'connected' && <>
        <small>{live.scene ? `On air in OBS: ${live.scene}. ` : ''}{live.streaming ? 'Streaming. ' : 'Not streaming. '}{live.recording ? 'Recording.' : 'Not recording.'}</small>
        <div className="gear-buttons">
          <button onClick={() => run({ kind: live.streaming ? 'obs_stop_stream' : 'obs_start_stream' })}>{live.streaming ? 'Stop stream' : 'Start stream'}</button>
          <button onClick={() => run({ kind: live.recording ? 'obs_stop_recording' : 'obs_start_recording' })}>{live.recording ? 'Stop recording' : 'Start recording'}</button>
        </div>
      </>}
      <small>In OBS turn on Tools, WebSocket Server Settings, Enable WebSocket server. Scenes follow what is on air; choose them under "When this is on air" below. Keys, MIDI, Stream Deck and OSC (Settings, Controls) can start and stop the stream and recording.</small>
    </fieldset>
    <details className="gear-dock"><summary><small>PALTO inside OBS as a dock</small></summary>
      <small>In OBS choose Docks, Custom Browser Docks, name it PALTO and enter <code>http://127.0.0.1:8080/</code> if OBS runs on this computer. On another computer turn on network access in Settings, Remote, pair OBS's dock once with the code, and use the address shown there.</small>
    </details>
  </fieldset>;
}
