import type { OutputDef } from '../../output/outputs';
import type { OverlayTargets } from '../../output/overlays';

type Props = {
  value: OverlayTargets;
  outputs: OutputDef[];
  onChange: (next: OverlayTargets) => void;
  label?: string;
};

export default function TargetPicker({ value, outputs, onChange, label = 'Target screens' }: Props) {
  const selectedIds = value.mode === 'selected' ? value.outputs : [];
  const toggleOutput = (id: string) => {
    const next = selectedIds.includes(id) ? selectedIds.filter(x => x !== id) : [...selectedIds, id];
    onChange({ mode: 'selected', outputs: next });
  };
  return <div className="overlay-targets">
    <label>{label}
      <select value={value.mode} onChange={e => {
        const mode = e.target.value as OverlayTargets['mode'];
        if (mode === 'selected') onChange({ mode: 'selected', outputs: outputs.filter(o => o.kind === 'audience').map(o => o.id) });
        else onChange({ mode });
      }}>
        <option value="audience_only">Audience screens only (excludes Lower third)</option>
        <option value="all_audience">All audience and lower third screens</option>
        <option value="all_outputs">Every output</option>
        <option value="selected">Specific outputs…</option>
      </select>
    </label>
    {value.mode === 'selected' && <div className="overlay-target-checks">
      {outputs.map(out => <label key={out.id} className="setting-check">
        <input type="checkbox" checked={selectedIds.includes(out.id)} onChange={() => toggleOutput(out.id)}/>
        <span>{out.name}</span>
      </label>)}
    </div>}
  </div>;
}
