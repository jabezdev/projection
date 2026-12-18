import type { Gear } from './useGear';
import type { Scene } from './gearTypes';
import SceneRow from './SceneRow';
import { formatLevels } from './levels';
import StatusLine from './StatusLine';

export default function LightingSection({ gear }: { gear: Gear }) {
  const { draft, status, edit, run } = gear;
  if (!draft) return null;
  const dmx = draft.dmx;
  const saved = gear.saved?.dmx;
  const live = saved?.enabled ? status?.dmx : undefined;
  const set = (change: Partial<typeof dmx>) => edit(config => ({ ...config, dmx: { ...config.dmx, ...change } }));
  const setScenes = (change: (scenes: Scene[]) => Scene[]) => set({ scenes: change(dmx.scenes) });
  return <fieldset><legend>Lighting (DMX)</legend>
    <label className="setting-check"><input type="checkbox" checked={dmx.enabled} onChange={e => set({ enabled: e.target.checked })}/>Control stage lighting from PALTO</label>
    <fieldset className="setting-group" disabled={!dmx.enabled}>
      <label>Protocol<select aria-label="Lighting protocol" value={dmx.protocol} onChange={e => set({ protocol: e.target.value as typeof dmx.protocol })}><option value="art_net">Art-Net</option><option value="sacn">sACN (E1.31)</option></select></label>
      <label>Node or console address (empty sends to the whole network)<input aria-label="Lighting address" value={dmx.host} placeholder="192.168.1.50" onChange={e => set({ host: e.target.value })}/></label>
      <label>Universe<input aria-label="Lighting universe" inputMode="numeric" value={dmx.universe} onChange={e => set({ universe: Number(e.target.value.replace(/\D/g, '')) || 0 })}/></label>
      {dmx.enabled && <StatusLine health={live?.health} detail={live?.problem}/>}
      {dmx.scenes.map((scene, index) => <SceneRow key={`${index}:${formatLevels(scene.levels)}`} scene={scene} index={index} canTest={!!saved?.scenes.some(s => s.name === scene.name && s.name !== '')}
        onChange={next => setScenes(items => items.map((item, i) => (i === index ? next : item)))} onRemove={() => setScenes(items => items.filter((_, i) => i !== index))} onTest={() => run({ kind: 'lights_scene', value: scene.name })}/>)}
      <div className="gear-buttons">
        <button onClick={() => setScenes(items => [...items, { name: '', levels: [], fade_ms: 1000 }])}>Add a scene</button>
        {live?.health.state === 'connected' && <button onClick={() => run({ kind: 'lights_off' })}>Lights off</button>}
      </div>
      <small>PALTO sends one DMX universe over the network (Art-Net or sACN) to a node or lighting console. Each scene sets channel levels; pick a scene for each kind of content under "When this is on air". Press Apply, then Try it, to check a scene on the real lights.</small>
    </fieldset>
  </fieldset>;
}
