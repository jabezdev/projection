import type { Gear } from './useGear';
import type { Presenter } from './gearTypes';
import { emptyRequest } from './gearTypes';
import PresenterRow from './PresenterRows';
import StatusLine from './StatusLine';

const fresh: Presenter = { name: '', enabled: true, kind: 'pro_presenter', host: '', port: 0, next: emptyRequest, previous: emptyRequest, clear: emptyRequest };

export default function PresentersSection({ gear }: { gear: Gear }) {
  const { draft, status, edit, run } = gear;
  if (!draft) return null;
  const { enabled, targets, text_file } = draft.presenters;
  const live = gear.saved?.presenters.enabled ? status?.presenters : undefined;
  const set = (change: Partial<typeof draft.presenters>) => edit(config => ({ ...config, presenters: { ...config.presenters, ...change } }));
  const setTargets = (change: (items: Presenter[]) => Presenter[]) => set({ targets: change(targets) });
  const shown = new Map((live ?? []).map(entry => [`${entry.name}|${entry.host}`, entry.status]));
  return <fieldset><legend>Other presenters</legend>
    <label className="setting-check"><input type="checkbox" checked={enabled} onChange={e => set({ enabled: e.target.checked })}/>Step other presentation programs along with PALTO</label>
    <fieldset className="setting-group" disabled={!enabled}>
      {targets.map((target, index) => <div key={index}>
        <PresenterRow target={target} index={index} onChange={patch => setTargets(items => items.map((item, i) => (i === index ? { ...item, ...patch } : item)))} onRemove={() => setTargets(items => items.filter((_, i) => i !== index))}/>
        {enabled && target.enabled && <StatusLine health={shown.get(`${target.name}|${target.host}`)?.health}/>}
      </div>)}
      <div className="gear-buttons">
        <button onClick={() => setTargets(items => [...items, fresh])}>Add a program</button>
        {live && live.length > 0 && <button onClick={() => run({ kind: 'probe_presenters' })}>Check connections</button>}
      </div>
      <label>Write the words on screen to a text file (OBS and others can read it)<input aria-label="Slide text file" value={text_file} placeholder="C:\Users\Operator\Documents\palto-slide.txt" onChange={e => set({ text_file: e.target.value })}/></label>
      {gear.status?.text_file_problem && <small role="alert" className="sync-error">{gear.status.text_file_problem}</small>}
      <small>When you step to the next or previous slide or item in PALTO, the same step is sent to each program, and Black or Clear sends their clear. Starting the first slide of each song in the other program is still done there. The text file holds the current slide, and is emptied on Black, Logo or Clear.</small>
    </fieldset>
  </fieldset>;
}
