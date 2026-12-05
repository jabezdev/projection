import { useEffect } from 'react';
import { topics } from './registry';
import { usePicks } from './usePicks';
import { useRoute, type Mode } from './useRoute';
import Frame from './Frame';
import { Lineage, Sidebar } from './Nav';
import { CompareView, FocusView, GridView } from './views';
import './gallery.css';

const typing = (target: EventTarget | null) => target instanceof HTMLElement && !!target.closest('input, textarea, select, [contenteditable]');

export default function Gallery() {
  const [route, go] = useRoute();
  const picks = usePicks();
  const topic = topics.find(t => t.id === route.topic);
  const ids = topic?.variants.map(v => v.id) ?? [];

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (typing(event.target) || event.ctrlKey || event.metaKey || event.altKey || !topic) return;
      const at = ids.indexOf(route.variant);
      const step = (d: number) => go({ variant: ids[(at + d + ids.length) % ids.length] });
      const modes: Record<string, Mode> = { g: 'grid', f: 'focus', c: 'compare', o: 'full' };
      if (event.key === 'ArrowRight') step(1);
      else if (event.key === 'ArrowLeft') step(-1);
      else if (event.key === 'Escape') go({ mode: 'grid' });
      else if (event.key === 'p') picks.togglePick(topic.id, route.variant);
      else if (modes[event.key]) go({ mode: modes[event.key] });
      else if (/^[0-9]$/.test(event.key) && ids[Number(event.key)]) go({ variant: ids[Number(event.key)], mode: route.mode === 'grid' ? 'focus' : route.mode });
      else return;
      event.preventDefault();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  if (!topic) return <p className="g-empty">No topics yet. Add one under src/topics/&lt;name&gt;/topic.ts.</p>;
  const variant = topic.variants.find(v => v.id === route.variant);
  if (route.mode === 'full' && variant) return <div className="g-full">
    <Frame size={topic.size}><variant.Component/></Frame>
    <button className="g-float" onClick={() => go({ mode: 'focus' })}>Esc, back</button>
  </div>;

  return <div className="g-shell">
    <Sidebar current={topic} picks={picks.picks} onOpen={id => go({ topic: id, mode: 'grid' })}/>
    <main className="g-main">
      <header className="g-head">
        <div><Lineage topic={topic} picks={picks.picks} onOpen={id => go({ topic: id, mode: 'grid' })}/><h2>{topic.title}</h2><p>{topic.question}</p></div>
        <div className="g-modes">{(['grid', 'focus', 'compare'] as Mode[]).map(m => <button key={m} aria-pressed={route.mode === m} onClick={() => go({ mode: m })}>{m}</button>)}</div>
      </header>
      {route.mode === 'grid' && <GridView topic={topic} picks={picks} onOpen={id => go({ variant: id, mode: 'focus' })}/>}
      {route.mode === 'focus' && variant && <FocusView topic={topic} variant={variant} picks={picks} onAlone={() => go({ mode: 'full' })}/>}
      {route.mode === 'compare' && <CompareView topic={topic} left={route.variant} right={route.other} picks={picks} onChange={(variant, other) => go({ variant, other })}/>}
    </main>
  </div>;
}
