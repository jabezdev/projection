import { areaOf, areas, type Topic } from './registry';
import type { Picks } from './usePicks';

type Open = (topicId: string) => void;

function status(topic: Topic, picks: Picks, latest: boolean) {
  const pick = picks[topic.id]?.pick;
  if (topic.final) return 'final';
  if (pick) return `★ ${pick}`;
  return latest ? 'open, pick one' : 'no pick';
}

function TopicButton({ topic, label, active, latest, picks, onOpen }: { topic: Topic; label: string; active: boolean; latest: boolean; picks: Picks; onOpen: Open }) {
  return <button className={active ? 'is-active' : ''} onClick={() => onOpen(topic.id)}>
    <span>{label}</span>
    <small>{topic.variants.length} variant{topic.variants.length === 1 ? '' : 's'}, {status(topic, picks, latest)}</small>
  </button>;
}

export function Sidebar({ current, picks, onOpen }: { current: Topic; picks: Picks; onOpen: Open }) {
  return <nav className="g-side">
    <h1>Mockups</h1>
    {areas.map(area => {
      const last = area.rounds.at(-1)!.round;
      return <section key={area.id} className="g-area">
        <h3>{area.title}</h3>
        {area.rounds.map(r => {
          const latest = r.round === last;
          const one = r.topics.length === 1 && r.topics[0];
          return <div key={r.round} className={`g-round${latest ? ' is-latest' : ''}`}>
            {one
              ? <TopicButton topic={one} label={`Round ${r.round}${one.part ? `, ${one.part}` : ''}`} active={one.id === current.id} latest={latest} picks={picks} onOpen={onOpen}/>
              : <>
                <span className="g-round-label">Round {r.round}, {r.topics.length} parts</span>
                {r.topics.map(t => <TopicButton key={t.id} topic={t} label={t.part || t.title} active={t.id === current.id} latest={latest} picks={picks} onOpen={onOpen}/>)}
              </>}
          </div>;
        })}
      </section>;
    })}
    <p className="g-keys">←/→ variant, 0–9 open, G grid, F focus, C compare, O alone, P pick, Esc back</p>
  </nav>;
}

export function Lineage({ topic, picks, onOpen }: { topic: Topic; picks: Picks; onOpen: Open }) {
  const area = areaOf(topic);
  const last = area.rounds.at(-1)!.round;
  const prev = area.rounds.filter(r => r.round < topic.round).at(-1);
  const next = area.rounds.find(r => r.round > topic.round);
  const from = prev?.topics.map(t => `${prev.topics.length > 1 ? `${t.part || t.title}: ` : ''}${picks[t.id]?.pick ?? 'no pick'}`).join(', ');
  const feedback = prev?.topics.map(t => picks[t.id]?.feedback).filter(Boolean) ?? [];
  return <div className="g-lineage">
    <div className="g-crumbs">
      <span>{area.title}</span><span>Round {topic.round} of {last}</span>{topic.part && <span>{topic.part}</span>}
      <code>{topic.id}/</code>
      {next && <em>Older round. Round {next.round} replaces it.</em>}
      <span className="g-crumb-nav">
        {prev && <button onClick={() => onOpen(prev.topics[0].id)}>← Round {prev.round}</button>}
        {next && <button onClick={() => onOpen(next.topics[0].id)}>Round {next.round} →</button>}
      </span>
    </div>
    {prev && <details className="g-from">
      <summary>Built from Round {prev.round}: {from}</summary>
      {feedback.map((text, i) => <p key={i}>{text}</p>)}
    </details>}
  </div>;
}
