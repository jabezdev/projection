import { useState } from 'react';
import type { Layout } from '../../../api/layout';
import type { Theme } from '../../../api/motion';
import { deleteTheme, layoutTheme, saveTheme } from '../../../api/themes';
import AlertDialog from '../../../ui/modal/AlertDialog';
import type { OutputConfig } from '../../../output/outputState';
import LayoutEditor from '../../layout-editor/LayoutEditor';
import StarterPicker from '../../layout-editor/StarterPicker';
import { isStageLayout, themesChanged, useThemeList } from '../../themes/useThemeList';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void };

export default function StageLayoutFields({ config, update }: Props) {
  const [error, setError] = useState('');
  const [picking, setPicking] = useState(false);
  const [editing, setEditing] = useState<Theme | null>(null);
  const [deleting, setDeleting] = useState(false);
  const layouts = useThemeList(setError).filter(isStageLayout);
  const current = layouts.find(t => t.id === config.stageLayout) ?? null;

  async function create(layout: Layout, name: string) {
    const theme = layoutTheme(name, layout);
    setPicking(false);
    try { await saveTheme(theme); themesChanged(); update({ stageLayout: theme.id }); setEditing(theme); } catch (e) { setError(String(e)); }
  }

  return <fieldset><legend>Stage layout</legend>
    <label>Layout<select aria-label="Stage layout" value={current?.id ?? ''} onChange={e => update({ stageLayout: e.target.value })}>
      <option value="">The standard confidence screen</option>{layouts.map(t => <option key={t.id} value={t.id}>{t.name}</option>)}</select></label>
    <span className="le-inline"><button onClick={() => setPicking(true)}>New stage layout…</button><button disabled={!current} onClick={() => current && setEditing(current)}>Edit this layout</button><button disabled={!current} onClick={() => setDeleting(true)}>Delete</button></span>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <small>A stage layout replaces the scrolling lyrics with boxes you place yourself: the current and next slide, the clock, the song title or a stage message.</small>
    {deleting && current && <AlertDialog label="Delete stage layout" message={<>Delete the stage layout “{current.name}”? The confidence screen goes back to the standard layout.</>} onDismiss={() => setDeleting(false)}>
      <button autoFocus onClick={() => setDeleting(false)}>Keep it</button>
      <button className="primary-action" onClick={async () => { setDeleting(false); try { await deleteTheme(current.id); update({ stageLayout: '' }); themesChanged(); } catch (e) { setError(String(e)); } }}>Delete</button>
    </AlertDialog>}
    {picking && <StarterPicker kind="stage" heading="New stage layout" onPick={(layout, name) => void create(layout, name)} onClose={() => setPicking(false)}/>}
    {editing && <LayoutEditor key={editing.id} heading="Stage layout" name={editing.name} layout={editing.layout!} onClose={() => setEditing(null)}
      onSave={async (layout, name) => { const theme = { ...editing, name, layout }; await saveTheme(theme); setEditing(theme); themesChanged(); }}/>}
  </fieldset>;
}
