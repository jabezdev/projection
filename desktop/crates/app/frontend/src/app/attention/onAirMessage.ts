type Item = { id: string; title: string | null };
type Program = { display?: string; active_item_id: string | null; active_step_index: number | null; active_text: string; frozen?: boolean };

const EXCERPT = 100;

export function onAirMessage(items: readonly Item[] | undefined, program: Program | null): string {
  if (!program) return '';
  const display = program.display ?? 'live';
  if (display === 'black') return 'Screens are black';
  if (display === 'logo') return 'Screens show the logo';
  if (display === 'clear') return 'Text is cleared from the screens';
  if (program.frozen) return 'Screens are frozen';
  if (!program.active_item_id) return 'Nothing is on air';
  const title = items?.find(item => item.id === program.active_item_id)?.title || 'item';
  const slide = program.active_step_index === null ? '' : `, slide ${program.active_step_index + 1}`;
  const words = program.active_text.replace(/\s+/g, ' ').trim();
  const excerpt = words.length > EXCERPT ? `${words.slice(0, EXCERPT).trimEnd()}…` : words;
  return `Live: ${title}${slide}${excerpt ? `: ${excerpt}` : ''}`;
}
