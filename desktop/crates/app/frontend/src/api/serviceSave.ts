import type { Service } from './models.ts';

export function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (!a || !b || typeof a !== 'object' || typeof b !== 'object') return false;
  if (Array.isArray(a) || Array.isArray(b)) return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((value, i) => sameValue(value, b[i]));
  const left = a as Record<string, unknown>, right = b as Record<string, unknown>;
  return [...new Set([...Object.keys(left), ...Object.keys(right)])].every(key => sameValue(left[key], right[key]));
}

type Pending = { service: Service; resolve: () => void };

// A disk acknowledgment and the engine's applied service are separate events.
export class ServiceSaves {
  private waiting = new Set<Pending>();

  expect(service: Service, timeoutMs = 15000) {
    let pending: Pending;
    let timer: ReturnType<typeof setTimeout>;
    const applied = new Promise<void>((resolve, reject) => {
      pending = { service: structuredClone(service), resolve: () => { clearTimeout(timer); this.waiting.delete(pending); resolve(); } };
      this.waiting.add(pending);
      timer = setTimeout(() => {
        this.waiting.delete(pending);
        reject(new Error('The Operator did not receive the updated schedule. Reopen the item to check its latest changes.'));
      }, timeoutMs);
    });
    return { applied, cancel: () => pending.resolve() };
  }

  observe(service: Service | null) {
    for (const pending of this.waiting) if (sameValue(pending.service, service)) pending.resolve();
  }

  clear() { for (const pending of this.waiting) pending.resolve(); }
}
