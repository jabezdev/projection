import type { MotionTemplate } from '../../../api/motion';
import type { EditorSelection } from '../selection';
import { AnimatorsSection } from './AnimatorsSection';
import { EffectsSection } from './EffectsSection';
import { LayerKindSettings } from './LayerKindSettings';
import { CompositingSection, MasksSection } from './MasksSection';
import { TemplateSettings } from './TemplateSettings';
import { TransformSection } from './TransformSection';
import { updateLayer, type LayerCtx } from './props';
import './inspector.css';

export type InspectorProps = {
  template: MotionTemplate;
  selection: EditorSelection;
  time: number;
  onChange(t: MotionTemplate): void;
  onSelect(s: EditorSelection): void;
};

export function Inspector({ template, selection, time, onChange, onSelect }: InspectorProps) {
  const layer = (template.layers ?? []).find((l) => l.id === selection.layerId);
  if (!layer) return <div className="inspector"><TemplateSettings template={template} onChange={onChange} /></div>;
  const ctx: LayerCtx = { layer, time, selection, onSelect, onLayer: (l) => onChange(updateLayer(template, l)) };
  const others = (template.layers ?? []).filter((l) => l.id !== layer.id).map((l) => ({ id: l.id, name: l.name }));
  return (
    <div className="inspector">
      <LayerKindSettings ctx={ctx} fields={(template.fields ?? []).map((f) => f.key)} />
      <TransformSection ctx={ctx} />
      <AnimatorsSection ctx={ctx} />
      <EffectsSection ctx={ctx} />
      <MasksSection ctx={ctx} />
      <CompositingSection ctx={ctx} others={others} />
    </div>
  );
}
