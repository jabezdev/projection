import type { Gear } from './useGear';
import type { Projector } from './gearTypes';
import StatusLine from './StatusLine';

const POWER = { unknown: 'Power unknown', standby: 'Off (standby)', on: 'On', cooling: 'Cooling down', warming: 'Warming up' };
const blank: Projector = { name: '', host: '', port: 4352, password: '' };

export default function ProjectorSection({ gear }: { gear: Gear }) {
  const { draft, status, edit, run } = gear;
  if (!draft) return null;
  const { enabled, list } = draft.projectors;
  const live = gear.saved?.projectors.enabled ? status?.projectors : undefined;
  const setList = (change: (list: Projector[]) => Projector[]) => edit(config => ({ ...config, projectors: { ...config.projectors, list: change(config.projectors.list) } }));
  const setOne = (index: number, patch: Partial<Projector>) => setList(items => items.map((item, i) => (i === index ? { ...item, ...patch } : item)));
  return <fieldset><legend>Projectors (PJLink)</legend>
    <label className="setting-check"><input type="checkbox" checked={enabled} onChange={e => edit(config => ({ ...config, projectors: { ...config.projectors, enabled: e.target.checked } }))}/>Control projectors from PALTO</label>
    <fieldset className="setting-group" disabled={!enabled}>
      {list.map((projector, index) => {
        const state = live?.[index]?.status;
        return <div className="gear-device" key={index}>
          <label>Name<input aria-label={`Projector ${index + 1} name`} value={projector.name} placeholder="Hall left" onChange={e => setOne(index, { name: e.target.value })}/></label>
          <label>Address<input aria-label={`Projector ${index + 1} address`} value={projector.host} placeholder="192.168.1.60" onChange={e => setOne(index, { host: e.target.value })}/></label>
          <label>Password (if the projector has one)<input aria-label={`Projector ${index + 1} password`} type="password" autoComplete="off" value={projector.password} onChange={e => setOne(index, { password: e.target.value })}/></label>
          {enabled && <StatusLine health={state?.health} detail={state?.problem}/>}
          {state?.health.state === 'connected' && <small>{POWER[state.power]}{state.blanked ? ', picture blanked' : ''}{state.lamp_hours !== null ? `, lamp ${state.lamp_hours} h` : ''}{state.fault ? `. Problem reported: ${state.fault}` : ''}</small>}
          <button onClick={() => setList(items => items.filter((_, i) => i !== index))}>Remove</button>
        </div>;
      })}
      <button onClick={() => setList(items => [...items, blank])}>Add a projector</button>
      {live && live.length > 0 && <div className="gear-buttons">
        <button onClick={() => run({ kind: 'projectors_power', value: true })}>Switch on</button>
        <button onClick={() => run({ kind: 'projectors_power', value: false })}>Switch off</button>
        <button onClick={() => run({ kind: 'projectors_blank', value: true })}>Blank</button>
        <button onClick={() => run({ kind: 'projectors_blank', value: false })}>Show picture</button>
      </div>}
      <small>Turn on the projector's network control, usually under Network or Standby settings (PJLink). Switching off asks the projector to cool down first. Black can blank the projectors too: see "When this is on air".</small>
    </fieldset>
  </fieldset>;
}
