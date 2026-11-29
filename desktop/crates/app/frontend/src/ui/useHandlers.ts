import { useLayoutEffect, useState } from 'react';

type Handler = (...args: never[]) => unknown;

function relay<T>(initial: T) {
  let current = initial;
  return { get: () => current, set: (next: T) => { current = next; } };
}

function delegate<T extends Record<string, Handler>>(latest: () => T, keys: string[]): T {
  return Object.fromEntries(keys.map(key => [key, (...args: unknown[]) => (latest()[key] as (...args: unknown[]) => unknown)(...args)])) as unknown as T;
}

export function useHandlers<T extends Record<string, Handler>>(handlers: T): T {
  const [latest] = useState(() => relay(handlers));
  useLayoutEffect(() => latest.set(handlers));
  const [stable] = useState(() => delegate(latest.get, Object.keys(handlers)));
  return stable;
}
