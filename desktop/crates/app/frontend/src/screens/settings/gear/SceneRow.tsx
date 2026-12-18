import { useState } from 'react';
import type { Scene } from './gearTypes';
import { formatLevels, parseLevels } from './levels';

type Props = { scene: Scene; index: number; onChange: (scene: Scene) => void; onRemove: () => void; onTest: () => void; canTest: boolean };

export default function SceneRow({ scene, index, onChange, onRemove, onTest, canTest }: Props) {
  const [text, setText] = useState(formatLevels(scene.levels));
  const [problem, setProblem] = useState('');
  const commit = () => {
    const parsed = parseLevels(text);
    if (typeof parsed === 'string') { setProblem(parsed); return; }
    setProblem('');
    setText(formatLevels(parsed));
    onChange({ ...scene, levels: parsed });
  };
  return <div className="gear-device">
    <label>Scene name<input aria-label={`Lighting scene ${index + 1} name`} value={scene.name} placeholder="Worship" onChange={e => onChange({ ...scene, name: e.target.value })}/></label>
    <label>Channel levels (channel=level, 0 to 255)<input aria-label={`Lighting scene ${index + 1} levels`} value={text} placeholder="1=255 2=180 7=60" onChange={e => setText(e.target.value)} onBlur={commit}/></label>
    <label>Fade in (seconds)<input aria-label={`Lighting scene ${index + 1} fade`} inputMode="decimal" value={scene.fade_ms / 1000} onChange={e => onChange({ ...scene, fade_ms: Math.max(0, Math.round((Number(e.target.value) || 0) * 1000)) })}/></label>
    {problem && <small role="alert" className="sync-error">{problem}</small>}
    <small>Channels you leave out go dark in this scene.</small>
    <div className="gear-buttons"><button disabled={!canTest} onClick={onTest}>Try it</button><button onClick={onRemove}>Remove</button></div>
  </div>;
}
