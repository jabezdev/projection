import { ZOOM_STEPS, type TouchMode } from '../../ui/display/displayPrefs';
import { setDisplayPrefs, useDisplayPrefs } from '../../ui/display/displayStore';

const TOUCH: [TouchMode, string][] = [['auto', 'Automatic'], ['on', 'On'], ['off', 'Off']];

export default function InterfaceSettings() {
  const prefs = useDisplayPrefs();
  return <div className="settings-fields interface-settings">
    <fieldset><legend>Size</legend>
      <label>Interface zoom
        <select aria-label="Interface zoom" value={prefs.zoom} onChange={e => setDisplayPrefs({ zoom: Number(e.target.value) })}>{ZOOM_STEPS.map(step => <option key={step} value={step}>{step} %</option>)}</select>
      </label>
      <small>Makes the control window bigger or smaller. The projection and confidence screens never change. Ctrl and + or −, Ctrl and 0 for 100 %.</small>
      <div role="group" aria-label="Touch-friendly sizes" className="setting-toggles">{TOUCH.map(([mode, label]) => <button key={mode} aria-pressed={prefs.touch === mode} onClick={() => setDisplayPrefs({ touch: mode })}>{label}</button>)}</div>
      <small>Touch-friendly sizes make buttons and fields at least 40 pixels tall. Automatic turns them on when the main pointer is a touch screen.</small>
    </fieldset>
    <fieldset><legend>Comfort</legend>
      <label className="setting-check"><input type="checkbox" checked={prefs.reduceMotion} onChange={e => setDisplayPrefs({ reduceMotion: e.target.checked })}/>Reduce motion in the control window</label>
      <small>Also follows the Windows setting for animation. Projection animations are chosen in Themes.</small>
      <label className="setting-check"><input type="checkbox" checked={prefs.highContrast} onChange={e => setDisplayPrefs({ highContrast: e.target.checked })}/>Higher contrast text and focus outlines</label>
    </fieldset>
  </div>;
}
