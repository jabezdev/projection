import { useCallback, useEffect, useState } from 'react';

export type TopicPick = { pick?: string; notes?: Record<string, string>; feedback?: string };
export type Picks = Record<string, TopicPick>;

export function usePicks() {
  const [picks, setPicks] = useState<Picks>({});
  useEffect(() => { void fetch('/__picks').then(r => r.json()).then(setPicks).catch(() => {}); }, []);
  const update = useCallback((topic: string, change: (pick: TopicPick) => TopicPick) => {
    setPicks(all => {
      const next = { ...all, [topic]: change(all[topic] ?? {}) };
      void fetch('/__picks', { method: 'POST', body: JSON.stringify(next) });
      return next;
    });
  }, []);
  return {
    picks,
    togglePick: (topic: string, variant: string) => update(topic, p => ({ ...p, pick: p.pick === variant ? undefined : variant })),
    setNote: (topic: string, variant: string, note: string) => update(topic, p => ({ ...p, notes: { ...p.notes, [variant]: note } })),
    setFeedback: (topic: string, feedback: string) => update(topic, p => ({ ...p, feedback })),
  };
}

export type PicksApi = ReturnType<typeof usePicks>;
