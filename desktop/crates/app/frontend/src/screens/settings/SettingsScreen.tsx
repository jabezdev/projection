import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';
import type { InputBindings } from '../../api/input';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import { defaultOutputConfig, type OutputConfig } from '../../output/outputState';
import ProjectionTab from './output/ProjectionTab';
import ConfidenceTab from './output/ConfidenceTab';
import BackgroundsTab from './output/BackgroundsTab';
import SystemSettings from './system/SystemSettings';
import ControlsSettings from './ControlsSettings';
import InterfaceSettings from './InterfaceSettings';
import ProfilesSettings from './profiles/ProfilesSettings';
import RemoteSettings from './RemoteSettings';
import BibleSettings from './BibleSettings';
import SyncSettings from './sync/SyncSettings';
import AboutSettings from './AboutSettings';

const TABS: [string, string][] = [['projection', 'Projection'], ['confidence', 'Confidence'], ['backgrounds', 'Logo & backgrounds'], ['system', 'System'], ['controls', 'Controls'], ['interface', 'Interface'], ['profiles', 'Profiles'], ['remote', 'Remote'], ['bible', 'Bible'], ['sync', 'Cloud sync'], ['about', 'About']];
const FONTS = ['Geist', 'Arial', 'Verdana', 'Tahoma', 'Segoe UI', 'Georgia', 'Times New Roman', 'Trebuchet MS', 'Impact', 'sans-serif', 'serif', 'monospace'];

type Props = { config: OutputConfig; onChange: (config: OutputConfig) => Promise<void>; bindings: InputBindings | null; initialTab?: string; onClose: () => void };

export default function SettingsScreen({ config, onChange, bindings, initialTab, onClose }: Props) {
  const [error, setError] = useState('');
  const [tab, setTab] = useState<string>(initialTab ?? 'projection');
  useEffect(() => { if (isTauri()) void invoke('preview_output_style', { config }).catch(e => setError(String(e))); }, [config]);
  const update = (patch: Partial<OutputConfig>) => { void onChange({ ...config, ...patch }).catch(e => setError(String(e))); };
  const reset = () => void onChange(defaultOutputConfig).catch(e => setError(String(e)));
  return <Modal onDismiss={onClose}><section className="output-settings" role="dialog" aria-modal="true" aria-label="Settings">
    <header className="surface-header"><div><h2>Screens & system</h2></div><button autoFocus className="icon-button" aria-label="Close settings" onClick={onClose}><Icon name="close"/></button></header>
    <nav className="settings-tabs" role="tablist" aria-label="Settings sections">{TABS.map(([id, label]) => <button key={id} role="tab" aria-selected={tab === id} onClick={() => setTab(id)}>{label}</button>)}</nav>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <datalist id="projection-fonts">{FONTS.map(font => <option key={font}>{font}</option>)}</datalist>
    {tab === 'projection' && <ProjectionTab config={config} update={update} onReset={reset}/>}
    {tab === 'confidence' && <ConfidenceTab config={config} update={update} onReset={reset}/>}
    {tab === 'backgrounds' && <BackgroundsTab config={config} update={update} onReset={reset} onError={setError}/>}
    {tab === 'system' && <div className="settings-body settings-single"><div className="settings-fields">{isTauri() ? <SystemSettings onError={setError}/> : <p>System settings are available in the desktop app.</p>}</div></div>}
    {tab === 'controls' && <div className="settings-body settings-single"><ControlsSettings bindings={bindings}/></div>}
    {tab === 'interface' && <div className="settings-body settings-single"><InterfaceSettings/></div>}
    {tab === 'profiles' && <div className="settings-body settings-single">{isTauri() ? <ProfilesSettings onError={setError}/> : <div className="settings-fields"><p>Profiles are available in the desktop app.</p></div>}</div>}
    {tab === 'remote' && <div className="settings-body settings-single"><RemoteSettings/></div>}
    {tab === 'bible' && <div className="settings-body settings-single"><BibleSettings config={config} update={update}/></div>}
    {tab === 'sync' && <div className="settings-body settings-single"><SyncSettings/></div>}
    {tab === 'about' && <div className="settings-body settings-single"><AboutSettings onSystem={() => setTab('system')}/></div>}
  </section></Modal>;
}
