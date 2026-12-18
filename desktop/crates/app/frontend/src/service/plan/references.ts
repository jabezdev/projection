import { invoke } from '../../api/tauri';

export async function checkReferences(candidates: string[]): Promise<Map<string, string>> {
  const found = new Map<string, string>();
  if (!candidates.length) return found;
  const answers = await invoke<(string | null)[]>('check_references', { references: candidates }).catch(() => null);
  candidates.forEach((text, i) => { const answer = answers ? answers[i] : text; if (answer) found.set(text, answer); });
  return found;
}
