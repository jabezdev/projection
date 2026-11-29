import type { Service } from '../api/models';

export type DetailsPatch = Pick<Service, 'title' | 'scheduledAtMs' | 'leader' | 'notes'>;

export function mergeDetails(opened: Service, patch: DetailsPatch) {
  return (current: Service): Service => {
    const next = { ...current };
    for (const field of ['title', 'scheduledAtMs', 'leader', 'notes'] as const) {
      if (patch[field] === opened[field]) continue;
      if (current[field] !== opened[field] && current[field] !== patch[field]) throw new Error(`The service's ${field} changed while you were editing. Reopen its details.`);
      Object.assign(next, { [field]: patch[field] });
    }
    return next;
  };
}
