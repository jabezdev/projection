import { FADE_LENGTHS, type FadeSettings } from './useFadeSettings';

type Props = { settings: FadeSettings; onChange: (patch: Partial<FadeSettings>) => void; onDone: () => void };

const seconds = (ms: number) => `${ms / 1000}s`;

export default function FadeOptions({ settings, onChange, onDone }: Props) {
  return <div className="audio-sheet" role="group" aria-label="Fade options">
    <h3>Fade length</h3>
    <div className="audio-choices is-three">{FADE_LENGTHS.map(ms => <button key={ms} aria-pressed={settings.ms === ms} onClick={() => onChange({ ms })}>{seconds(ms)}</button>)}</div>
    <h3>After the fade</h3>
    <div className="audio-choices is-two">
      <button aria-pressed={settings.then === 'stop'} title="Take the music off" onClick={() => onChange({ then: 'stop' })}>Stop</button>
      <button aria-pressed={settings.then === 'pause'} title="Pause it where it is and put the volume back" onClick={() => onChange({ then: 'pause' })}>Pause</button>
    </div>
    <span className="audio-sheet-fill"/>
    <button className="audio-sheet-done" onClick={onDone}>Done</button>
  </div>;
}
