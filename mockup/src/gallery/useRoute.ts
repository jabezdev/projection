import { useEffect, useState } from 'react';
import { topics } from './registry';

export type Mode = 'grid' | 'focus' | 'compare' | 'full';
export type Route = { topic: string; variant: string; other: string; mode: Mode };

function read(): Route {
  const [topic = topics[0]?.id ?? '', variant = '', mode = 'grid', other = ''] = decodeURIComponent(location.hash.slice(1)).split('/');
  const found = topics.find(t => t.id === topic) ?? topics[0];
  const ids = found?.variants.map(v => v.id) ?? [];
  const pick = (id: string, fallback: number) => ids.includes(id) ? id : ids[Math.min(fallback, ids.length - 1)] ?? '';
  return { topic: found?.id ?? '', variant: pick(variant, 0), other: pick(other, 1), mode: (['grid', 'focus', 'compare', 'full'].includes(mode) ? mode : 'grid') as Mode };
}

export function useRoute() {
  const [route, setRoute] = useState(read);
  useEffect(() => {
    const onHash = () => setRoute(read());
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);
  const go = (change: Partial<Route>) => {
    const next = { ...route, ...change };
    location.hash = [next.topic, next.variant, next.mode, next.other].join('/');
  };
  return [route, go] as const;
}
