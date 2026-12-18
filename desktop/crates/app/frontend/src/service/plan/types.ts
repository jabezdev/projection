export type PlanSong = { title: string; ccli?: string; author?: string; copyright?: string; key?: string; lyrics?: string };
export type PlanItem =
  | { kind: 'header'; title: string }
  | ({ kind: 'song' } & PlanSong)
  | { kind: 'scripture'; reference: string }
  | { kind: 'text'; title: string; notes?: string }
  | { kind: 'line'; title: string; key?: string };
export type Plan = { title: string; scheduledAtMs?: number; items: PlanItem[] };
export type PlanSummary = { serviceTypeId: string; serviceType: string; planId: string; title: string; scheduledAtMs?: number };
