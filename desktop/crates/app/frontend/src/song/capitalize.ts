export const defaultNames = ['Jesus', 'Christ', 'God', 'Lord', 'Savior', 'Saviour', 'Redeemer', 'Messiah', 'Almighty', 'Emmanuel', 'Immanuel', 'Jehovah', 'Yahweh', 'Holy Spirit', 'Holy Ghost'];

export type Tidy = { names: string[]; lineStarts: boolean; pronounI: boolean };
export const defaultTidy: Tidy = { names: defaultNames, lineStarts: true, pronounI: true };

const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const HEADING = /^\s*\[.*\]\s*$/;
const upperFirst = (text: string) => text.replace(/^([^\p{L}]*)(\p{Ll})/u, (_, lead: string, letter: string) => lead + letter.toUpperCase());

export function capitalize(text: string, options: Tidy = defaultTidy): string {
  const names = options.names.map(name => name.trim()).filter(Boolean).sort((a, b) => b.length - a.length);
  const namePattern = names.length ? new RegExp(`(?<![\\p{L}\\p{N}])(${names.map(escape).join('|')})(?![\\p{L}\\p{N}])`, 'giu') : null;
  return text.split('\n').map(line => {
    if (HEADING.test(line)) return line;
    let next = line;
    if (namePattern) next = next.replace(namePattern, (match: string) => names.find(name => name.toLowerCase() === match.toLowerCase()) ?? match);
    if (options.pronounI) next = next.replace(/(?<![\p{L}\p{N}'’])i(?=$|[^\p{L}\p{N}]|['’](?:m|ll|ve|d)\b)/gu, 'I');
    return options.lineStarts ? upperFirst(next) : next;
  }).join('\n');
}

export const parseNames = (text: string) => text.split(/[,\n]/).map(name => name.trim()).filter(Boolean);
