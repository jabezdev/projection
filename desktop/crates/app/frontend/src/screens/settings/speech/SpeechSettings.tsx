import { useSpeechSettings, useSpeechStatus } from '../../../api/speech';
import ListeningSection from './ListeningSection';
import RecogniserSection from './RecogniserSection';
import BehaviourSection from './BehaviourSection';
import ServicesSection from './ServicesSection';
import VoiceSection from './VoiceSection';

export default function SpeechSettings() {
  const { settings, change, error } = useSpeechSettings();
  const status = useSpeechStatus();
  if (!settings) return <div className="settings-fields"><p>Loading…</p>{error && <p role="alert" className="ui-error">{error}</p>}</div>;
  return <div className="settings-fields speech-settings">
    {error && <p role="alert" className="ui-error speech-wide">{error}</p>}
    <ListeningSection settings={settings} status={status} change={change}/>
    <BehaviourSection settings={settings} change={change}/>
    <RecogniserSection settings={settings} change={change}/>
    <ServicesSection settings={settings} change={change}/>
    <VoiceSection settings={settings} change={change}/>
  </div>;
}
