import { useGear } from './useGear';
import ObsSection from './ObsSection';
import ProjectorSection from './ProjectorSection';
import AtemSection from './AtemSection';
import LightingSection from './LightingSection';
import PresentersSection from './PresentersSection';
import LooksTable from './LooksTable';

export default function GearSettings() {
  const gear = useGear();
  if (!gear.draft) return <div className="settings-fields"><p>Loading…</p>{gear.error && <p role="alert" className="ui-error">{gear.error}</p>}</div>;
  return <div className="settings-fields gear-settings">
    {gear.error && <p role="alert" className="ui-error">{gear.error}</p>}
    <fieldset className="gear-intro"><legend>Production gear</legend>
      <small>Everything here is optional and starts switched off. A device that is missing or turned off never holds up a service: PALTO keeps trying quietly and carries on.</small>
      <div className="gear-buttons">
        <button className="primary-action" disabled={!gear.dirty} onClick={() => void gear.save()}>Apply</button>
        <button disabled={!gear.dirty} onClick={gear.revert}>Undo changes</button>
      </div>
    </fieldset>
    <ObsSection gear={gear}/>
    <ProjectorSection gear={gear}/>
    <AtemSection gear={gear}/>
    <LightingSection gear={gear}/>
    <PresentersSection gear={gear}/>
    <LooksTable gear={gear}/>
  </div>;
}
