import { readFileSync, writeFileSync } from 'node:fs';

const NAMES = ['t', 'tp', 'N_', 'locale'];
const IMPORT = /import \{ ([^}]*) \} from '((?:\.\.\/)*|\.\/)i18n(\/translate\.ts)?';\n?/;

export function fixImports(path, source) {
  const used = NAMES.filter(name => new RegExp(`(?<![\\w.])${name}\\(`).test(source.replace(IMPORT, '')));
  const found = source.match(IMPORT);
  if (!used.length) return found ? source.replace(IMPORT, '') : source;
  const names = used.join(', ');
  if (found) return source.replace(IMPORT, `import { ${names} } from '${found[2]}i18n${found[3] ?? ''}';\n`);
  const depth = path.split('/src/')[1].split('/').length - 1;
  const from = `${depth ? '../'.repeat(depth) : './'}i18n`;
  const line = `import { ${names} } from '${from}';`;
  const lines = source.split('\n');
  let last = -1;
  lines.forEach((value, index) => { if (/^import /.test(value) || (last === index - 1 && /^\s+.*from '/.test(value))) last = index; });
  lines.splice(last + 1, 0, line);
  return lines.join('\n');
}

export function fixFile(path) {
  const before = readFileSync(path, 'utf8');
  const after = fixImports(path, before);
  if (after !== before) writeFileSync(path, after);
}
