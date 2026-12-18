export type Block = { p: string } | { h: string } | { ul: string[] };
export type Topic = { id: string; title: string; group: string; keywords: string; body: Block[] };
