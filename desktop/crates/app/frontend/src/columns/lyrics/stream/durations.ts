const known = new Map<string, number>();

export const rememberDuration = (path: string, ms: number | null) => { if (ms) known.set(path, ms); };
export const durationOf = (path: string) => known.get(path) ?? null;
export const clock = (ms: number) => { const s = Math.max(0, Math.round(ms / 1000)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
