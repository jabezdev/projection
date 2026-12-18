import type { Gear } from './useGear';
import StatusLine from './StatusLine';

export default function AtemSection({ gear }: { gear: Gear }) {
  const { draft, status, edit, run } = gear;
  if (!draft) return null;
  const atem = draft.atem;
  const live = gear.saved?.atem.enabled ? status?.atem : undefined;
  const set = (change: Partial<typeof atem>) => edit(config => ({ ...config, atem: { ...config.atem, ...change } }));
  return <fieldset><legend>ATEM switcher</legend>
    <label className="setting-check"><input type="checkbox" checked={atem.enabled} onChange={e => set({ enabled: e.target.checked })}/>Control an ATEM switcher from PALTO</label>
    <fieldset className="setting-group" disabled={!atem.enabled}>
      <label>Switcher address<input aria-label="ATEM address" value={atem.host} placeholder="192.168.10.240" onChange={e => set({ host: e.target.value })}/></label>
      <label>Upstream keyer for lyrics<select aria-label="ATEM keyer" value={atem.keyer} onChange={e => set({ keyer: Number(e.target.value) })}>{[1, 2, 3, 4].map(n => <option key={n} value={n}>Keyer {n}</option>)}</select></label>
      {atem.enabled && <StatusLine health={live?.health} detail={live?.problem}/>}
      {live?.health.state === 'connected' && <>
        <small>{live.product}{live.program !== null ? `. On program: ${live.sources.find(s => s.id === live.program)?.name ?? `input ${live.program}`}` : ''}</small>
        <div className="gear-buttons">
          <button onClick={() => run({ kind: 'atem_cut' })}>Cut</button>
          <button onClick={() => run({ kind: 'atem_auto' })}>Auto</button>
        </div>
      </>}
      <small>Choose the program input and whether the keyer is on air for each kind of content under "When this is on air". Cut and Auto can also go on keys, MIDI or Stream Deck (Settings, Controls). Untested with real ATEM hardware so far: try it before a service.</small>
    </fieldset>
  </fieldset>;
}
