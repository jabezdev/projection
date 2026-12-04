import { useEffect, useState } from 'react';
import { listThemes } from '../../api/themes';
import { motionNext, motionOut, motionPlay, motionUpdate, useMotionState } from '../../api/motionControl';

const REGIONS = [['in', 'In'], ['hold', 'Hold'], ['out', 'Out'], ['update', 'Update']] as const;

export default function MotionControl({ onError }: { onError: (message: string) => void }) {
  const motion = useMotionState();
  const [names, setNames] = useState<Record<string, string>>({});
  const themeId = motion?.theme_id ?? null;
  useEffect(() => {
    if (!themeId) return;
    void listThemes().then(list => setNames(Object.fromEntries(list.map(t => [t.id, t.name])))).catch(() => {});
  }, [themeId]);
  const [key, setKey] = useState('');
  const [value, setValue] = useState('');
  const run = (work: () => Promise<unknown>) => void work().catch(e => onError(String(e)));
  const apply = (name: string, text: string) => run(() => motionUpdate({ [name]: text }));
  const add = () => { if (!key.trim()) return; apply(key.trim(), value); setKey(''); setValue(''); };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey || e.ctrlKey || e.metaKey || e.repeat || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
      const action = { KeyP: motionPlay, KeyN: motionNext, KeyO: motionOut }[e.code];
      if (!action) return;
      e.preventDefault();
      void action().catch(err => onError(String(err)));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onError]);
  const fields = Object.entries(motion?.fields ?? {});
  return <section className="motion-control" aria-label="Motion graphics">
    <div className="motion-head">
      <span className="motion-theme">{themeId ? names[themeId] ?? 'Theme' : 'No theme'}</span>
      <span className="motion-regions" role="status">
        {REGIONS.map(([id, label]) => <span key={id} className="motion-region" aria-current={motion?.region === id}>{label}</span>)}
      </span>
    </div>
    <div className="motion-buttons">
      <button onClick={() => run(motionPlay)}>Play</button>
      <button onClick={() => run(motionNext)}>Next</button>
      <button onClick={() => run(motionOut)}>Out</button>
    </div>
    <div className="motion-fields">
      {fields.map(([name, text]) => <label key={name} className="motion-field"><span>{name}</span>
        <input defaultValue={text} key={text} onBlur={e => e.target.value !== text && apply(name, e.target.value)} onKeyDown={e => e.key === 'Enter' && e.currentTarget.blur()}/>
      </label>)}
      <form className="motion-field motion-add" onSubmit={e => { e.preventDefault(); add(); }}>
        <input value={key} onChange={e => setKey(e.target.value)} placeholder="Field" aria-label="Field name"/>
        <input value={value} onChange={e => setValue(e.target.value)} placeholder="Value" aria-label="Field value"/>
        <button type="submit">Set</button>
      </form>
    </div>
  </section>;
}
