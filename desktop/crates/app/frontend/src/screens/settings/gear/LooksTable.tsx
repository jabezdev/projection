import type { Gear } from './useGear';
import { emptyActions, LOOKS, type Look, type LookActions } from './gearTypes';

const tri = (value: boolean | null) => (value === null ? '' : value ? 'on' : 'off');
const untri = (value: string) => (value === '' ? null : value === 'on');

export default function LooksTable({ gear }: { gear: Gear }) {
  const { draft, status, edit } = gear;
  if (!draft) return null;
  const { obs, atem, dmx, projectors } = draft;
  const set = (look: Look, patch: Partial<LookActions>) => edit(config => ({ ...config, looks: { ...config.looks, [look]: { ...emptyActions, ...config.looks[look], ...patch } } }));
  const scenes = status?.obs?.scenes ?? [];
  const sources = status?.atem?.sources ?? [];
  if (!obs.enabled && !atem.enabled && !dmx.enabled && !projectors.enabled) return null;
  return <fieldset className="gear-looks"><legend>When this is on air</legend>
    <small>Pick what each device does when this kind of content goes on air. Leave a choice empty to leave that device alone.</small>
    <datalist id="gear-obs-scenes">{scenes.map(scene => <option key={scene} value={scene}/>)}</datalist>
    <table><thead><tr><th>On air</th>{obs.enabled && <th>OBS scene</th>}{atem.enabled && <><th>ATEM program</th><th>Lyrics keyer</th></>}{dmx.enabled && <th>Lights</th>}{projectors.enabled && <th>Projectors</th>}</tr></thead>
      <tbody>{LOOKS.map(([look, label]) => {
        const row = draft.looks[look] ?? emptyActions;
        return <tr key={look}><th scope="row">{label}</th>
          {obs.enabled && <td><input list="gear-obs-scenes" aria-label={`${label}: OBS scene`} value={row.obs_scene} onChange={e => set(look, { obs_scene: e.target.value })}/></td>}
          {atem.enabled && <><td><select aria-label={`${label}: ATEM program input`} value={row.atem_input} onChange={e => set(look, { atem_input: Number(e.target.value) })}>
            <option value={0}>Leave alone</option>
            {sources.map(source => <option key={source.id} value={source.id}>{source.name}</option>)}
            {row.atem_input !== 0 && !sources.some(source => source.id === row.atem_input) && <option value={row.atem_input}>Input {row.atem_input}</option>}
          </select></td>
          <td><select aria-label={`${label}: ATEM keyer`} value={tri(row.atem_key)} onChange={e => set(look, { atem_key: untri(e.target.value) })}><option value="">Leave alone</option><option value="on">On air</option><option value="off">Off</option></select></td></>}
          {dmx.enabled && <td><select aria-label={`${label}: lighting scene`} value={row.dmx_scene} onChange={e => set(look, { dmx_scene: e.target.value })}><option value="">Leave alone</option>{dmx.scenes.filter(s => s.name).map(s => <option key={s.name}>{s.name}</option>)}</select></td>}
          {projectors.enabled && <td><select aria-label={`${label}: projectors`} value={tri(row.projector_blank)} onChange={e => set(look, { projector_blank: untri(e.target.value) })}><option value="">Leave alone</option><option value="on">Blank the picture</option><option value="off">Show the picture</option></select></td>}
        </tr>;
      })}</tbody></table>
  </fieldset>;
}
