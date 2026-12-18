import type { Theme } from '../../api/motion';
import { Inspector } from './inspector';
import { useEditor } from './useEditor';
import TopBar from './TopBar';
import Stage from './Stage';
import LayersPanel from './LayersPanel';
import Timeline from './Timeline';
import './motion-editor.css';
import { t } from '../../i18n';

type Props = { theme: Theme; onSave: (theme: Theme) => void; onClose: () => void };

const EMPTY = { id: 'new', name: t("Untitled"), width: 1920, height: 1080, fps: 30, durationIn: 1, durationOut: 1, fields: [{ key: 'text', label: t("Text"), default: 'Sample text' }], layers: [] };

export default function MotionEditor({ theme, onSave, onClose }: Props) {
  const ed = useEditor(theme.motion ?? EMPTY);
  function save() {
    ed.markSaved(ed.template);
    onSave({ ...theme, motion: ed.template });
  }
  return (
    <div className="me-root">
      <TopBar ed={ed} onSave={save} onClose={onClose}/>
      <div className="me-main">
        <LayersPanel ed={ed}/>
        <Stage ed={ed}/>
        <aside className="me-inspector">
          <Inspector template={ed.template} selection={ed.selection} time={ed.time} onChange={t => ed.set(t)} onSelect={ed.setSelection}/>
        </aside>
      </div>
      <Timeline ed={ed}/>
    </div>
  );
}
